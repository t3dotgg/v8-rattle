// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    AdditionalBytes, MakeGarbageCollectedTraitBase_CppGCManagedWrapper, MakeGarbageCollectedTraitInternal,
    MakeGarbageCollectedTrait_CppGCManagedWrapper,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_Object, Local_Private};
use crate::lib::__memory::shared_ptr::shared_ptr_bool;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::test_::unittests::copies::include::cppgc::internal::gc_info::{
    GCInfoTrait_023f, GCInfoTrait_0415, GCInfoTrait_235a, GCInfoTrait_43bb, GCInfoTrait_723b, GCInfoTrait_77e9,
    GCInfoTrait_88e8, GCInfoTrait_950c, GCInfoTrait_AlignedCustomPadding_16, GCInfoTrait_AllocatingFinalizer,
    GCInfoTrait_BaseWithoutName, GCInfoTrait_CallbackInCtor, GCInfoTrait_ClassWithName,
    GCInfoTrait_Cloner_CrossThreadPersistent, GCInfoTrait_Cloner_Persistent,
    GCInfoTrait_Cloner_WeakCrossThreadPersistent, GCInfoTrait_Cloner_WeakPersistent, GCInfoTrait_CompactableHolder,
    GCInfoTrait_CompactableHolder_1, GCInfoTrait_CompactableHolder_10, GCInfoTrait_CompactableHolder_3,
    GCInfoTrait_ConcurrentlyTraceable, GCInfoTrait_ConsoleImpl, GCInfoTrait_CustomGCed1, GCInfoTrait_CustomGCed2,
    GCInfoTrait_CustomGCedFinal1, GCInfoTrait_CustomGCedFinal2, GCInfoTrait_CustomPadding_16,
    GCInfoTrait_DefaultCompactableGCed, GCInfoTrait_DestructionCounter, GCInfoTrait_DoubleWordAligned,
    GCInfoTrait_DummyWrappable, GCInfoTrait_DynamicallySized, GCInfoTrait_DynamicallySizedObject,
    GCInfoTrait_EphemeronContainer, GCInfoTrait_EphemeronContainerBacking, GCInfoTrait_EphemeronHolder,
    GCInfoTrait_EphemeronHolderWithMixins, GCInfoTrait_EphemeronKey, GCInfoTrait_EphemeronValue,
    GCInfoTrait_ExpectAtomicPause, GCInfoTrait_ExternalData, GCInfoTrait_ExternalDataWithJSRef, GCInfoTrait_Foo,
    GCInfoTrait_GCInDestructor, GCInfoTrait_GCedExpectSweepingOnOwningThread,
    GCInfoTrait_GCedHolder_ConcurrentlyTraceable, GCInfoTrait_GCedHolder_GCed, GCInfoTrait_GCedHolder_GCedWithCallback,
    GCInfoTrait_GCedHolder_Mixin, GCInfoTrait_GCedInherited, GCInfoTrait_GCedMixinApplication,
    GCInfoTrait_GCedWithCallbackAndChild, GCInfoTrait_GCedWithComposite, GCInfoTrait_GCedWithCompositeWithVtable,
    GCInfoTrait_GCedWithConstWeakMember, GCInfoTrait_GCedWithCppHeapExternalJSRef, GCInfoTrait_GCedWithDestructor,
    GCInfoTrait_GCedWithDynamicName, GCInfoTrait_GCedWithFinalizer, GCInfoTrait_GCedWithHeapRef,
    GCInfoTrait_GCedWithInConstructionCallback, GCInfoTrait_GCedWithInlinedArray,
    GCInfoTrait_GCedWithInlinedArray_Large, GCInfoTrait_GCedWithInlinedArray_Small, GCInfoTrait_GCedWithJSRef,
    GCInfoTrait_GCedWithMembers, GCInfoTrait_GCedWithMixins, GCInfoTrait_GCedWithMultipleComposite,
    GCInfoTrait_GCedWithPostConstructionCallback, GCInfoTrait_GCedWithTracedReference, GCInfoTrait_GCedWithWeakMember,
    GCInfoTrait_GCed_240, GCInfoTrait_GCed_256, GCInfoTrait_GCed_65536, GCInfoTrait_HeapAllocatedArray,
    GCInfoTrait_Holder_GCedWithCallbackAndChild, GCInfoTrait_InConstructionWithYoungRef_0,
    GCInfoTrait_InConstructionWithYoungRef_1, GCInfoTrait_KeyWithCallback, GCInfoTrait_Large,
    GCInfoTrait_LargeDoubleWordAligned, GCInfoTrait_LargeFinalizable, GCInfoTrait_LargeNonFinalizable,
    GCInfoTrait_LargeNormalObject, GCInfoTrait_LargeObjectGCDuringCtor, GCInfoTrait_LargeSampledObject,
    GCInfoTrait_LinkedNode, GCInfoTrait_MixinInstanceWithoutTrace, GCInfoTrait_MovableSampledGCed,
    GCInfoTrait_MovableSampledHolder, GCInfoTrait_MutatingPrefinalizer, GCInfoTrait_NoName,
    GCInfoTrait_NonTraceableGCed, GCInfoTrait_NormalFinalizable, GCInfoTrait_NormalNonFinalizable,
    GCInfoTrait_NotCompactableGCed, GCInfoTrait_NotConcurrentlyTraceable, GCInfoTrait_ObjectWithEphemeronPair,
    GCInfoTrait_OtherNoName, GCInfoTrait_ParentWithMixinPointer, GCInfoTrait_PointsBack, GCInfoTrait_RegularGCed,
    GCInfoTrait_ResetReferenceInDestructorObject, GCInfoTrait_ResettingPreFinalizer, GCInfoTrait_SampledObject,
    GCInfoTrait_SimpleGCed_16, GCInfoTrait_SimpleObject, GCInfoTrait_Small, GCInfoTrait_SubClass, GCInfoTrait_SubData,
    GCInfoTrait_SuperClass, GCInfoTrait_TraceCounter, GCInfoTrait_TraceableGCed, GCInfoTrait_WeakTableBacking,
    GCInfoTrait_WeakTableHolder, GCInfoTrait_WrappedContext, GCInfoTrait_WrappedData,
    GCInfoTrait_WrappedWithConservativeGCInCtor, GCInfoTrait_a54a, GCInfoTrait_bdf1, GCInfoTrait_ca54,
    GCInfoTrait_e6c5, GCInfoTrait_e78c, GCInfoTrait_f626, internal_GCInfoTrait_Child_274cb,
    internal_GCInfoTrait_Child_8a190, internal_GCInfoTrait_CompactableGCed_44718,
    internal_GCInfoTrait_CompactableGCed_7af3a, internal_GCInfoTrait_CompactableGCed_f0fe0,
    internal_GCInfoTrait_DerivedGCed_4249a, internal_GCInfoTrait_DerivedGCed_4b740,
    internal_GCInfoTrait_GCedWithCallback_2783e, internal_GCInfoTrait_GCedWithCallback_4041e,
    internal_GCInfoTrait_GCedWithCallback_753e3, internal_GCInfoTrait_GCedWithCustomWeakCallback_29956,
    internal_GCInfoTrait_GCedWithCustomWeakCallback_ecd42, internal_GCInfoTrait_GCedWithMixin_1ed14,
    internal_GCInfoTrait_GCedWithMixin_5566f, internal_GCInfoTrait_GCedWithMixin_93347,
    internal_GCInfoTrait_GCedWithMixin_ac212, internal_GCInfoTrait_GCedWithMixin_c1cd0,
    internal_GCInfoTrait_GCedWithMixin_c9c5b, internal_GCInfoTrait_GCed_128_4fb92, internal_GCInfoTrait_GCed_128_55d89,
    internal_GCInfoTrait_GCed_128_8ee88, internal_GCInfoTrait_GCed_131072_0a1d3,
    internal_GCInfoTrait_GCed_131072_420ba, internal_GCInfoTrait_GCed_131072_c0e48, internal_GCInfoTrait_GCed_147de,
    internal_GCInfoTrait_GCed_14f1d, internal_GCInfoTrait_GCed_1_1f132, internal_GCInfoTrait_GCed_1_3c650,
    internal_GCInfoTrait_GCed_1_482ae, internal_GCInfoTrait_GCed_1_b52b8, internal_GCInfoTrait_GCed_2643c,
    internal_GCInfoTrait_GCed_32_85729, internal_GCInfoTrait_GCed_32_afcba, internal_GCInfoTrait_GCed_32_b1c8c,
    internal_GCInfoTrait_GCed_35f66, internal_GCInfoTrait_GCed_3c8b0, internal_GCInfoTrait_GCed_3ec31,
    internal_GCInfoTrait_GCed_44022, internal_GCInfoTrait_GCed_57741, internal_GCInfoTrait_GCed_5792a,
    internal_GCInfoTrait_GCed_5f2e6, internal_GCInfoTrait_GCed_62c41, internal_GCInfoTrait_GCed_64_81e5d,
    internal_GCInfoTrait_GCed_64_8a1ca, internal_GCInfoTrait_GCed_64_b7952, internal_GCInfoTrait_GCed_87fe5,
    internal_GCInfoTrait_GCed_8_9322b, internal_GCInfoTrait_GCed_8_be4bd, internal_GCInfoTrait_GCed_8a6c4,
    internal_GCInfoTrait_GCed_ade24, internal_GCInfoTrait_GCed_ddef3, internal_GCInfoTrait_GCed_e3284,
    internal_GCInfoTrait_GCed_e39b7, internal_GCInfoTrait_GCed_ec213, internal_GCInfoTrait_GCed_fcd45,
    internal_GCInfoTrait_Holder_0389d, internal_GCInfoTrait_Holder_c5eb4, internal_GCInfoTrait_Wrappable_a220b,
    internal_GCInfoTrait_Wrappable_c7aff,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{BasicPersistent_PointsBack_6ce3, BasicPersistent_e05b};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{shared_ptr_DeleteCounter, shared_ptr_DeleteNative};
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding_16, CallbackInCtor, CompactableCustomSpaceForSampler,
    CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
    CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda, CustomPadding_16,
    DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned, LargeObjectCheckingPayloadForZeroMemory,
    LargeSampledObject, MovableSampledGCed, MovableSampledHolder, SampledObject,
};
use crate::test_::unittests::heap::cppgc::compactor_unittest::{
    CompactableHolder_1, CompactableHolder_10, CompactableHolder_3,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda, ConcurrentlyTraceable,
    GCedHolder_ConcurrentlyTraceable, GCedHolder_GCed, GCedHolder_GCedWithCallback, GCedHolder_Mixin,
    GCedHolder_NotConcurrentlyTraceable, GCedWithCallback, NotConcurrentlyTraceable, WeakTableBacking, WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{
    LargeFinalizable, LargeNonFinalizable, NormalFinalizable, NormalNonFinalizable,
};
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CompactableCustomSpace, CompactableGCed, CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2,
    CustomGCedWithDoubleWordAlignment, CustomSpace1, CustomSpace2, DefaultCompactableCustomSpace,
    DefaultCompactableGCed, NotCompactableCustomSpace, NotCompactableGCed, RegularGCed,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins,
    EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda, GCed, GCedWithMixin, KeyWithCallback,
    Mixin,
};
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
    GCedWithMixinWithPostConstructionCallback, GCedWithPostConstructionCallback, PostConstructionCallbackTrait_4514,
    PostConstructionCallbackTrait_GCedWithPostConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::heap_page_unittest::{GCed_128, GCed_131072, GCed_64, GCed_8};
use crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed_65536;
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner_CrossThreadPersistent, Cloner_Persistent, Cloner_WeakCrossThreadPersistent, Cloner_WeakPersistent,
    ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::{
    Holder, IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda,
    MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda,
    MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda, ObjectWithEphemeronPair,
    RegisterInConstructionObject_Lambda, SimpleObject,
};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild,
    MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda,
    MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda, GCedWithDestructor,
    GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember, GCedWithMixinWithInConstructionCallback,
    MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda,
    MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda,
    MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda,
    MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda,
    MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda,
    MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray_Large, GCedWithInlinedArray_Small, InConstructionWithYoungRef_0, InConstructionWithYoungRef_1,
    Large, MinorGCTest, MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test,
    MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test,
    MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test,
    MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test,
    MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test,
    MinorGCTest_RevisitNestedInConstructionObjects_Test, NestedInConstructionWithYoungRef_0, SimpleGCed_16, Small,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DestructionCounter, TraceCounter};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{
    AllocatingFinalizer, GCInDestructor, GCed_1, GCed_240, GCed_256, GCed_32,
};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithCustomWeakCallback,
    GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable,
    GCedWithMultipleMember_Member_GCedWithComposite, GCedWithMultipleMember_d124, MixinInstanceWithoutTrace,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{GCedWithInlinedArray, ParentWithMixinPointer};
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, CompactableHolder, EphemeronContainer, EphemeronContainerBacking, EphemeronKey, EphemeronValue,
    ExternalData, ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef,
    GCedWithTracedReference, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    CustomSpaceForTest, GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject,
    UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda, Wrappable, WrappedData,
    WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

// Dispatch based on compile-time information.
//
// Default implementation is for a custom space with >`kDefaultAlignment` byte
// alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_d292 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_d292 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_align_val_t_u16_Cust_37462(
            handle,
            size,
            16,
            GCInfoTrait_f626::Index(),
            CustomSpaceIndex::new(CustomSpace1::kSpaceIndex),
        )
    }
}

// Fast path for regular allocations for the default space with
// `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNormalObject_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_MovableSampledHolder_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_AllocatingFinalizer_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CallbackInCtor_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_55c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_1813 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Child_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Child_void_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ClassWithName_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Cloner_Persistent_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Cloner_WeakPersistent_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_5cd0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_eee0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_10_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_1_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_3_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ConcurrentlyTraceable_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomPadding_16_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_DerivedGCed_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_DerivedGCed_void_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_DestructionCounter_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_DynamicallySized_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_DynamicallySizedObject_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronHolder_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_d4e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_5dfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExpectAtomicPause_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeFinalizable_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalFinalizable_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Foo_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCInDestructor_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_c484e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_4757e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_7c84e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_aa2f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_1f7f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_57bcf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_9bbea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_72433 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_14a0a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_cb255 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_d168f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_6c38c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_7d0d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_5b958 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_87512 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_befa2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_657fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_a32c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_9c1a5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_ad779 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_54abe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_00a11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_24d6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_c3f2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_b1621 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_4058c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_9ed36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_240_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_256_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_1d47d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_c8948 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_02b6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_2aaa4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_c0e2a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_cc14b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_65536_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_3c6f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_44342 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_b8b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_1048 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_GCed_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_17f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_Mixin_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_b1bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedMixinApplication_void_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_f8434 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_a2b5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_71ffe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_1311 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithComposite_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_e2f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithConstWeakMember_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_1473 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_e10d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithDestructor_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithFinalizer_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_3066 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ffff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithInlinedArray_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_94ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_700e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMembers_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_66d25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_a8455 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_a8e18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_d22d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_d1eaa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_fcfe6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_8f08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_fcbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixins_void_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_318e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_1783 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ee0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_dc57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_8b05 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_HeapAllocatedArray_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0_d1d33 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0_00eac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_a748 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_c457 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_3569 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_KeyWithCallback_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_d1b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeObjectGCDuringCtor_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeSampledObject_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_LinkedNode_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_8bcb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_MutatingPrefinalizer_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_1d4a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_NoName_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNonFinalizable_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalNonFinalizable_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_NonTraceableGCed_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_0ab4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ObjectWithEphemeronPair_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_OtherNoName_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ParentWithMixinPointer_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_PointsBack_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_RegularGCed_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_SampledObject_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Large_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleGCed_16_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_Small_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleObject_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_SubClass_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_SubData_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_SuperClass_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_TraceCounter_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_TraceableGCed_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_WeakTableBacking_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_WeakTableHolder_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedInherited_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ConsoleImpl_void_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_BaseWithoutName_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExternalData_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExternalDataWithJSRef_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_c04b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_f300 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithDynamicName_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithHeapRef_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithJSRef_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithTracedReference_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_0089 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_98e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_ResettingPreFinalizer_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrappable_void_8_0_3bdce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrappable_void_8_0_2d76c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_WrappedContext_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_WrappedData_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_4230 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronContainer_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_7d47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronKey_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronValue_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithWeakMember_void_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_DummyWrappable_void_8_0 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNormalObject_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_LargeNormalObject::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_MovableSampledHolder_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_MovableSampledHolder::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_AllocatingFinalizer_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_AllocatingFinalizer::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CallbackInCtor_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_CallbackInCtor::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_55c2 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_88e8::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_1813 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_023f::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Child_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_Child_274cb::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Child_void_8_1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            internal_GCInfoTrait_Child_8a190::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ClassWithName_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ClassWithName::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Cloner_Persistent_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Cloner_Persistent::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Cloner_WeakPersistent_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Cloner_WeakPersistent::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_5cd0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Cloner_CrossThreadPersistent::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_eee0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Cloner_WeakCrossThreadPersistent::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_10_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_CompactableHolder_10::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_1_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_CompactableHolder_1::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_3_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_CompactableHolder_3::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ConcurrentlyTraceable_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ConcurrentlyTraceable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomPadding_16_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_CustomPadding_16::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_DerivedGCed_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_DerivedGCed_4b740::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_DerivedGCed_void_8_1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            internal_GCInfoTrait_DerivedGCed_4249a::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_DestructionCounter_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_DestructionCounter::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_DynamicallySized_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_DynamicallySized::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_DynamicallySizedObject_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_DynamicallySizedObject::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronHolder_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_EphemeronHolder::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_d4e4 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_e78c::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_5dfe {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_EphemeronHolderWithMixins::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExpectAtomicPause_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ExpectAtomicPause::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeFinalizable_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_LargeFinalizable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalFinalizable_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_NormalFinalizable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Foo_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Foo::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCInDestructor_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCInDestructor::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_7c84e {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_147de::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_d168f {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_35f66::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_72433 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_ade24::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_1f7f3 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_14f1d::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_5b958 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_87fe5::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_14a0a {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_62c41::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_aa2f1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_44022::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_9bbea {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_ddef3::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_57bcf {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_e3284::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_87512 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_8a6c4::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_befa2 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_5792a::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_c484e {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_e39b7::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_657fe {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_5f2e6::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_7d0d3 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_2643c::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_4757e {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_fcd45::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_6c38c {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_3ec31::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_cb255 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_3c8b0::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_ad779 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_128_8ee88::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_9c1a5 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_128_55d89::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_a32c7 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_128_4fb92::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_54abe {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_131072_420ba::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_00a11 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_131072_c0e48::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_24d6b {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_131072_0a1d3::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_b1621 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_1_1f132::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_9ed36 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_1_3c650::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_c3f2b {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_1_482ae::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_4058c {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_1_b52b8::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_240_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCed_240::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_256_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCed_256::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_1d47d {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_32_afcba::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_02b6d {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_32_85729::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_c8948 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_32_b1c8c::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_cc14b {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_64_8a1ca::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_c0e2a {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_64_81e5d::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_2aaa4 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_64_b7952::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_65536_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCed_65536::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_44342 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_8_9322b::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_3c6f9 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_8_be4bd::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_b8b7 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedExpectSweepingOnOwningThread::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_1048 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedHolder_ConcurrentlyTraceable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_GCed_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedHolder_GCed::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_17f4 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedHolder_GCedWithCallback::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_Mixin_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedHolder_Mixin::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_b1bf {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_bdf1::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedMixinApplication_void_8_1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_GCedMixinApplication::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_71ffe {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCedWithCallback_753e3::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_a2b5d {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCedWithCallback_2783e::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_f8434 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCedWithCallback_4041e::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_1311 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithCallbackAndChild::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithComposite_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithComposite::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_e2f0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithCompositeWithVtable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithConstWeakMember_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithConstWeakMember::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_1473 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            internal_GCInfoTrait_GCedWithCustomWeakCallback_ecd42::Index(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_e10d {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            internal_GCInfoTrait_GCedWithCustomWeakCallback_29956::Index(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithDestructor_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithDestructor::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithFinalizer_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithFinalizer::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_3066 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithInConstructionCallback::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ffff {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_235a::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithInlinedArray_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithInlinedArray::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_94ec {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithInlinedArray_Large::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_700e {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithInlinedArray_Small::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMembers_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithMembers::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_d22d8 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            internal_GCInfoTrait_GCedWithMixin_1ed14::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_d1eaa {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            internal_GCInfoTrait_GCedWithMixin_ac212::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_a8455 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            internal_GCInfoTrait_GCedWithMixin_c1cd0::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_66d25 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            internal_GCInfoTrait_GCedWithMixin_5566f::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_a8e18 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            internal_GCInfoTrait_GCedWithMixin_c9c5b::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_fcfe6 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            internal_GCInfoTrait_GCedWithMixin_93347::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_8f08 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_e6c5::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_fcbe {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ca54::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixins_void_8_1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_GCedWithMixins::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_318e {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithMultipleComposite::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_1783 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_723b::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ee0e {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_77e9::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_dc57 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_0415::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_8b05 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithPostConstructionCallback::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_HeapAllocatedArray_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_HeapAllocatedArray::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0_00eac {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_Holder_0389d::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0_d1d33 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_Holder_c5eb4::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_a748 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Holder_GCedWithCallbackAndChild::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_c457 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_InConstructionWithYoungRef_1::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_3569 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_InConstructionWithYoungRef_0::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_KeyWithCallback_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_KeyWithCallback::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_d1b6 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_a54a::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeObjectGCDuringCtor_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_LargeObjectGCDuringCtor::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeSampledObject_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_LargeSampledObject::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LinkedNode_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_LinkedNode::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_8bcb {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_MixinInstanceWithoutTrace::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_MutatingPrefinalizer_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_MutatingPrefinalizer::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_1d4a {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_43bb::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_NoName_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_NoName::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNonFinalizable_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_LargeNonFinalizable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalNonFinalizable_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_NormalNonFinalizable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_NonTraceableGCed_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_NonTraceableGCed::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_0ab4 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_NotConcurrentlyTraceable::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ObjectWithEphemeronPair_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ObjectWithEphemeronPair::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_OtherNoName_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_OtherNoName::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ParentWithMixinPointer_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ParentWithMixinPointer::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_PointsBack_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_PointsBack::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_RegularGCed_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_RegularGCed::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_SampledObject_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_SampledObject::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Large_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Large::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleGCed_16_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_SimpleGCed_16::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Small_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_Small::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleObject_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_SimpleObject::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_SubClass_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_SubClass::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_SubData_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_SubData::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_SuperClass_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_SuperClass::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_TraceCounter_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_TraceCounter::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_TraceableGCed_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_TraceableGCed::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_WeakTableBacking_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_WeakTableBacking::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_WeakTableHolder_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_WeakTableHolder::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedInherited_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedInherited::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ConsoleImpl_void_8_1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait_ConsoleImpl::Index(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_BaseWithoutName_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_BaseWithoutName::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExternalData_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ExternalData::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExternalDataWithJSRef_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ExternalDataWithJSRef::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_c04b0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_GCed_57741::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_f300 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithCppHeapExternalJSRef::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithDynamicName_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithDynamicName::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithHeapRef_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithHeapRef::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithJSRef_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithJSRef::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithTracedReference_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithTracedReference::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_0089 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_950c::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_98e1 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ResetReferenceInDestructorObject::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ResettingPreFinalizer_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_ResettingPreFinalizer::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrappable_void_8_0_3bdce {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_Wrappable_a220b::Index())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrappable_void_8_0_2d76c {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, internal_GCInfoTrait_Wrappable_c7aff::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_WrappedContext_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_WrappedContext::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_WrappedData_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_WrappedData::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_4230 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_WrappedWithConservativeGCInCtor::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_CompactableHolder::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronContainer_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_EphemeronContainer::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_7d47 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_EphemeronContainerBacking::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronKey_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_EphemeronKey::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronValue_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_EphemeronValue::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithWeakMember_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_GCedWithWeakMember::Index())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_DummyWrappable_void_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait_DummyWrappable::Index())
    }
}

// Default space with >`kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_c37a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_DoubleWordAligned_void_16_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeDoubleWordAligned_void_16_0 {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_c37a {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_AllocationHandle_ref_usize_align_val_t_u16(
            handle,
            size,
            16,
            GCInfoTrait_AlignedCustomPadding_16::Index(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_DoubleWordAligned_void_16_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_AllocationHandle_ref_usize_align_val_t_u16(
            handle,
            size,
            16,
            GCInfoTrait_DoubleWordAligned::Index(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeDoubleWordAligned_void_16_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_AllocationHandle_ref_usize_align_val_t_u16(
            handle,
            size,
            16,
            GCInfoTrait_LargeDoubleWordAligned::Index(),
        )
    }
}

// Custom space with `kDefaultAlignment` byte alignment.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_9d4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_f9bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_0142 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCed1_CustomSpace1_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCed2_CustomSpace2_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCedFinal1_11b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCedFinal2_c28d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_4a63 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_d418 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_CustomSpaceForTest_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_e50b {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_9d4e {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait_MovableSampledGCed::Index(),
            CompactableCustomSpaceForSampler::kSpaceIndex,
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_f9bf {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            internal_GCInfoTrait_CompactableGCed_f0fe0::Index(),
            CustomSpaceIndex::new(CompactableCustomSpace::kSpaceIndex),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_0142 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            internal_GCInfoTrait_CompactableGCed_7af3a::Index(),
            CustomSpaceIndex::new(
                crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableCustomSpace::kSpaceIndex,
            ),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCed1_CustomSpace1_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait_CustomGCed1::Index(),
            CustomSpaceIndex::new(CustomSpace1::kSpaceIndex),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCed2_CustomSpace2_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait_CustomGCed2::Index(),
            CustomSpaceIndex::new(CustomSpace2::kSpaceIndex),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCedFinal1_11b8 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait_CustomGCedFinal1::Index(),
            CustomSpaceIndex::new(CustomSpace1::kSpaceIndex),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCedFinal2_c28d {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait_CustomGCedFinal2::Index(),
            CustomSpaceIndex::new(CustomSpace1::kSpaceIndex),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_4a63 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait_DefaultCompactableGCed::Index(),
            CustomSpaceIndex::new(DefaultCompactableCustomSpace::kSpaceIndex),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_d418 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait_NotCompactableGCed::Index(),
            CustomSpaceIndex::new(NotCompactableCustomSpace::kSpaceIndex),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_CustomSpaceForTest_8_0 {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            internal_GCInfoTrait_GCed_ec213::Index(),
            CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_e50b {
    #[inline]
    pub unsafe fn Invoke(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(handle, size, internal_GCInfoTrait_CompactableGCed_44718::Index(), CustomSpaceIndex::new(crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace::kSpaceIndex))
    }
}

// *
// Base trait that provides utilities for advancers users that have custom
// allocation needs (e.g., overriding size). It's expected that users override
// MakeGarbageCollectedTrait (see below) and inherit from
// MakeGarbageCollectedTraitBase and make use of the low-level primitives
// offered to allocate and construct an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_LargeNormalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_MovableSampledGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_MovableSampledHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_AlignedCustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_AllocatingFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CallbackInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_cb6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_9fa2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_Child_2a5eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_Child_20214 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ClassWithName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Cloner_Persistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Cloner_WeakPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Cloner_CrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Cloner_WeakCrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_f8a69 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_d1f65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CompactableHolder_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CompactableHolder_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CompactableHolder_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CustomGCed1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CustomGCed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CustomGCedFinal1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CustomGCedFinal2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_fb95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_DefaultCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_8ceb0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_b11fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_DestructionCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_DoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_DynamicallySized {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_DynamicallySizedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_EphemeronHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_a27a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_EphemeronHolderWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ExpectAtomicPause {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_LargeFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_NormalFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Foo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCInDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_128_2c795 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_128_b9905 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_128_cf184 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_131072_2dfe3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_131072_8a768 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_131072_893a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_1_6e83f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_1_83587 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_1_13ca4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_1_9a209 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCed_240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCed_256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_32_12ed7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_32_a4771 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_32_564a4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_64_01ee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_64_d9f60 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_64_282ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCed_65536 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_8_abe2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_8_aa0c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_292d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_93cd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_ae735 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_133c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_fa4d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_b79a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_c8127 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_9d99a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_ad30a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_80ae0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_a9888 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_a5733 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_2933b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_33a92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_c5aa5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_2f4b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_5d3d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedExpectSweepingOnOwningThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedHolder_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedHolder_GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedHolder_GCedWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedHolder_Mixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_cf24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedMixinApplication {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_34ee2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_07fdf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithCompositeWithVtable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithConstWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_b9cde {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_51c03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_13dd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithInlinedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithMembers {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_0b960 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_37e3a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_d9bc6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_4e61c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a750f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a9f9f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_2b2d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_d7be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithMultipleComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_9d86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_a763 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_7989 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithPostConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_HeapAllocatedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Holder_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_Holder_0be26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_Holder_e1833 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_KeyWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_LargeDoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_9d49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_LargeObjectGCDuringCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_LargeSampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_LinkedNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_MixinInstanceWithoutTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_MutatingPrefinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_1beb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_NoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_LargeNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_NormalNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_NonTraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_NotCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_NotConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ObjectWithEphemeronPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_OtherNoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ParentWithMixinPointer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_PointsBack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_RegularGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_SampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_SimpleGCed_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_SimpleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_SubClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_SubData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_SuperClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_TraceCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_TraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_WeakTableBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_WeakTableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedInherited {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ConsoleImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_BaseWithoutName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ExternalData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ExternalDataWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_a7157 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_GCed_0d30b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithDynamicName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithHeapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithTracedReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_48f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ResetReferenceInDestructorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_ResettingPreFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_Wrappable_a1d09 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_WrappedContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_WrappedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_WrappedWithConservativeGCInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_0b3f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_CompactableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_EphemeronContainer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_EphemeronContainerBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_EphemeronKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_EphemeronValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_GCedWithWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTraitBase_DummyWrappable {
    pub _empty: u8,
}

impl MakeGarbageCollectedTraitBase_LargeNormalObject {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNormalObject_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_MovableSampledGCed {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_9d4e::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_MovableSampledHolder {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_MovableSampledHolder_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_AlignedCustomPadding_16 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_c37a::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_AllocatingFinalizer {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_AllocatingFinalizer_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CallbackInCtor {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CallbackInCtor_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_cb6f {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_55c2::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_9fa2 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_1813::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Child_20214 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Child_void_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Child_2a5eb {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Child_void_8_1::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ClassWithName {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ClassWithName_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Cloner_Persistent {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Cloner_Persistent_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Cloner_WeakPersistent {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Cloner_WeakPersistent_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Cloner_CrossThreadPersistent {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_5cd0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Cloner_WeakCrossThreadPersistent {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_eee0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_f8a69 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_0142::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_d1f65 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_f9bf::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder_10 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_10_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder_1 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_1_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder_3 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_3_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ConcurrentlyTraceable_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CustomGCed1 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCed1_CustomSpace1_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CustomGCed2 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCed2_CustomSpace2_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CustomGCedFinal1 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCedFinal1_11b8::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CustomGCedFinal2 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomGCedFinal2_c28d::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_fb95 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_d292::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CustomPadding_16 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CustomPadding_16_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_DefaultCompactableGCed {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_4a63::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_8ceb0 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_DerivedGCed_void_8_1::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_b11fe {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_DerivedGCed_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_DestructionCounter {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_DestructionCounter_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_DoubleWordAligned {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_DoubleWordAligned_void_16_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_DynamicallySized {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_DynamicallySized_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_DynamicallySizedObject {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_DynamicallySizedObject_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronHolder {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronHolder_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_a27a {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_d4e4::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronHolderWithMixins {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_5dfe::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ExpectAtomicPause {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExpectAtomicPause_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_LargeFinalizable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeFinalizable_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_NormalFinalizable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalFinalizable_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Foo {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Foo_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCInDestructor {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCInDestructor_void_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_128_cf184 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_ad779::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_128_b9905 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_a32c7::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_128_2c795 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_9c1a5::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_131072_2dfe3 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_24d6b::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_131072_8a768 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_54abe::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_131072_893a9 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_00a11::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_1_83587 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_4058c::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_1_13ca4 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_b1621::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_1_6e83f {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_c3f2b::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_1_9a209 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_9ed36::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCed_240 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_240_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCed_256 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_256_void_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_32_a4771 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_1d47d::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_32_12ed7 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_c8948::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_32_564a4 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_02b6d::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_64_d9f60 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_cc14b::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_64_01ee9 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_2aaa4::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_64_282ec {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_c0e2a::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCed_65536 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_65536_void_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_8_aa0c0 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_44342::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_8_abe2b {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_3c6f9::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_c8127 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_7c84e::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_93cd4 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_87512::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_a9888 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_9bbea::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_ad30a {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_aa2f1::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_b79a7 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_5b958::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_80ae0 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_657fe::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_9d99a {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_c484e::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_a5733 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_72433::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_2f4b8 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_7d0d3::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_33a92 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_57bcf::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_133c7 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_1f7f3::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_5d3d8 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_cb255::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_292d2 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_4757e::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_ae735 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_d168f::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_fa4d9 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_befa2::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_2933b {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_14a0a::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_c5aa5 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_6c38c::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedExpectSweepingOnOwningThread {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_b8b7::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedHolder_ConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_1048::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedHolder_GCed {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_GCed_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedHolder_GCedWithCallback {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_17f4::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedHolder_Mixin {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_Mixin_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_cf24 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_b1bf::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedMixinApplication {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedMixinApplication_void_8_1::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_07fdf {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_f8434::Invoke(
            handle, size,
        )
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_71ffe::Invoke(
            handle, size,
        )
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_34ee2 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithCallback_void_8_0_a2b5d::Invoke(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithCallbackAndChild {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_1311::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithComposite {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithComposite_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithCompositeWithVtable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_e2f0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithConstWeakMember {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithConstWeakMember_void_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_51c03 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_1473::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_b9cde {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_e10d::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithDestructor {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithDestructor_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithFinalizer {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithFinalizer_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_3066::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_13dd {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ffff::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_94ec::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_700e::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInlinedArray {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithInlinedArray_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithMembers {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMembers_void_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_37e3a {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_a8455::Invoke(
            handle, size,
        )
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_0b960 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_fcfe6::Invoke(
            handle, size,
        )
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a9f9f {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_66d25::Invoke(
            handle, size,
        )
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_d9bc6 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_d1eaa::Invoke(
            handle, size,
        )
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a750f {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_d22d8::Invoke(
            handle, size,
        )
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_4e61c {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixin_void_8_1_a8e18::Invoke(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase_2b2d {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_8f08::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_d7be {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_fcbe::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithMixins {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithMixins_void_8_1::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithMultipleComposite {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_318e::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_9d86 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_1783::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_a763 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ee0e::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_7989 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_dc57::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithPostConstructionCallback {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_8b05::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_HeapAllocatedArray {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_HeapAllocatedArray_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Holder_GCedWithCallbackAndChild {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_a748::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Holder_e1833 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0_d1d33::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Holder_0be26 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Holder_void_8_0_00eac::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_1 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_c457::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_3569::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_KeyWithCallback {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_KeyWithCallback_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_LargeDoubleWordAligned {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeDoubleWordAligned_void_16_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_9d49 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_d1b6::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_LargeObjectGCDuringCtor {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeObjectGCDuringCtor_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_LargeSampledObject {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeSampledObject_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_LinkedNode {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LinkedNode_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_MixinInstanceWithoutTrace {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_8bcb::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_MutatingPrefinalizer {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_MutatingPrefinalizer_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_1beb {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_1d4a::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_NoName {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_NoName_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_LargeNonFinalizable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNonFinalizable_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_NormalNonFinalizable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalNonFinalizable_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_NonTraceableGCed {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_NonTraceableGCed_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_NotCompactableGCed {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_d418::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_NotConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_0ab4::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ObjectWithEphemeronPair {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ObjectWithEphemeronPair_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_OtherNoName {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_OtherNoName_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ParentWithMixinPointer {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ParentWithMixinPointer_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_PointsBack {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_PointsBack_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_RegularGCed {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_RegularGCed_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_SampledObject {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_SampledObject_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Large {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Large_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_SimpleGCed_16 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleGCed_16_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_Small {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Small_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_SimpleObject {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleObject_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_SubClass {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_SubClass_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_SubData {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_SubData_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_SuperClass {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_SuperClass_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_TraceCounter {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_TraceCounter_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_TraceableGCed {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_TraceableGCed_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_WeakTableBacking {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_WeakTableBacking_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_WeakTableHolder {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_WeakTableHolder_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedInherited {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedInherited_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ConsoleImpl {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ConsoleImpl_void_8_1::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_BaseWithoutName {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_BaseWithoutName_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ExternalData {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExternalData_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ExternalDataWithJSRef {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ExternalDataWithJSRef_void_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_a7157 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_CustomSpaceForTest_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_0d30b {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_void_8_0_c04b0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_f300::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithDynamicName {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithDynamicName_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithHeapRef {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithHeapRef_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithJSRef {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithJSRef_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithTracedReference {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithTracedReference_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_48f7 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_0089::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ResetReferenceInDestructorObject {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_98e1::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_ResettingPreFinalizer {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ResettingPreFinalizer_void_8_0::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Wrappable_a1d09 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrappable_void_8_0_2d76c::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_Wrappable_void_8_0_3bdce::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_WrappedContext {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_WrappedContext_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_WrappedData {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_WrappedData_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_WrappedWithConservativeGCInCtor {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_4230::Invoke(handle, size)
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_0b3f0 {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableGCed_e50b::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronContainer {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronContainer_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronContainerBacking {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_7d47::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronKey {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronKey_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronValue {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_EphemeronValue_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithWeakMember {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedWithWeakMember_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_DummyWrappable {
    #[inline(always)]
    pub unsafe fn Allocate(handle: *mut AllocationHandle, size: usize) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_DummyWrappable_void_8_0::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_LargeNormalObject {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_MovableSampledGCed {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_MovableSampledHolder {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_AlignedCustomPadding_16 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_AllocatingFinalizer {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CallbackInCtor {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_cb6f {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_9fa2 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Child_2a5eb {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Child_20214 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ClassWithName {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Cloner_Persistent {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Cloner_WeakPersistent {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Cloner_CrossThreadPersistent {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Cloner_WeakCrossThreadPersistent {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_d1f65 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_f8a69 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder_10 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder_1 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder_3 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CustomGCed1 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CustomGCed2 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CustomGCedFinal1 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CustomGCedFinal2 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_fb95 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CustomPadding_16 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_DefaultCompactableGCed {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_b11fe {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_8ceb0 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_DestructionCounter {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_DoubleWordAligned {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_DynamicallySized {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_DynamicallySizedObject {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronHolder {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_a27a {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronHolderWithMixins {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ExpectAtomicPause {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_LargeFinalizable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_NormalFinalizable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Foo {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCInDestructor {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_128_cf184 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_128_b9905 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_128_2c795 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_131072_2dfe3 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_131072_8a768 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_131072_893a9 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_1_9a209 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_1_6e83f {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_1_13ca4 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_1_83587 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCed_240 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCed_256 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_32_a4771 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_32_12ed7 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_32_564a4 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_64_282ec {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_64_d9f60 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_64_01ee9 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCed_65536 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_8_aa0c0 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_8_abe2b {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_292d2 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_c8127 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_2f4b8 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_5d3d8 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_80ae0 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_c5aa5 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_2933b {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_b79a7 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_93cd4 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_fa4d9 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_133c7 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_33a92 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_a5733 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_ae735 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_9d99a {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_ad30a {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_a9888 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedExpectSweepingOnOwningThread {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedHolder_ConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedHolder_GCed {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedHolder_GCedWithCallback {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedHolder_Mixin {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_cf24 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedMixinApplication {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_34ee2 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_07fdf {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithCallbackAndChild {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithComposite {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithCompositeWithVtable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithConstWeakMember {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_51c03 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_b9cde {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithDestructor {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithFinalizer {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_13dd {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInlinedArray {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithMembers {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_4e61c {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a9f9f {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_37e3a {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a750f {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_0b960 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_d9bc6 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_2b2d {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_d7be {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithMixins {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithMultipleComposite {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_9d86 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_a763 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_7989 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithPostConstructionCallback {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_HeapAllocatedArray {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Holder_GCedWithCallbackAndChild {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Holder_0be26 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Holder_e1833 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_1 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_KeyWithCallback {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_LargeDoubleWordAligned {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_9d49 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_LargeObjectGCDuringCtor {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_LargeSampledObject {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_LinkedNode {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_MixinInstanceWithoutTrace {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_MutatingPrefinalizer {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_1beb {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_NoName {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_LargeNonFinalizable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_NormalNonFinalizable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_NonTraceableGCed {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_NotCompactableGCed {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_NotConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ObjectWithEphemeronPair {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_OtherNoName {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ParentWithMixinPointer {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_PointsBack {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_RegularGCed {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_SampledObject {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Large {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_SimpleGCed_16 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_Small {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_SimpleObject {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_SubClass {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_SubData {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_SuperClass {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_TraceCounter {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_TraceableGCed {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_WeakTableBacking {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_WeakTableHolder {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedInherited {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ConsoleImpl {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_BaseWithoutName {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ExternalData {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ExternalDataWithJSRef {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_a7157 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_GCed_0d30b {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithDynamicName {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithHeapRef {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithJSRef {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithTracedReference {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_48f7 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ResetReferenceInDestructorObject {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_ResettingPreFinalizer {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_Wrappable_a1d09 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_WrappedContext {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_WrappedData {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_WrappedWithConservativeGCInCtor {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_0b3f0 {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronContainer {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronContainerBacking {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronKey {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_EphemeronValue {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithWeakMember {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

impl MakeGarbageCollectedTraitBase_DummyWrappable {
    #[inline(always)]
    pub unsafe fn MarkObjectAsFullyConstructed(payload: *const rt::c_void) {
        MakeGarbageCollectedTraitInternal::MarkObjectAsFullyConstructed(payload);
    }
}

// *
// Default trait class that specifies how to construct an object of type T.
// Advanced users may override how an object is constructed using the utilities
// that are provided through MakeGarbageCollectedTraitBase.
//
// Any trait overriding construction must
// - allocate through `MakeGarbageCollectedTraitBase<T>::Allocate`;
// - mark the object as fully constructed using
//  `MakeGarbageCollectedTraitBase<T>::MarkObjectAsFullyConstructed`;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_LargeNormalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_MovableSampledGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_MovableSampledHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_AlignedCustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_AllocatingFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CallbackInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_1c88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_588d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_Child_0a9e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_Child_b55cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ClassWithName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Cloner_Persistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Cloner_WeakPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Cloner_CrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Cloner_WeakCrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_CompactableGCed_2a4af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_CompactableGCed_69bb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CompactableHolder_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CompactableHolder_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CompactableHolder_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CustomGCed1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CustomGCed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CustomGCedFinal1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CustomGCedFinal2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_d804 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_DefaultCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_DerivedGCed_d1e57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_DerivedGCed_55d9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_DestructionCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_DoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_DynamicallySized {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_DynamicallySizedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_EphemeronHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_4bd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_EphemeronHolderWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ExpectAtomicPause {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_LargeFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_NormalFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Foo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCInDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_128_9b9c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_128_f9aec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_128_87e2f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_131072_0bbce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_131072_f5c66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_131072_26360 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_1_bf0f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_1_931ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_1_22b26 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_1_78414 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCed_240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCed_256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_32_e7aff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_32_f8aa5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_32_e8a85 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_64_dd3c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_64_3b4f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_64_f3a9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCed_65536 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_8_873d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_8_c2f62 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_4da08 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_67c74 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_99edc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_b0039 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_bf022 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_b3ed4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_a56d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_6f4c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_88eaf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_7f0d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_59a4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_58f2b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_109ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_e48ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_ace68 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_fd0bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_a6d81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedExpectSweepingOnOwningThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedHolder_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedHolder_GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedHolder_GCedWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedHolder_Mixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_591a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedMixinApplication {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithCallback_a75b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithCallback_59d6a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithCallback_76fd0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithCompositeWithVtable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithConstWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithCustomWeakCallback_47f53 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithCustomWeakCallback_164fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithInConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_f192 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithInlinedArray_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithInlinedArray_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithInlinedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithMembers {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithMixin_6d014 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithMixin_855b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithMixin_4de6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithMixin_f9a63 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithMixin_8eff6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCedWithMixin_33cbd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_7941 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_5e1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithMultipleComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_f3b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_e13d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_f66e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithPostConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_HeapAllocatedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Holder_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_Holder_f923a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_Holder_9e8d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_InConstructionWithYoungRef_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_InConstructionWithYoungRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_KeyWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_LargeDoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_368c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_LargeObjectGCDuringCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_LargeSampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_LinkedNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_MixinInstanceWithoutTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_MutatingPrefinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_df77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_NoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_LargeNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_NormalNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_NonTraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_NotCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_NotConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ObjectWithEphemeronPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_OtherNoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ParentWithMixinPointer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_PointsBack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_RegularGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_SampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_SimpleGCed_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_SimpleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_SubClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_SubData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_SuperClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_TraceCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_TraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_WeakTableBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_WeakTableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedInherited {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ConsoleImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_BaseWithoutName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ExternalData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ExternalDataWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_5f36d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_GCed_1da73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithDynamicName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithHeapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithTracedReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_637c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ResetReferenceInDestructorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_ResettingPreFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_Wrappable_0f7b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_Wrappable_e51b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_WrappedContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_WrappedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_WrappedWithConservativeGCInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cppgc_MakeGarbageCollectedTrait_CompactableGCed_65e36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_CompactableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_EphemeronContainer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_EphemeronContainerBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_EphemeronKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_EphemeronValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_GCedWithWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeGarbageCollectedTrait_DummyWrappable {
    pub _empty: u8,
}

impl MakeGarbageCollectedTrait_LargeNormalObject {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject {
        let memory = MakeGarbageCollectedTraitBase_LargeNormalObject::Allocate(
            handle,
            size_of::<
                CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
            >(),
        );
        let object: *mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject = rt::new_at(memory as *mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject, rt::zeroed!(CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject));
        MakeGarbageCollectedTraitBase_LargeNormalObject::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_MovableSampledGCed {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut MovableSampledGCed {
        let memory =
            MakeGarbageCollectedTraitBase_MovableSampledGCed::Allocate(handle, size_of::<MovableSampledGCed>());
        let object: *mut MovableSampledGCed = rt::new_at(memory as *mut MovableSampledGCed, MovableSampledGCed::new());
        MakeGarbageCollectedTraitBase_MovableSampledGCed::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_MovableSampledHolder {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut MovableSampledHolder {
        let memory =
            MakeGarbageCollectedTraitBase_MovableSampledHolder::Allocate(handle, size_of::<MovableSampledHolder>());
        let object: *mut MovableSampledHolder = memory as *mut MovableSampledHolder;
        MovableSampledHolder::ctor(object, args);
        MakeGarbageCollectedTraitBase_MovableSampledHolder::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_AlignedCustomPadding_16 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut AlignedCustomPadding_16 {
        let memory = MakeGarbageCollectedTraitBase_AlignedCustomPadding_16::Allocate(
            handle,
            size_of::<AlignedCustomPadding_16>(),
        );
        let object: *mut AlignedCustomPadding_16 =
            rt::new_at(memory as *mut AlignedCustomPadding_16, rt::zeroed!(AlignedCustomPadding_16));
        MakeGarbageCollectedTraitBase_AlignedCustomPadding_16::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_AllocatingFinalizer {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut AllocatingFinalizer {
        let memory =
            MakeGarbageCollectedTraitBase_AllocatingFinalizer::Allocate(handle, size_of::<AllocatingFinalizer>());
        let object: *mut AllocatingFinalizer =
            rt::new_at(memory as *mut AllocatingFinalizer, AllocatingFinalizer::new(args));
        MakeGarbageCollectedTraitBase_AllocatingFinalizer::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CallbackInCtor {
    #[inline]
    pub unsafe fn Call_Lambda(
        handle: *mut AllocationHandle,
        args: *mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda,
    ) -> *mut CallbackInCtor {
        let memory = MakeGarbageCollectedTraitBase_CallbackInCtor::Allocate(handle, size_of::<CallbackInCtor>());
        let object: *mut CallbackInCtor = memory as *mut CallbackInCtor;
        _ = CallbackInCtor::new_Lambda(*args);
        MakeGarbageCollectedTraitBase_CallbackInCtor::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_1c88 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CheckGCedWithMixinInConstructionBeforeInitializerList {
        let memory = MakeGarbageCollectedTraitBase_cb6f::Allocate(
            handle,
            size_of::<CheckGCedWithMixinInConstructionBeforeInitializerList>(),
        );
        let object: *mut CheckGCedWithMixinInConstructionBeforeInitializerList =
            memory as *mut CheckGCedWithMixinInConstructionBeforeInitializerList;
        CheckGCedWithMixinInConstructionBeforeInitializerList::ctor(object);
        MakeGarbageCollectedTraitBase_cb6f::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_588d {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CheckObjectInConstructionBeforeInitializerList {
        let memory = MakeGarbageCollectedTraitBase_9fa2::Allocate(
            handle,
            size_of::<CheckObjectInConstructionBeforeInitializerList>(),
        );
        let object: *mut CheckObjectInConstructionBeforeInitializerList =
            memory as *mut CheckObjectInConstructionBeforeInitializerList;
        CheckObjectInConstructionBeforeInitializerList::ctor(object);
        MakeGarbageCollectedTraitBase_9fa2::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_Child_0a9e6 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut Child {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Child_20214::Allocate(handle, size_of::<Child>());
        let object: *mut Child = rt::new_at(memory as *mut Child, Child::new());
        cppgc_MakeGarbageCollectedTraitBase_Child_20214::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_Child_b55cb {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Child_2a5eb::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child,
            crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_Child_2a5eb::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_ClassWithName {
    #[inline]
    pub unsafe fn Call_i8_array_ref(handle: *mut AllocationHandle, args: *const [i8; 11]) -> *mut ClassWithName {
        let memory = MakeGarbageCollectedTraitBase_ClassWithName::Allocate(handle, size_of::<ClassWithName>());
        let object: *mut ClassWithName =
            rt::new_at(memory as *mut ClassWithName, ClassWithName::new(args as *const i8));
        MakeGarbageCollectedTraitBase_ClassWithName::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Cloner_Persistent {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref_i32(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner_Persistent {
        let memory = MakeGarbageCollectedTraitBase_Cloner_Persistent::Allocate(handle, size_of::<Cloner_Persistent>());
        let object: *mut Cloner_Persistent =
            rt::new_at(memory as *mut Cloner_Persistent, Cloner_Persistent::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase_Cloner_Persistent::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_AllocationHandle_ref_usize(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner_Persistent {
        let memory = MakeGarbageCollectedTraitBase_Cloner_Persistent::Allocate(handle, size_of::<Cloner_Persistent>());
        let object: *mut Cloner_Persistent =
            rt::new_at(memory as *mut Cloner_Persistent, Cloner_Persistent::new(args, *args_3));
        MakeGarbageCollectedTraitBase_Cloner_Persistent::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Cloner_WeakPersistent {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref_i32(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner_WeakPersistent {
        let memory =
            MakeGarbageCollectedTraitBase_Cloner_WeakPersistent::Allocate(handle, size_of::<Cloner_WeakPersistent>());
        let object: *mut Cloner_WeakPersistent =
            rt::new_at(memory as *mut Cloner_WeakPersistent, Cloner_WeakPersistent::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase_Cloner_WeakPersistent::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_AllocationHandle_ref_usize(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner_WeakPersistent {
        let memory =
            MakeGarbageCollectedTraitBase_Cloner_WeakPersistent::Allocate(handle, size_of::<Cloner_WeakPersistent>());
        let object: *mut Cloner_WeakPersistent =
            rt::new_at(memory as *mut Cloner_WeakPersistent, Cloner_WeakPersistent::new(args, *args_3));
        MakeGarbageCollectedTraitBase_Cloner_WeakPersistent::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Cloner_CrossThreadPersistent {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref_i32(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner_CrossThreadPersistent {
        let memory = MakeGarbageCollectedTraitBase_Cloner_CrossThreadPersistent::Allocate(
            handle,
            size_of::<Cloner_CrossThreadPersistent>(),
        );
        let object: *mut Cloner_CrossThreadPersistent = rt::new_at(
            memory as *mut Cloner_CrossThreadPersistent,
            Cloner_CrossThreadPersistent::new(args, *args_3 as usize),
        );
        MakeGarbageCollectedTraitBase_Cloner_CrossThreadPersistent::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn Call_AllocationHandle_ref_usize(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner_CrossThreadPersistent {
        let memory = MakeGarbageCollectedTraitBase_Cloner_CrossThreadPersistent::Allocate(
            handle,
            size_of::<Cloner_CrossThreadPersistent>(),
        );
        let object: *mut Cloner_CrossThreadPersistent =
            rt::new_at(memory as *mut Cloner_CrossThreadPersistent, Cloner_CrossThreadPersistent::new(args, *args_3));
        MakeGarbageCollectedTraitBase_Cloner_CrossThreadPersistent::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_Cloner_WeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref_i32(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner_WeakCrossThreadPersistent {
        let memory = MakeGarbageCollectedTraitBase_Cloner_WeakCrossThreadPersistent::Allocate(
            handle,
            size_of::<Cloner_WeakCrossThreadPersistent>(),
        );
        let object: *mut Cloner_WeakCrossThreadPersistent = rt::new_at(
            memory as *mut Cloner_WeakCrossThreadPersistent,
            Cloner_WeakCrossThreadPersistent::new(args, *args_3 as usize),
        );
        MakeGarbageCollectedTraitBase_Cloner_WeakCrossThreadPersistent::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn Call_AllocationHandle_ref_usize(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner_WeakCrossThreadPersistent {
        let memory = MakeGarbageCollectedTraitBase_Cloner_WeakCrossThreadPersistent::Allocate(
            handle,
            size_of::<Cloner_WeakCrossThreadPersistent>(),
        );
        let object: *mut Cloner_WeakCrossThreadPersistent = rt::new_at(
            memory as *mut Cloner_WeakCrossThreadPersistent,
            Cloner_WeakCrossThreadPersistent::new(args, *args_3),
        );
        MakeGarbageCollectedTraitBase_Cloner_WeakCrossThreadPersistent::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_CompactableGCed_2a4af {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CompactableGCed {
        let memory =
            cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_d1f65::Allocate(handle, size_of::<CompactableGCed>());
        let object = memory as *mut CompactableGCed;
        cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_d1f65::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_CompactableGCed_69bb5 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_f8a69::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed,
            crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_f8a69::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_CompactableHolder_10 {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut CompactableHolder_10 {
        let memory =
            MakeGarbageCollectedTraitBase_CompactableHolder_10::Allocate(handle, size_of::<CompactableHolder_10>());
        let object: *mut CompactableHolder_10 = memory as *mut CompactableHolder_10;
        CompactableHolder_10::ctor(object, args);
        MakeGarbageCollectedTraitBase_CompactableHolder_10::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CompactableHolder_1 {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut CompactableHolder_1 {
        let memory =
            MakeGarbageCollectedTraitBase_CompactableHolder_1::Allocate(handle, size_of::<CompactableHolder_1>());
        let object: *mut CompactableHolder_1 = memory as *mut CompactableHolder_1;
        CompactableHolder_1::ctor(object, args);
        MakeGarbageCollectedTraitBase_CompactableHolder_1::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CompactableHolder_3 {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut CompactableHolder_3 {
        let memory =
            MakeGarbageCollectedTraitBase_CompactableHolder_3::Allocate(handle, size_of::<CompactableHolder_3>());
        let object: *mut CompactableHolder_3 = memory as *mut CompactableHolder_3;
        CompactableHolder_3::ctor(object, args);
        MakeGarbageCollectedTraitBase_CompactableHolder_3::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut ConcurrentlyTraceable {
        let memory =
            MakeGarbageCollectedTraitBase_ConcurrentlyTraceable::Allocate(handle, size_of::<ConcurrentlyTraceable>());
        let object = memory as *mut ConcurrentlyTraceable;
        MakeGarbageCollectedTraitBase_ConcurrentlyTraceable::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CustomGCed1 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CustomGCed1 {
        let memory = MakeGarbageCollectedTraitBase_CustomGCed1::Allocate(handle, size_of::<CustomGCed1>());
        let object = memory as *mut CustomGCed1;
        MakeGarbageCollectedTraitBase_CustomGCed1::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CustomGCed2 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CustomGCed2 {
        let memory = MakeGarbageCollectedTraitBase_CustomGCed2::Allocate(handle, size_of::<CustomGCed2>());
        let object = memory as *mut CustomGCed2;
        MakeGarbageCollectedTraitBase_CustomGCed2::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CustomGCedFinal1 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CustomGCedFinal1 {
        let memory = MakeGarbageCollectedTraitBase_CustomGCedFinal1::Allocate(handle, size_of::<CustomGCedFinal1>());
        let object = memory as *mut CustomGCedFinal1;
        MakeGarbageCollectedTraitBase_CustomGCedFinal1::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CustomGCedFinal2 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CustomGCedFinal2 {
        let memory = MakeGarbageCollectedTraitBase_CustomGCedFinal2::Allocate(handle, size_of::<CustomGCedFinal2>());
        let object = memory as *mut CustomGCedFinal2;
        MakeGarbageCollectedTraitBase_CustomGCedFinal2::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_d804 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CustomGCedWithDoubleWordAlignment {
        let memory =
            MakeGarbageCollectedTraitBase_fb95::Allocate(handle, size_of::<CustomGCedWithDoubleWordAlignment>());
        let object = memory as *mut CustomGCedWithDoubleWordAlignment;
        MakeGarbageCollectedTraitBase_fb95::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CustomPadding_16 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut CustomPadding_16 {
        let memory = MakeGarbageCollectedTraitBase_CustomPadding_16::Allocate(handle, size_of::<CustomPadding_16>());
        let object: *mut CustomPadding_16 = rt::new_at(memory as *mut CustomPadding_16, rt::zeroed!(CustomPadding_16));
        MakeGarbageCollectedTraitBase_CustomPadding_16::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_DefaultCompactableGCed {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut DefaultCompactableGCed {
        let memory =
            MakeGarbageCollectedTraitBase_DefaultCompactableGCed::Allocate(handle, size_of::<DefaultCompactableGCed>());
        let object = memory as *mut DefaultCompactableGCed;
        MakeGarbageCollectedTraitBase_DefaultCompactableGCed::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_DerivedGCed_55d9c {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut DerivedGCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_8ceb0::Allocate(handle, size_of::<DerivedGCed>());
        let object: *mut DerivedGCed = rt::new_at(memory as *mut DerivedGCed, DerivedGCed::new());
        cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_8ceb0::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_DerivedGCed_d1e57 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_b11fe::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_DerivedGCed_b11fe::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_DestructionCounter {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut DestructionCounter {
        let memory =
            MakeGarbageCollectedTraitBase_DestructionCounter::Allocate(handle, size_of::<DestructionCounter>());
        let object = memory as *mut DestructionCounter;
        MakeGarbageCollectedTraitBase_DestructionCounter::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_DoubleWordAligned {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut DoubleWordAligned {
        let memory = MakeGarbageCollectedTraitBase_DoubleWordAligned::Allocate(handle, size_of::<DoubleWordAligned>());
        let object = memory as *mut DoubleWordAligned;
        MakeGarbageCollectedTraitBase_DoubleWordAligned::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_DynamicallySized {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut DynamicallySized {
        let memory = MakeGarbageCollectedTraitBase_DynamicallySized::Allocate(handle, size_of::<DynamicallySized>());
        let object = memory as *mut DynamicallySized;
        MakeGarbageCollectedTraitBase_DynamicallySized::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_EphemeronHolder {
    #[inline]
    pub unsafe fn Call_GCed_ptr_ref_GCed_ptr_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut GCed,
        args_3: *mut *mut GCed,
    ) -> *mut EphemeronHolder {
        let memory = MakeGarbageCollectedTraitBase_EphemeronHolder::Allocate(handle, size_of::<EphemeronHolder>());
        let object: *mut EphemeronHolder = memory as *mut EphemeronHolder;
        EphemeronHolder::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_EphemeronHolder::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_GCed_ptr_ref_mutrtcvoid(
        handle: *mut AllocationHandle,
        args: *mut *mut GCed,
        args_3: *mut *mut rt::c_void,
    ) -> *mut EphemeronHolder {
        let memory = MakeGarbageCollectedTraitBase_EphemeronHolder::Allocate(handle, size_of::<EphemeronHolder>());
        let object: *mut EphemeronHolder = memory as *mut EphemeronHolder;
        EphemeronHolder::ctor(object, *args, std::ptr::null_mut::<GCed>());
        MakeGarbageCollectedTraitBase_EphemeronHolder::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_mutrtcvoid_GCed_ptr_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_3: *mut *mut GCed,
    ) -> *mut EphemeronHolder {
        let memory = MakeGarbageCollectedTraitBase_EphemeronHolder::Allocate(handle, size_of::<EphemeronHolder>());
        let object: *mut EphemeronHolder = memory as *mut EphemeronHolder;
        EphemeronHolder::ctor(object, std::ptr::null_mut::<GCed>(), *args_3);
        MakeGarbageCollectedTraitBase_EphemeronHolder::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_4bd6 {
    #[inline]
    pub unsafe fn Call_3f14(
        handle: *mut AllocationHandle,
        args: *mut *mut KeyWithCallback,
        args_3: *const *mut GCed,
    ) -> *mut EphemeronHolderForKeyWithCallback {
        let memory =
            MakeGarbageCollectedTraitBase_a27a::Allocate(handle, size_of::<EphemeronHolderForKeyWithCallback>());
        let object: *mut EphemeronHolderForKeyWithCallback = memory as *mut EphemeronHolderForKeyWithCallback;
        EphemeronHolderForKeyWithCallback::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_a27a::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_EphemeronHolderWithMixins {
    #[inline]
    pub unsafe fn Call_3f9b(
        handle: *mut AllocationHandle,
        args: *mut *mut GCedWithMixin,
        args_3: *mut *mut GCedWithMixin,
    ) -> *mut EphemeronHolderWithMixins {
        let memory = MakeGarbageCollectedTraitBase_EphemeronHolderWithMixins::Allocate(
            handle,
            size_of::<EphemeronHolderWithMixins>(),
        );
        let object: *mut EphemeronHolderWithMixins = memory as *mut EphemeronHolderWithMixins;
        EphemeronHolderWithMixins::ctor(
            object,
            if (*args).is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (**args).base_Mixin },
            if (*args_3).is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (**args_3).base_Mixin },
        );
        MakeGarbageCollectedTraitBase_EphemeronHolderWithMixins::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn Call_GCedWithMixin_ptr_ref_mutrtcvoid(
        handle: *mut AllocationHandle,
        args: *mut *mut GCedWithMixin,
        args_3: *mut *mut rt::c_void,
    ) -> *mut EphemeronHolderWithMixins {
        let memory = MakeGarbageCollectedTraitBase_EphemeronHolderWithMixins::Allocate(
            handle,
            size_of::<EphemeronHolderWithMixins>(),
        );
        let object: *mut EphemeronHolderWithMixins = memory as *mut EphemeronHolderWithMixins;
        EphemeronHolderWithMixins::ctor(
            object,
            if (*args).is_null() { std::ptr::null_mut::<Mixin>() } else { &raw mut (**args).base_Mixin },
            std::ptr::null_mut::<Mixin>(),
        );
        MakeGarbageCollectedTraitBase_EphemeronHolderWithMixins::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_ExpectAtomicPause {
    #[inline]
    pub unsafe fn Call_Heap_ref(handle: *mut AllocationHandle, args: *mut Heap) -> *mut ExpectAtomicPause {
        let memory = MakeGarbageCollectedTraitBase_ExpectAtomicPause::Allocate(handle, size_of::<ExpectAtomicPause>());
        let object: *mut ExpectAtomicPause = memory as *mut ExpectAtomicPause;
        ExpectAtomicPause::ctor(object, &raw mut (*args).base_HeapBase.base_HeapHandle);
        MakeGarbageCollectedTraitBase_ExpectAtomicPause::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_LargeFinalizable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut LargeFinalizable {
        let memory = MakeGarbageCollectedTraitBase_LargeFinalizable::Allocate(handle, size_of::<LargeFinalizable>());
        let object: *mut LargeFinalizable = memory as *mut LargeFinalizable;
        LargeFinalizable::ctor(object);
        MakeGarbageCollectedTraitBase_LargeFinalizable::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_NormalFinalizable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut NormalFinalizable {
        let memory = MakeGarbageCollectedTraitBase_NormalFinalizable::Allocate(handle, size_of::<NormalFinalizable>());
        let object: *mut NormalFinalizable = rt::new_at(memory as *mut NormalFinalizable, NormalFinalizable::new());
        MakeGarbageCollectedTraitBase_NormalFinalizable::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Foo {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut Foo {
        let memory = MakeGarbageCollectedTraitBase_Foo::Allocate(handle, size_of::<Foo>());
        let object: *mut Foo = memory as *mut Foo;
        _ = Foo::new();
        MakeGarbageCollectedTraitBase_Foo::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCInDestructor {
    #[inline]
    pub unsafe fn Call_Heap_ptr_ref(handle: *mut AllocationHandle, args: *mut *mut Heap) -> *mut GCInDestructor {
        let memory = MakeGarbageCollectedTraitBase_GCInDestructor::Allocate(handle, size_of::<GCInDestructor>());
        let object: *mut GCInDestructor = rt::new_at(memory as *mut GCInDestructor, GCInDestructor::new(*args));
        MakeGarbageCollectedTraitBase_GCInDestructor::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_128_87e2f {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_128 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_128_b9905::Allocate(handle, size_of::<GCed_128>());
        let object: *mut GCed_128 = memory as *mut GCed_128;
        *object = rt::zeroed!(GCed_128);
        GCed_128::ctor(object);
        cppgc_MakeGarbageCollectedTraitBase_GCed_128_b9905::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_128_9b9c0 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_128_2c795::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128 =
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128;
        *object = rt::zeroed!(crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128);
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128::ctor(object);
        cppgc_MakeGarbageCollectedTraitBase_GCed_128_2c795::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_128_f9aec {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_128 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_128_cf184::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed_128>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_128 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_128,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed_128),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_128_cf184::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_131072_0bbce {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_131072 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_131072_2dfe3::Allocate(handle, size_of::<GCed_131072>());
        let object: *mut GCed_131072 = memory as *mut GCed_131072;
        *object = rt::zeroed!(GCed_131072);
        GCed_131072::ctor(object);
        cppgc_MakeGarbageCollectedTraitBase_GCed_131072_2dfe3::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_131072_f5c66 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_131072_893a9::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072 =
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072;
        *object = rt::zeroed!(crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072);
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072::ctor(object);
        cppgc_MakeGarbageCollectedTraitBase_GCed_131072_893a9::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_131072_26360 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_131072 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_131072_8a768::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed_131072>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_131072 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_131072,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed_131072),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_131072_8a768::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_1_22b26 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_1 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_1_6e83f::Allocate(handle, size_of::<GCed_1>());
        let object: *mut GCed_1 = rt::new_at(memory as *mut GCed_1, GCed_1::new());
        cppgc_MakeGarbageCollectedTraitBase_GCed_1_6e83f::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_1_78414 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed_1 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_1_9a209::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed_1>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed_1 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed_1,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed_1),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_1_9a209::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_1_931ce {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_1 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_1_13ca4::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed_1>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_1 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_1,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed_1),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_1_13ca4::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_1_bf0f9 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_1 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_1_83587::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_1>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_1 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_1,
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_1::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_1_83587::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCed_240 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_240 {
        let memory = MakeGarbageCollectedTraitBase_GCed_240::Allocate(handle, size_of::<GCed_240>());
        let object: *mut GCed_240 = memory as *mut GCed_240;
        *object = rt::zeroed!(GCed_240);
        GCed_240::ctor(object);
        MakeGarbageCollectedTraitBase_GCed_240::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCed_256 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_256 {
        let memory = MakeGarbageCollectedTraitBase_GCed_256::Allocate(handle, size_of::<GCed_256>());
        let object: *mut GCed_256 = memory as *mut GCed_256;
        *object = rt::zeroed!(GCed_256);
        GCed_256::ctor(object);
        MakeGarbageCollectedTraitBase_GCed_256::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_32_e8a85 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_32 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_32_12ed7::Allocate(handle, size_of::<GCed_32>());
        let object: *mut GCed_32 = rt::new_at(memory as *mut GCed_32, GCed_32::new());
        cppgc_MakeGarbageCollectedTraitBase_GCed_32_12ed7::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_32_e7aff {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_32 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_32_564a4::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_32>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_32 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_32,
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_32::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_32_564a4::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_32_f8aa5 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_32 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_32_a4771::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed_32>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_32 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_32,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed_32),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_32_a4771::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_64_f3a9a {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_64 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_64_282ec::Allocate(handle, size_of::<GCed_64>());
        let object: *mut GCed_64 = rt::new_at(memory as *mut GCed_64, GCed_64::new());
        cppgc_MakeGarbageCollectedTraitBase_GCed_64_282ec::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_64_dd3c2 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_64 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_64_01ee9::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed_64>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_64 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_64,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed_64),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_64_01ee9::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_64_3b4f0 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_64 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_64_d9f60::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_64>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_64 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_64,
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_64::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_64_d9f60::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCed_65536 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_65536 {
        let memory = MakeGarbageCollectedTraitBase_GCed_65536::Allocate(handle, size_of::<GCed_65536>());
        let object: *mut GCed_65536 = rt::new_at(memory as *mut GCed_65536, rt::zeroed!(GCed_65536));
        MakeGarbageCollectedTraitBase_GCed_65536::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_8_873d8 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed_8 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_8_abe2b::Allocate(handle, size_of::<GCed_8>());
        let object: *mut GCed_8 = rt::new_at(memory as *mut GCed_8, GCed_8::new());
        cppgc_MakeGarbageCollectedTraitBase_GCed_8_abe2b::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_8_c2f62 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_8 {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_8_aa0c0::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_8>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_8 = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_8,
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_8::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_8_aa0c0::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_4da08 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_2f4b8::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed;
        cppgc_MakeGarbageCollectedTraitBase_GCed_2f4b8::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_b0039 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_ad30a::Allocate(handle, size_of::<GCed>());
        let object = memory as *mut GCed;
        cppgc_MakeGarbageCollectedTraitBase_GCed_ad30a::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_59a4e {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_133c7::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
            crate::test_::unittests::heap::cppgc::visitor_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_133c7::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_b3ed4 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_c5aa5::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_c5aa5::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_a6d81 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_80ae0::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed =
            memory as *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed;
        crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed::ctor(object);
        cppgc_MakeGarbageCollectedTraitBase_GCed_80ae0::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_a56d3 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_9d99a::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed;
        cppgc_MakeGarbageCollectedTraitBase_GCed_9d99a::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_6f4c1 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_33a92::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
            crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_33a92::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_ace68 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_b79a7::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
            crate::test_::unittests::heap::cppgc::marker_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_b79a7::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_fd0bf {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_a9888::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_a9888::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_e48ca {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_5d3d8::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_5d3d8::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_58f2b {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_2933b::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed,
            crate::test_::unittests::heap::cppgc::member_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_2933b::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_bf022 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_c8127::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_c8127::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_88eaf {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_292d2::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed;
        cppgc_MakeGarbageCollectedTraitBase_GCed_292d2::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_99edc {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_93cd4::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
            crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_93cd4::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_7f0d5 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::allocation_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_ae735::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::allocation_unittest::GCed;
        cppgc_MakeGarbageCollectedTraitBase_GCed_ae735::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_67c74 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_a5733::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed;
        cppgc_MakeGarbageCollectedTraitBase_GCed_a5733::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_109ad {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_fa4d9::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed;
        cppgc_MakeGarbageCollectedTraitBase_GCed_fa4d9::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_6f4c1 {
    #[inline]
    pub unsafe fn Call_GCed_ptr_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    ) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_33a92::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed =
            memory as *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed;
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed::ctor(object, *args);
        cppgc_MakeGarbageCollectedTraitBase_GCed_33a92::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedExpectSweepingOnOwningThread {
    #[inline]
    pub unsafe fn Call_Heap_ref(
        handle: *mut AllocationHandle,
        args: *mut Heap,
    ) -> *mut GCedExpectSweepingOnOwningThread {
        let memory = MakeGarbageCollectedTraitBase_GCedExpectSweepingOnOwningThread::Allocate(
            handle,
            size_of::<GCedExpectSweepingOnOwningThread>(),
        );
        let object: *mut GCedExpectSweepingOnOwningThread = rt::new_at(
            memory as *mut GCedExpectSweepingOnOwningThread,
            GCedExpectSweepingOnOwningThread::new(&raw const (*args).base_HeapBase.base_HeapHandle),
        );
        MakeGarbageCollectedTraitBase_GCedExpectSweepingOnOwningThread::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedHolder_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedHolder_ConcurrentlyTraceable {
        let memory = MakeGarbageCollectedTraitBase_GCedHolder_ConcurrentlyTraceable::Allocate(
            handle,
            size_of::<GCedHolder_ConcurrentlyTraceable>(),
        );
        let object: *mut GCedHolder_ConcurrentlyTraceable =
            rt::new_at(memory as *mut GCedHolder_ConcurrentlyTraceable, GCedHolder_ConcurrentlyTraceable::new());
        MakeGarbageCollectedTraitBase_GCedHolder_ConcurrentlyTraceable::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedHolder_GCed {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedHolder_GCed {
        let memory = MakeGarbageCollectedTraitBase_GCedHolder_GCed::Allocate(handle, size_of::<GCedHolder_GCed>());
        let object: *mut GCedHolder_GCed = rt::new_at(memory as *mut GCedHolder_GCed, GCedHolder_GCed::new());
        MakeGarbageCollectedTraitBase_GCedHolder_GCed::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedHolder_GCedWithCallback {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedHolder_GCedWithCallback {
        let memory = MakeGarbageCollectedTraitBase_GCedHolder_GCedWithCallback::Allocate(
            handle,
            size_of::<GCedHolder_GCedWithCallback>(),
        );
        let object: *mut GCedHolder_GCedWithCallback =
            rt::new_at(memory as *mut GCedHolder_GCedWithCallback, GCedHolder_GCedWithCallback::new());
        MakeGarbageCollectedTraitBase_GCedHolder_GCedWithCallback::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedHolder_Mixin {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedHolder_Mixin {
        let memory = MakeGarbageCollectedTraitBase_GCedHolder_Mixin::Allocate(handle, size_of::<GCedHolder_Mixin>());
        let object: *mut GCedHolder_Mixin = rt::new_at(memory as *mut GCedHolder_Mixin, GCedHolder_Mixin::new());
        MakeGarbageCollectedTraitBase_GCedHolder_Mixin::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_591a {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedHolder_NotConcurrentlyTraceable {
        let memory =
            MakeGarbageCollectedTraitBase_cf24::Allocate(handle, size_of::<GCedHolder_NotConcurrentlyTraceable>());
        let object: *mut GCedHolder_NotConcurrentlyTraceable =
            rt::new_at(memory as *mut GCedHolder_NotConcurrentlyTraceable, GCedHolder_NotConcurrentlyTraceable::new());
        MakeGarbageCollectedTraitBase_cf24::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedMixinApplication {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedMixinApplication {
        let memory =
            MakeGarbageCollectedTraitBase_GCedMixinApplication::Allocate(handle, size_of::<GCedMixinApplication>());
        let object: *mut GCedMixinApplication =
            rt::new_at(memory as *mut GCedMixinApplication, GCedMixinApplication::new());
        MakeGarbageCollectedTraitBase_GCedMixinApplication::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithCallback_76fd0 {
    #[inline]
    pub unsafe fn Call_Lambda(
        handle: *mut AllocationHandle,
        args: *mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda,
    ) -> *mut GCedWithCallback {
        let memory =
            cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_34ee2::Allocate(handle, size_of::<GCedWithCallback>());
        let object: *mut GCedWithCallback = memory as *mut GCedWithCallback;
        GCedWithCallback::ctor_Lambda(object, *args);
        cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_34ee2::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithCallback_59d6a {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_17058(
        handle: *mut AllocationHandle,
        args: *mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback =
            memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::local_ctor_Lambda_Lambda_224_67830(
            object, *args,
        );
        cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_a2800(
        handle: *mut AllocationHandle,
        args: *mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback =
            memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::local_ctor_Lambda_Lambda_224_4889b(
            object, *args,
        );
        cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn Call_Lambda_GCed_ptr(
        handle: *mut AllocationHandle,
        args: *mut RegisterInConstructionObject_Lambda,
        args_3: *mut *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback =
            memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::ctor_Lambda_GCed_ptr(
            object, *args, *args_3,
        );
        cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_1c451(
        handle: *mut AllocationHandle,
        args: *mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback =
            memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::local_ctor_Lambda_Lambda_224_7c43f(
            object, *args,
        );
        cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_1a90a::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithCallback_a75b2 {
    #[inline]
    pub unsafe fn Call_Lambda(
        handle: *mut AllocationHandle,
        args: *mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_07fdf::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback =
            memory as *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback::ctor_Lambda(object, *args);
        cppgc_MakeGarbageCollectedTraitBase_GCedWithCallback_07fdf::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn Call_GCed_ptr_Lambda(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
        args_3: *mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda,
    ) -> *mut GCedWithCallbackAndChild {
        let memory = MakeGarbageCollectedTraitBase_GCedWithCallbackAndChild::Allocate(
            handle,
            size_of::<GCedWithCallbackAndChild>(),
        );
        let object: *mut GCedWithCallbackAndChild = memory as *mut GCedWithCallbackAndChild;
        GCedWithCallbackAndChild::ctor_Lambda(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_GCedWithCallbackAndChild::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithComposite {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithComposite {
        let memory = MakeGarbageCollectedTraitBase_GCedWithComposite::Allocate(handle, size_of::<GCedWithComposite>());
        let object: *mut GCedWithComposite = rt::new_at(memory as *mut GCedWithComposite, GCedWithComposite::new());
        MakeGarbageCollectedTraitBase_GCedWithComposite::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithCompositeWithVtable {
        let memory = MakeGarbageCollectedTraitBase_GCedWithCompositeWithVtable::Allocate(
            handle,
            size_of::<GCedWithCompositeWithVtable>(),
        );
        let object: *mut GCedWithCompositeWithVtable =
            rt::new_at(memory as *mut GCedWithCompositeWithVtable, GCedWithCompositeWithVtable::new());
        MakeGarbageCollectedTraitBase_GCedWithCompositeWithVtable::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithConstWeakMember {
    #[inline]
    pub unsafe fn Call_ec4f(
        handle: *mut AllocationHandle,
        args: *const BasicPersistent_e05b,
    ) -> *mut GCedWithConstWeakMember {
        let memory = MakeGarbageCollectedTraitBase_GCedWithConstWeakMember::Allocate(
            handle,
            size_of::<GCedWithConstWeakMember>(),
        );
        let object: *mut GCedWithConstWeakMember = memory as *mut GCedWithConstWeakMember;
        GCedWithConstWeakMember::ctor(object, BasicPersistent_e05b::to_GCedWithMembers_ptr(args));
        MakeGarbageCollectedTraitBase_GCedWithConstWeakMember::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithCustomWeakCallback_164fd {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithCustomWeakCallback {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_51c03::Allocate(
            handle,
            size_of::<GCedWithCustomWeakCallback>(),
        );
        let object = memory as *mut GCedWithCustomWeakCallback;
        cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_51c03::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithCustomWeakCallback_47f53 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_b9cde::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback;
        cppgc_MakeGarbageCollectedTraitBase_GCedWithCustomWeakCallback_b9cde::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithDestructor {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithDestructor {
        let memory =
            MakeGarbageCollectedTraitBase_GCedWithDestructor::Allocate(handle, size_of::<GCedWithDestructor>());
        let object: *mut GCedWithDestructor =
            rt::new_at(memory as *mut GCedWithDestructor, GCedWithDestructor::new(false));
        MakeGarbageCollectedTraitBase_GCedWithDestructor::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithFinalizer {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithFinalizer {
        let memory = MakeGarbageCollectedTraitBase_GCedWithFinalizer::Allocate(handle, size_of::<GCedWithFinalizer>());
        let object: *mut GCedWithFinalizer = memory as *mut GCedWithFinalizer;
        _ = GCedWithFinalizer::new();
        MakeGarbageCollectedTraitBase_GCedWithFinalizer::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithInConstructionCallback {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_01f13(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback::Allocate(
            handle,
            size_of::<GCedWithInConstructionCallback>(),
        );
        let object: *mut GCedWithInConstructionCallback = memory as *mut GCedWithInConstructionCallback;
        GCedWithInConstructionCallback::local_ctor_Lambda_Lambda_200_d28af(object, *args);
        MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_e0012(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback::Allocate(
            handle,
            size_of::<GCedWithInConstructionCallback>(),
        );
        let object: *mut GCedWithInConstructionCallback = memory as *mut GCedWithInConstructionCallback;
        GCedWithInConstructionCallback::local_ctor_Lambda_Lambda_200_2164a(object, *args);
        MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_18970(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback::Allocate(
            handle,
            size_of::<GCedWithInConstructionCallback>(),
        );
        let object: *mut GCedWithInConstructionCallback = memory as *mut GCedWithInConstructionCallback;
        GCedWithInConstructionCallback::local_ctor_Lambda_Lambda_200_bdce8(object, *args);
        MakeGarbageCollectedTraitBase_GCedWithInConstructionCallback::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_f192 {
    #[inline]
    pub unsafe fn Call_Lambda(
        handle: *mut AllocationHandle,
        args: *mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda,
    ) -> *mut GCedWithInConstructionCallbackWithMember {
        let memory =
            MakeGarbageCollectedTraitBase_13dd::Allocate(handle, size_of::<GCedWithInConstructionCallbackWithMember>());
        let object: *mut GCedWithInConstructionCallbackWithMember =
            memory as *mut GCedWithInConstructionCallbackWithMember;
        GCedWithInConstructionCallbackWithMember::ctor_Lambda(object, *args);
        MakeGarbageCollectedTraitBase_13dd::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn Call_HeapHandle_ref_7e42(
        handle: *mut AllocationHandle,
        args: *mut HeapHandle,
        args_3: *mut AllocationHandle,
    ) -> *mut GCedWithInlinedArray_Large {
        let memory = MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large::Allocate(
            handle,
            size_of::<GCedWithInlinedArray_Large>(),
        );
        let object: *mut GCedWithInlinedArray_Large = memory as *mut GCedWithInlinedArray_Large;
        GCedWithInlinedArray_Large::ctor(object, args, args_3);
        MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn Call_HeapHandle_ref_4a41(
        handle: *mut AllocationHandle,
        args: *mut HeapHandle,
        args_3: *mut AllocationHandle,
    ) -> *mut GCedWithInlinedArray_Small {
        let memory = MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small::Allocate(
            handle,
            size_of::<GCedWithInlinedArray_Small>(),
        );
        let object: *mut GCedWithInlinedArray_Small = memory as *mut GCedWithInlinedArray_Small;
        GCedWithInlinedArray_Small::ctor(object, args, args_3);
        MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithInlinedArray {
    #[inline]
    pub unsafe fn Call_GCed_ptr_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    ) -> *mut GCedWithInlinedArray {
        let memory =
            MakeGarbageCollectedTraitBase_GCedWithInlinedArray::Allocate(handle, size_of::<GCedWithInlinedArray>());
        let object: *mut GCedWithInlinedArray = memory as *mut GCedWithInlinedArray;
        GCedWithInlinedArray::ctor(object, *args);
        MakeGarbageCollectedTraitBase_GCedWithInlinedArray::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithMembers {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithMembers {
        let memory = MakeGarbageCollectedTraitBase_GCedWithMembers::Allocate(handle, size_of::<GCedWithMembers>());
        let object: *mut GCedWithMembers = memory as *mut GCedWithMembers;
        GCedWithMembers::ctor(object);
        MakeGarbageCollectedTraitBase_GCedWithMembers::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_d688(
        handle: *mut AllocationHandle,
        args: *mut *mut GCedWithMembers,
        args_3: *mut *mut GCedWithMembers,
    ) -> *mut GCedWithMembers {
        let memory = MakeGarbageCollectedTraitBase_GCedWithMembers::Allocate(handle, size_of::<GCedWithMembers>());
        let object: *mut GCedWithMembers = memory as *mut GCedWithMembers;
        GCedWithMembers::ctor_GCedWithMembers_ptr(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_GCedWithMembers::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_mutrtcvoid_5494(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_3: *mut *mut GCedWithMembers,
    ) -> *mut GCedWithMembers {
        let memory = MakeGarbageCollectedTraitBase_GCedWithMembers::Allocate(handle, size_of::<GCedWithMembers>());
        let object: *mut GCedWithMembers = memory as *mut GCedWithMembers;
        GCedWithMembers::ctor_GCedWithMembers_ptr(object, std::ptr::null_mut::<GCedWithMembers>(), *args_3);
        MakeGarbageCollectedTraitBase_GCedWithMembers::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithMixin_f9a63 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_d9bc6::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin,
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_d9bc6::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithMixin_4de6d {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_4e61c::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin,
            crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_4e61c::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithMixin_6d014 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_0b960::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin,
            crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_0b960::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithMixin_8eff6 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_37e3a::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin,
            crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_37e3a::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithMixin_855b9 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithMixin {
        let memory =
            cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a750f::Allocate(handle, size_of::<GCedWithMixin>());
        let object: *mut GCedWithMixin = rt::new_at(memory as *mut GCedWithMixin, GCedWithMixin::new());
        cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a750f::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCedWithMixin_33cbd {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a9f9f::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin =
            memory as *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin;
        crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin::ctor(object);
        cppgc_MakeGarbageCollectedTraitBase_GCedWithMixin_a9f9f::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_7941 {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_bc2b5(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithMixinWithInConstructionCallback {
        let memory =
            MakeGarbageCollectedTraitBase_2b2d::Allocate(handle, size_of::<GCedWithMixinWithInConstructionCallback>());
        let object: *mut GCedWithMixinWithInConstructionCallback =
            memory as *mut GCedWithMixinWithInConstructionCallback;
        GCedWithMixinWithInConstructionCallback::local_ctor_Lambda_Lambda_218_cf279(object, *args);
        MakeGarbageCollectedTraitBase_2b2d::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_6852f(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithMixinWithInConstructionCallback {
        let memory =
            MakeGarbageCollectedTraitBase_2b2d::Allocate(handle, size_of::<GCedWithMixinWithInConstructionCallback>());
        let object: *mut GCedWithMixinWithInConstructionCallback =
            memory as *mut GCedWithMixinWithInConstructionCallback;
        GCedWithMixinWithInConstructionCallback::local_ctor_Lambda_Lambda_218_1bba9(object, *args);
        MakeGarbageCollectedTraitBase_2b2d::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_dc893(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithMixinWithInConstructionCallback {
        let memory =
            MakeGarbageCollectedTraitBase_2b2d::Allocate(handle, size_of::<GCedWithMixinWithInConstructionCallback>());
        let object: *mut GCedWithMixinWithInConstructionCallback =
            memory as *mut GCedWithMixinWithInConstructionCallback;
        GCedWithMixinWithInConstructionCallback::local_ctor_Lambda_Lambda_218_64729(object, *args);
        MakeGarbageCollectedTraitBase_2b2d::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_5e1d {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithMixinWithPostConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase_d7be::Allocate(
            handle,
            size_of::<GCedWithMixinWithPostConstructionCallback>(),
        );
        let object: *mut GCedWithMixinWithPostConstructionCallback = rt::new_at(
            memory as *mut GCedWithMixinWithPostConstructionCallback,
            GCedWithMixinWithPostConstructionCallback::new(),
        );
        MakeGarbageCollectedTraitBase_d7be::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithMixins {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithMixins {
        let memory = MakeGarbageCollectedTraitBase_GCedWithMixins::Allocate(handle, size_of::<GCedWithMixins>());
        let object: *mut GCedWithMixins = memory as *mut GCedWithMixins;
        GCedWithMixins::ctor(object);
        MakeGarbageCollectedTraitBase_GCedWithMixins::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithMultipleComposite {
        let memory = MakeGarbageCollectedTraitBase_GCedWithMultipleComposite::Allocate(
            handle,
            size_of::<GCedWithMultipleComposite>(),
        );
        let object: *mut GCedWithMultipleComposite =
            rt::new_at(memory as *mut GCedWithMultipleComposite, GCedWithMultipleComposite::new());
        MakeGarbageCollectedTraitBase_GCedWithMultipleComposite::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_f3b1 {
    #[inline]
    pub unsafe fn Call_usize(
        handle: *mut AllocationHandle,
        args: *mut usize,
    ) -> *mut GCedWithMultipleCompositeUninitializedVtable {
        let memory = MakeGarbageCollectedTraitBase_9d86::Allocate(
            handle,
            size_of::<GCedWithMultipleCompositeUninitializedVtable>(),
        );
        let object: *mut GCedWithMultipleCompositeUninitializedVtable =
            memory as *mut GCedWithMultipleCompositeUninitializedVtable;
        GCedWithMultipleCompositeUninitializedVtable::ctor(object, *args);
        MakeGarbageCollectedTraitBase_9d86::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_e13d {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithMultipleMember_Member_GCedWithComposite {
        let memory = MakeGarbageCollectedTraitBase_a763::Allocate(
            handle,
            size_of::<GCedWithMultipleMember_Member_GCedWithComposite>(),
        );
        let object: *mut GCedWithMultipleMember_Member_GCedWithComposite = rt::new_at(
            memory as *mut GCedWithMultipleMember_Member_GCedWithComposite,
            GCedWithMultipleMember_Member_GCedWithComposite::new(),
        );
        MakeGarbageCollectedTraitBase_a763::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_f66e {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithMultipleMember_d124 {
        let memory = MakeGarbageCollectedTraitBase_7989::Allocate(handle, size_of::<GCedWithMultipleMember_d124>());
        let object: *mut GCedWithMultipleMember_d124 = memory as *mut GCedWithMultipleMember_d124;
        GCedWithMultipleMember_d124::ctor(object);
        MakeGarbageCollectedTraitBase_7989::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithPostConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase_GCedWithPostConstructionCallback::Allocate(
            handle,
            size_of::<GCedWithPostConstructionCallback>(),
        );
        let object: *mut GCedWithPostConstructionCallback =
            rt::new_at(memory as *mut GCedWithPostConstructionCallback, GCedWithPostConstructionCallback::new());
        MakeGarbageCollectedTraitBase_GCedWithPostConstructionCallback::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_HeapAllocatedArray {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut HeapAllocatedArray {
        let memory =
            MakeGarbageCollectedTraitBase_HeapAllocatedArray::Allocate(handle, size_of::<HeapAllocatedArray>());
        let object: *mut HeapAllocatedArray = memory as *mut HeapAllocatedArray;
        HeapAllocatedArray::ctor(object);
        MakeGarbageCollectedTraitBase_HeapAllocatedArray::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Holder_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut Holder_GCedWithCallbackAndChild {
        let memory = MakeGarbageCollectedTraitBase_Holder_GCedWithCallbackAndChild::Allocate(
            handle,
            size_of::<Holder_GCedWithCallbackAndChild>(),
        );
        let object: *mut Holder_GCedWithCallbackAndChild =
            rt::new_at(memory as *mut Holder_GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild::new());
        MakeGarbageCollectedTraitBase_Holder_GCedWithCallbackAndChild::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_Holder_9e8d8 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut Holder {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Holder_0be26::Allocate(handle, size_of::<Holder>());
        let object: *mut Holder = rt::new_at(memory as *mut Holder, Holder::new());
        cppgc_MakeGarbageCollectedTraitBase_Holder_0be26::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_Holder_f923a {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Holder_e1833::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder,
            crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_Holder_e1833::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_InConstructionWithYoungRef_1 {
    #[inline]
    pub unsafe fn Call_0d3d(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test,
    ) -> *mut InConstructionWithYoungRef_1 {
        let memory = MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_1::Allocate(
            handle,
            size_of::<InConstructionWithYoungRef_1>(),
        );
        let object: *mut InConstructionWithYoungRef_1 = memory as *mut InConstructionWithYoungRef_1;
        InConstructionWithYoungRef_1::ctor(object, args as *mut MinorGCTest);
        MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_1::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn Call_e31e(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test,
    ) -> *mut InConstructionWithYoungRef_1 {
        let memory = MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_1::Allocate(
            handle,
            size_of::<InConstructionWithYoungRef_1>(),
        );
        let object: *mut InConstructionWithYoungRef_1 = memory as *mut InConstructionWithYoungRef_1;
        InConstructionWithYoungRef_1::ctor(object, args as *mut MinorGCTest);
        MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_1::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_InConstructionWithYoungRef_0 {
    #[inline]
    pub unsafe fn Call_8623(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test,
    ) -> *mut InConstructionWithYoungRef_0 {
        let memory = MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0::Allocate(
            handle,
            size_of::<InConstructionWithYoungRef_0>(),
        );
        let object: *mut InConstructionWithYoungRef_0 = memory as *mut InConstructionWithYoungRef_0;
        InConstructionWithYoungRef_0::ctor(object, args as *mut MinorGCTest);
        MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn Call_1849(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test,
    ) -> *mut InConstructionWithYoungRef_0 {
        let memory = MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0::Allocate(
            handle,
            size_of::<InConstructionWithYoungRef_0>(),
        );
        let object: *mut InConstructionWithYoungRef_0 = memory as *mut InConstructionWithYoungRef_0;
        InConstructionWithYoungRef_0::ctor(object, args as *mut MinorGCTest);
        MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn Call_da43(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test,
    ) -> *mut InConstructionWithYoungRef_0 {
        let memory = MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0::Allocate(
            handle,
            size_of::<InConstructionWithYoungRef_0>(),
        );
        let object: *mut InConstructionWithYoungRef_0 = memory as *mut InConstructionWithYoungRef_0;
        InConstructionWithYoungRef_0::ctor(object, args as *mut MinorGCTest);
        MakeGarbageCollectedTraitBase_InConstructionWithYoungRef_0::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_KeyWithCallback {
    #[inline]
    pub unsafe fn Call_Lambda(
        handle: *mut AllocationHandle,
        args: *mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda,
    ) -> *mut KeyWithCallback {
        let memory = MakeGarbageCollectedTraitBase_KeyWithCallback::Allocate(handle, size_of::<KeyWithCallback>());
        let object: *mut KeyWithCallback = memory as *mut KeyWithCallback;
        KeyWithCallback::ctor_Lambda(object, *args);
        MakeGarbageCollectedTraitBase_KeyWithCallback::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_LargeDoubleWordAligned {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut LargeDoubleWordAligned {
        let memory =
            MakeGarbageCollectedTraitBase_LargeDoubleWordAligned::Allocate(handle, size_of::<LargeDoubleWordAligned>());
        let object: *mut LargeDoubleWordAligned = memory as *mut LargeDoubleWordAligned;
        *object = rt::zeroed!(LargeDoubleWordAligned);
        LargeDoubleWordAligned::ctor(object);
        MakeGarbageCollectedTraitBase_LargeDoubleWordAligned::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_368c {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut LargeObjectCheckingPayloadForZeroMemory {
        let memory =
            MakeGarbageCollectedTraitBase_9d49::Allocate(handle, size_of::<LargeObjectCheckingPayloadForZeroMemory>());
        let object: *mut LargeObjectCheckingPayloadForZeroMemory =
            memory as *mut LargeObjectCheckingPayloadForZeroMemory;
        LargeObjectCheckingPayloadForZeroMemory::ctor(object);
        MakeGarbageCollectedTraitBase_9d49::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_LargeObjectGCDuringCtor {
    #[inline]
    pub unsafe fn Call_Heap_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::include::cppgc::heap::Heap,
    ) -> *mut LargeObjectGCDuringCtor {
        let memory = MakeGarbageCollectedTraitBase_LargeObjectGCDuringCtor::Allocate(
            handle,
            size_of::<LargeObjectGCDuringCtor>(),
        );
        let object: *mut LargeObjectGCDuringCtor = memory as *mut LargeObjectGCDuringCtor;
        LargeObjectGCDuringCtor::ctor(object, *args);
        MakeGarbageCollectedTraitBase_LargeObjectGCDuringCtor::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_LargeSampledObject {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut LargeSampledObject {
        let memory =
            MakeGarbageCollectedTraitBase_LargeSampledObject::Allocate(handle, size_of::<LargeSampledObject>());
        let object: *mut LargeSampledObject =
            rt::new_at(memory as *mut LargeSampledObject, rt::zeroed!(LargeSampledObject));
        MakeGarbageCollectedTraitBase_LargeSampledObject::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_LinkedNode {
    #[inline]
    pub unsafe fn Call_LinkedNode_ptr(handle: *mut AllocationHandle, args: *mut *mut LinkedNode) -> *mut LinkedNode {
        let memory = MakeGarbageCollectedTraitBase_LinkedNode::Allocate(handle, size_of::<LinkedNode>());
        let object: *mut LinkedNode = memory as *mut LinkedNode;
        LinkedNode::ctor(object, *args);
        MakeGarbageCollectedTraitBase_LinkedNode::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_mutrtcvoid(handle: *mut AllocationHandle, args: *mut *mut rt::c_void) -> *mut LinkedNode {
        let memory = MakeGarbageCollectedTraitBase_LinkedNode::Allocate(handle, size_of::<LinkedNode>());
        let object: *mut LinkedNode = memory as *mut LinkedNode;
        LinkedNode::ctor(object, std::ptr::null_mut::<LinkedNode>());
        MakeGarbageCollectedTraitBase_LinkedNode::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_MixinInstanceWithoutTrace {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut MixinInstanceWithoutTrace {
        let memory = MakeGarbageCollectedTraitBase_MixinInstanceWithoutTrace::Allocate(
            handle,
            size_of::<MixinInstanceWithoutTrace>(),
        );
        let object: *mut MixinInstanceWithoutTrace =
            rt::new_at(memory as *mut MixinInstanceWithoutTrace, MixinInstanceWithoutTrace::new());
        MakeGarbageCollectedTraitBase_MixinInstanceWithoutTrace::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_MutatingPrefinalizer {
    #[inline]
    pub unsafe fn Call_LinkedNode_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut LinkedNode,
    ) -> *mut MutatingPrefinalizer {
        let memory =
            MakeGarbageCollectedTraitBase_MutatingPrefinalizer::Allocate(handle, size_of::<MutatingPrefinalizer>());
        let object: *mut MutatingPrefinalizer = memory as *mut MutatingPrefinalizer;
        MutatingPrefinalizer::ctor(object, *args);
        MakeGarbageCollectedTraitBase_MutatingPrefinalizer::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_df77 {
    #[inline]
    pub unsafe fn Call_MinorGCTest_ref_usize_usize_ref(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest,
        args_3: *mut usize,
        args_4: *mut usize,
    ) -> *mut NestedInConstructionWithYoungRef_0 {
        let memory =
            MakeGarbageCollectedTraitBase_1beb::Allocate(handle, size_of::<NestedInConstructionWithYoungRef_0>());
        let object: *mut NestedInConstructionWithYoungRef_0 = memory as *mut NestedInConstructionWithYoungRef_0;
        NestedInConstructionWithYoungRef_0::ctor_usize(object, args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase_1beb::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_0232(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest_RevisitNestedInConstructionObjects_Test,
        args_3: *mut i32,
    ) -> *mut NestedInConstructionWithYoungRef_0 {
        let memory =
            MakeGarbageCollectedTraitBase_1beb::Allocate(handle, size_of::<NestedInConstructionWithYoungRef_0>());
        let object: *mut NestedInConstructionWithYoungRef_0 = memory as *mut NestedInConstructionWithYoungRef_0;
        NestedInConstructionWithYoungRef_0::ctor(object, args as *mut MinorGCTest, *args_3 as usize);
        MakeGarbageCollectedTraitBase_1beb::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_NoName {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut NoName {
        let memory = MakeGarbageCollectedTraitBase_NoName::Allocate(handle, size_of::<NoName>());
        let object: *mut NoName = rt::new_at(memory as *mut NoName, NoName::new());
        MakeGarbageCollectedTraitBase_NoName::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_LargeNonFinalizable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut LargeNonFinalizable {
        let memory =
            MakeGarbageCollectedTraitBase_LargeNonFinalizable::Allocate(handle, size_of::<LargeNonFinalizable>());
        let object: *mut LargeNonFinalizable = memory as *mut LargeNonFinalizable;
        *object = rt::zeroed!(LargeNonFinalizable);
        LargeNonFinalizable::ctor(object);
        MakeGarbageCollectedTraitBase_LargeNonFinalizable::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_NormalNonFinalizable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut NormalNonFinalizable {
        let memory =
            MakeGarbageCollectedTraitBase_NormalNonFinalizable::Allocate(handle, size_of::<NormalNonFinalizable>());
        let object: *mut NormalNonFinalizable =
            rt::new_at(memory as *mut NormalNonFinalizable, NormalNonFinalizable::new());
        MakeGarbageCollectedTraitBase_NormalNonFinalizable::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_NonTraceableGCed {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut NonTraceableGCed {
        let memory = MakeGarbageCollectedTraitBase_NonTraceableGCed::Allocate(handle, size_of::<NonTraceableGCed>());
        let object: *mut NonTraceableGCed = rt::new_at(memory as *mut NonTraceableGCed, NonTraceableGCed::new());
        MakeGarbageCollectedTraitBase_NonTraceableGCed::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_NotCompactableGCed {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut NotCompactableGCed {
        let memory =
            MakeGarbageCollectedTraitBase_NotCompactableGCed::Allocate(handle, size_of::<NotCompactableGCed>());
        let object = memory as *mut NotCompactableGCed;
        MakeGarbageCollectedTraitBase_NotCompactableGCed::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_NotConcurrentlyTraceable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut NotConcurrentlyTraceable {
        let memory = MakeGarbageCollectedTraitBase_NotConcurrentlyTraceable::Allocate(
            handle,
            size_of::<NotConcurrentlyTraceable>(),
        );
        let object = memory as *mut NotConcurrentlyTraceable;
        MakeGarbageCollectedTraitBase_NotConcurrentlyTraceable::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_ObjectWithEphemeronPair {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut ObjectWithEphemeronPair {
        let memory = MakeGarbageCollectedTraitBase_ObjectWithEphemeronPair::Allocate(
            handle,
            size_of::<ObjectWithEphemeronPair>(),
        );
        let object: *mut ObjectWithEphemeronPair = memory as *mut ObjectWithEphemeronPair;
        ObjectWithEphemeronPair::ctor(object, args);
        MakeGarbageCollectedTraitBase_ObjectWithEphemeronPair::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_OtherNoName {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut OtherNoName {
        let memory = MakeGarbageCollectedTraitBase_OtherNoName::Allocate(handle, size_of::<OtherNoName>());
        let object: *mut OtherNoName = rt::new_at(memory as *mut OtherNoName, OtherNoName::new());
        MakeGarbageCollectedTraitBase_OtherNoName::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_ParentWithMixinPointer {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut ParentWithMixinPointer {
        let memory =
            MakeGarbageCollectedTraitBase_ParentWithMixinPointer::Allocate(handle, size_of::<ParentWithMixinPointer>());
        let object: *mut ParentWithMixinPointer =
            rt::new_at(memory as *mut ParentWithMixinPointer, ParentWithMixinPointer::new());
        MakeGarbageCollectedTraitBase_ParentWithMixinPointer::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_PointsBack {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut PointsBack {
        let memory = MakeGarbageCollectedTraitBase_PointsBack::Allocate(handle, size_of::<PointsBack>());
        let object: *mut PointsBack = rt::new_at(memory as *mut PointsBack, PointsBack::new());
        MakeGarbageCollectedTraitBase_PointsBack::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_RegularGCed {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut RegularGCed {
        let memory = MakeGarbageCollectedTraitBase_RegularGCed::Allocate(handle, size_of::<RegularGCed>());
        let object = memory as *mut RegularGCed;
        MakeGarbageCollectedTraitBase_RegularGCed::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_SampledObject {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut SampledObject {
        let memory = MakeGarbageCollectedTraitBase_SampledObject::Allocate(handle, size_of::<SampledObject>());
        let object: *mut SampledObject = rt::new_at(memory as *mut SampledObject, rt::zeroed!(SampledObject));
        MakeGarbageCollectedTraitBase_SampledObject::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Large {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut Large {
        let memory = MakeGarbageCollectedTraitBase_Large::Allocate(handle, size_of::<Large>());
        let object: *mut Large = memory as *mut Large;
        *object = rt::zeroed!(Large);
        Large::ctor(object);
        MakeGarbageCollectedTraitBase_Large::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_SimpleGCed_16 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut SimpleGCed_16 {
        let memory = MakeGarbageCollectedTraitBase_SimpleGCed_16::Allocate(handle, size_of::<SimpleGCed_16>());
        let object: *mut SimpleGCed_16 = rt::new_at(memory as *mut SimpleGCed_16, SimpleGCed_16::new());
        MakeGarbageCollectedTraitBase_SimpleGCed_16::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Small {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut Small {
        let memory = MakeGarbageCollectedTraitBase_Small::Allocate(handle, size_of::<Small>());
        let object: *mut Small = rt::new_at(memory as *mut Small, Small::new());
        MakeGarbageCollectedTraitBase_Small::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_SimpleObject {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut SimpleObject {
        let memory = MakeGarbageCollectedTraitBase_SimpleObject::Allocate(handle, size_of::<SimpleObject>());
        let object = memory as *mut SimpleObject;
        MakeGarbageCollectedTraitBase_SimpleObject::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_SubClass {
    #[inline]
    pub unsafe fn Call_0048(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut BasicPersistent_PointsBack_6ce3,
    ) -> *mut SubClass {
        let memory = MakeGarbageCollectedTraitBase_SubClass::Allocate(handle, size_of::<SubClass>());
        let object: *mut SubClass = memory as *mut SubClass;
        SubClass::ctor(object, args, BasicPersistent_PointsBack_6ce3::to_PointsBack_ptr(args_3));
        MakeGarbageCollectedTraitBase_SubClass::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_SubData {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut SubData {
        let memory = MakeGarbageCollectedTraitBase_SubData::Allocate(handle, size_of::<SubData>());
        let object: *mut SubData = memory as *mut SubData;
        _ = SubData::new();
        MakeGarbageCollectedTraitBase_SubData::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_SuperClass {
    #[inline]
    pub unsafe fn Call_32dd(
        handle: *mut AllocationHandle,
        args: *mut BasicPersistent_PointsBack_6ce3,
    ) -> *mut SuperClass {
        let memory = MakeGarbageCollectedTraitBase_SuperClass::Allocate(handle, size_of::<SuperClass>());
        let object: *mut SuperClass = memory as *mut SuperClass;
        SuperClass::ctor(object, BasicPersistent_PointsBack_6ce3::to_PointsBack_ptr(args));
        MakeGarbageCollectedTraitBase_SuperClass::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_TraceCounter {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut TraceCounter {
        let memory = MakeGarbageCollectedTraitBase_TraceCounter::Allocate(handle, size_of::<TraceCounter>());
        let object: *mut TraceCounter = rt::new_at(memory as *mut TraceCounter, TraceCounter::new());
        MakeGarbageCollectedTraitBase_TraceCounter::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_TraceableGCed {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut TraceableGCed {
        let memory = MakeGarbageCollectedTraitBase_TraceableGCed::Allocate(handle, size_of::<TraceableGCed>());
        let object: *mut TraceableGCed = rt::new_at(memory as *mut TraceableGCed, TraceableGCed::new());
        MakeGarbageCollectedTraitBase_TraceableGCed::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_WeakTableBacking {
    #[inline]
    pub unsafe fn Call_GCed_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    ) -> *mut WeakTableBacking {
        let memory = MakeGarbageCollectedTraitBase_WeakTableBacking::Allocate(handle, size_of::<WeakTableBacking>());
        let object: *mut WeakTableBacking = memory as *mut WeakTableBacking;
        WeakTableBacking::ctor(object, *args);
        MakeGarbageCollectedTraitBase_WeakTableBacking::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_WeakTableHolder {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut WeakTableHolder {
        let memory = MakeGarbageCollectedTraitBase_WeakTableHolder::Allocate(handle, size_of::<WeakTableHolder>());
        let object: *mut WeakTableHolder = memory as *mut WeakTableHolder;
        WeakTableHolder::ctor(object, args);
        MakeGarbageCollectedTraitBase_WeakTableHolder::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedInherited {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedInherited {
        let memory = MakeGarbageCollectedTraitBase_GCedInherited::Allocate(handle, size_of::<GCedInherited>());
        let object: *mut GCedInherited = memory as *mut GCedInherited;
        GCedInherited::ctor(object);
        MakeGarbageCollectedTraitBase_GCedInherited::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_ConsoleImpl {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut ConsoleImpl {
        let memory = MakeGarbageCollectedTraitBase_ConsoleImpl::Allocate(handle, size_of::<ConsoleImpl>());
        let object: *mut ConsoleImpl = rt::new_at(memory as *mut ConsoleImpl, ConsoleImpl::new());
        MakeGarbageCollectedTraitBase_ConsoleImpl::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_BaseWithoutName {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut BaseWithoutName {
        let memory = MakeGarbageCollectedTraitBase_BaseWithoutName::Allocate(handle, size_of::<BaseWithoutName>());
        let object: *mut BaseWithoutName = rt::new_at(memory as *mut BaseWithoutName, BaseWithoutName::new());
        MakeGarbageCollectedTraitBase_BaseWithoutName::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_ExternalData {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut ExternalData {
        let memory = MakeGarbageCollectedTraitBase_ExternalData::Allocate(handle, size_of::<ExternalData>());
        let object = memory as *mut ExternalData;
        MakeGarbageCollectedTraitBase_ExternalData::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut ExternalDataWithJSRef {
        let memory =
            MakeGarbageCollectedTraitBase_ExternalDataWithJSRef::Allocate(handle, size_of::<ExternalDataWithJSRef>());
        let object: *mut ExternalDataWithJSRef =
            rt::new_at(memory as *mut ExternalDataWithJSRef, ExternalDataWithJSRef::new());
        MakeGarbageCollectedTraitBase_ExternalDataWithJSRef::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_5f36d {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_a7157::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
            rt::zeroed!(crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_a7157::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_GCed_1da73 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_GCed_0d30b::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_GCed_0d30b::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithCppHeapExternalJSRef {
        let memory = MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef::Allocate(
            handle,
            size_of::<GCedWithCppHeapExternalJSRef>(),
        );
        let object: *mut GCedWithCppHeapExternalJSRef =
            rt::new_at(memory as *mut GCedWithCppHeapExternalJSRef, GCedWithCppHeapExternalJSRef::new());
        MakeGarbageCollectedTraitBase_GCedWithCppHeapExternalJSRef::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithDynamicName {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithDynamicName {
        let memory =
            MakeGarbageCollectedTraitBase_GCedWithDynamicName::Allocate(handle, size_of::<GCedWithDynamicName>());
        let object: *mut GCedWithDynamicName =
            rt::new_at(memory as *mut GCedWithDynamicName, GCedWithDynamicName::new());
        MakeGarbageCollectedTraitBase_GCedWithDynamicName::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithHeapRef {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithHeapRef {
        let memory = MakeGarbageCollectedTraitBase_GCedWithHeapRef::Allocate(handle, size_of::<GCedWithHeapRef>());
        let object: *mut GCedWithHeapRef = rt::new_at(memory as *mut GCedWithHeapRef, GCedWithHeapRef::new());
        MakeGarbageCollectedTraitBase_GCedWithHeapRef::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithJSRef {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithJSRef {
        let memory = MakeGarbageCollectedTraitBase_GCedWithJSRef::Allocate(handle, size_of::<GCedWithJSRef>());
        let object: *mut GCedWithJSRef = rt::new_at(memory as *mut GCedWithJSRef, GCedWithJSRef::new());
        MakeGarbageCollectedTraitBase_GCedWithJSRef::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithTracedReference {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut GCedWithTracedReference {
        let memory = MakeGarbageCollectedTraitBase_GCedWithTracedReference::Allocate(
            handle,
            size_of::<GCedWithTracedReference>(),
        );
        let object: *mut GCedWithTracedReference =
            rt::new_at(memory as *mut GCedWithTracedReference, GCedWithTracedReference::new());
        MakeGarbageCollectedTraitBase_GCedWithTracedReference::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_637c {
    #[inline]
    pub unsafe fn Call_Heap_ptr_Local_Object_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::src::heap::heap::Heap,
        args_3: *mut Local_Object,
    ) -> *mut InConstructionObjectReferringToGlobalHandle {
        let memory = MakeGarbageCollectedTraitBase_48f7::Allocate(
            handle,
            size_of::<InConstructionObjectReferringToGlobalHandle>(),
        );
        let object: *mut InConstructionObjectReferringToGlobalHandle =
            memory as *mut InConstructionObjectReferringToGlobalHandle;
        InConstructionObjectReferringToGlobalHandle::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_48f7::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_ResetReferenceInDestructorObject {
    #[inline]
    pub unsafe fn Call_Heap_ptr_Local_Object_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::src::heap::heap::Heap,
        args_3: *mut Local_Object,
    ) -> *mut ResetReferenceInDestructorObject {
        let memory = MakeGarbageCollectedTraitBase_ResetReferenceInDestructorObject::Allocate(
            handle,
            size_of::<ResetReferenceInDestructorObject>(),
        );
        let object: *mut ResetReferenceInDestructorObject = memory as *mut ResetReferenceInDestructorObject;
        ResetReferenceInDestructorObject::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_ResetReferenceInDestructorObject::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_ResettingPreFinalizer {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_Local_Object(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local_Object,
    ) -> *mut ResettingPreFinalizer {
        let memory =
            MakeGarbageCollectedTraitBase_ResettingPreFinalizer::Allocate(handle, size_of::<ResettingPreFinalizer>());
        let object: *mut ResettingPreFinalizer = memory as *mut ResettingPreFinalizer;
        ResettingPreFinalizer::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_ResettingPreFinalizer::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_Wrappable_0f7b8 {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut Wrappable {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Wrappable_a1d09::Allocate(handle, size_of::<Wrappable>());
        let object: *mut Wrappable = rt::new_at(memory as *mut Wrappable, Wrappable::new());
        cppgc_MakeGarbageCollectedTraitBase_Wrappable_a1d09::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_Wrappable_e51b1 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
            crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable::new(),
        );
        cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_Isolate_ptr_Local_Object_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local_Object,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable =
            memory as *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
        crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable::ctor_Isolate_ptr(
            object, *args, *args_3,
        );
        cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_Wrappable_ref(
        handle: *mut AllocationHandle,
        args: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable =
            memory as *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
        crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable::local_ctor_Wrappable_ref_4db84(
            object, args,
        );
        cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_Wrappable(
        handle: *mut AllocationHandle,
        args: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
        let memory = cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable =
            memory as *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
        crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable::local_ctor_Wrappable_ref_43e7b(
            object, args,
        );
        cppgc_MakeGarbageCollectedTraitBase_Wrappable_8ab54::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_WrappedContext {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_e0d4(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local_Object,
        args_4: *mut Local_Context,
    ) -> *mut WrappedContext {
        let memory = MakeGarbageCollectedTraitBase_WrappedContext::Allocate(handle, size_of::<WrappedContext>());
        let object: *mut WrappedContext = memory as *mut WrappedContext;
        WrappedContext::ctor(object, *args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase_WrappedContext::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_WrappedData {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_Local_Private(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local_Private,
    ) -> *mut WrappedData {
        let memory = MakeGarbageCollectedTraitBase_WrappedData::Allocate(handle, size_of::<WrappedData>());
        let object: *mut WrappedData = memory as *mut WrappedData;
        WrappedData::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase_WrappedData::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_WrappedWithConservativeGCInCtor {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_84fb(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local_Private,
        args_4: *mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda,
    ) -> *mut WrappedWithConservativeGCInCtor {
        let memory = MakeGarbageCollectedTraitBase_WrappedWithConservativeGCInCtor::Allocate(
            handle,
            size_of::<WrappedWithConservativeGCInCtor>(),
        );
        let object: *mut WrappedWithConservativeGCInCtor = memory as *mut WrappedWithConservativeGCInCtor;
        WrappedWithConservativeGCInCtor::ctor_Lambda(object, *args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase_WrappedWithConservativeGCInCtor::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_CompactableGCed_65e36 {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed {
        let memory = cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_0b3f0::Allocate(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>(),
        );
        let object: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed =
            rt::new_at(
                memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
                crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed::new(),
            );
        cppgc_MakeGarbageCollectedTraitBase_CompactableGCed_0b3f0::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_CompactableHolder {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut CompactableHolder {
        let memory = MakeGarbageCollectedTraitBase_CompactableHolder::Allocate(handle, size_of::<CompactableHolder>());
        let object: *mut CompactableHolder = memory as *mut CompactableHolder;
        CompactableHolder::ctor(object, args);
        MakeGarbageCollectedTraitBase_CompactableHolder::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CppGCManagedWrapper {
    #[inline]
    pub unsafe fn Call_9695(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_DeleteNative,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_5ff9(
        handle: *mut AllocationHandle,
        args: *const ManagedTypeId,
        args_3: *mut usize,
        args_4: *mut *mut shared_ptr_DeleteCounter,
        args_5: Option<unsafe fn(*mut rt::c_void)>,
        args_6: *mut *mut Isolate,
        args_7: *mut shared_ptr_bool,
    ) -> *mut CppGCManagedWrapper {
        let memory =
            MakeGarbageCollectedTraitBase_CppGCManagedWrapper::Allocate(handle, size_of::<CppGCManagedWrapper>());
        let object: *mut CppGCManagedWrapper = memory as *mut CppGCManagedWrapper;
        CppGCManagedWrapper::ctor(
            object,
            *args,
            *args_3,
            *args_4 as *mut rt::c_void,
            args_5,
            *args_6,
            shared_ptr_bool::__Cr_new_shared_ptr_bool_ref_adaab(args_7),
        );
        MakeGarbageCollectedTraitBase_CppGCManagedWrapper::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_EphemeronContainer {
    #[inline]
    pub unsafe fn Call_04c4(
        handle: *mut AllocationHandle,
        args: *mut *mut EphemeronContainerBacking,
    ) -> *mut EphemeronContainer {
        let memory =
            MakeGarbageCollectedTraitBase_EphemeronContainer::Allocate(handle, size_of::<EphemeronContainer>());
        let object: *mut EphemeronContainer = memory as *mut EphemeronContainer;
        EphemeronContainer::ctor(object, *args);
        MakeGarbageCollectedTraitBase_EphemeronContainer::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_EphemeronContainerBacking {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut EphemeronContainerBacking {
        let memory = MakeGarbageCollectedTraitBase_EphemeronContainerBacking::Allocate(
            handle,
            size_of::<EphemeronContainerBacking>(),
        );
        let object: *mut EphemeronContainerBacking = memory as *mut EphemeronContainerBacking;
        EphemeronContainerBacking::ctor(object);
        MakeGarbageCollectedTraitBase_EphemeronContainerBacking::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_EphemeronKey {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut EphemeronKey {
        let memory = MakeGarbageCollectedTraitBase_EphemeronKey::Allocate(handle, size_of::<EphemeronKey>());
        let object = memory as *mut EphemeronKey;
        MakeGarbageCollectedTraitBase_EphemeronKey::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_EphemeronValue {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut EphemeronValue {
        let memory = MakeGarbageCollectedTraitBase_EphemeronValue::Allocate(handle, size_of::<EphemeronValue>());
        let object = memory as *mut EphemeronValue;
        MakeGarbageCollectedTraitBase_EphemeronValue::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithWeakMember {
    #[inline]
    pub unsafe fn Call_AllocationHandle_ref(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut GCedWithWeakMember {
        let memory =
            MakeGarbageCollectedTraitBase_GCedWithWeakMember::Allocate(handle, size_of::<GCedWithWeakMember>());
        let object: *mut GCedWithWeakMember =
            rt::new_at(memory as *mut GCedWithWeakMember, GCedWithWeakMember::new(*args));
        MakeGarbageCollectedTraitBase_GCedWithWeakMember::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_DummyWrappable {
    #[inline]
    pub unsafe fn Call(handle: *mut AllocationHandle) -> *mut DummyWrappable {
        let memory = MakeGarbageCollectedTraitBase_DummyWrappable::Allocate(handle, size_of::<DummyWrappable>());
        let object: *mut DummyWrappable = rt::new_at(memory as *mut DummyWrappable, DummyWrappable::new());
        MakeGarbageCollectedTraitBase_DummyWrappable::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_DynamicallySized {
    #[inline]
    pub unsafe fn Call_AdditionalBytes(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut DynamicallySized {
        let size_to_allocate: usize = size_of::<DynamicallySized>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase_DynamicallySized::Allocate(handle, size_to_allocate);
        let object = memory as *mut DynamicallySized;
        MakeGarbageCollectedTraitBase_DynamicallySized::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_DynamicallySizedObject {
    #[inline]
    pub unsafe fn Call(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut DynamicallySizedObject {
        let size_to_allocate: usize = size_of::<DynamicallySizedObject>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase_DynamicallySizedObject::Allocate(handle, size_to_allocate);
        let object = memory as *mut DynamicallySizedObject;
        MakeGarbageCollectedTraitBase_DynamicallySizedObject::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Foo {
    #[inline]
    pub unsafe fn Call_AdditionalBytes(handle: *mut AllocationHandle, additional_bytes: AdditionalBytes) -> *mut Foo {
        let size_to_allocate: usize = size_of::<Foo>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase_Foo::Allocate(handle, size_to_allocate);
        let object: *mut Foo = memory as *mut Foo;
        _ = Foo::new();
        MakeGarbageCollectedTraitBase_Foo::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_Small {
    #[inline]
    pub unsafe fn Call_AdditionalBytes(handle: *mut AllocationHandle, additional_bytes: AdditionalBytes) -> *mut Small {
        let size_to_allocate: usize = size_of::<Small>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase_Small::Allocate(handle, size_to_allocate);
        let object: *mut Small = rt::new_at(memory as *mut Small, Small::new());
        MakeGarbageCollectedTraitBase_Small::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl cppgc_MakeGarbageCollectedTrait_Wrappable_0f7b8 {
    #[inline]
    pub unsafe fn Call_AdditionalBytes(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut Wrappable {
        let size_to_allocate: usize = size_of::<Wrappable>().wrapping_add(additional_bytes.value as usize);
        let memory = cppgc_MakeGarbageCollectedTraitBase_Wrappable_a1d09::Allocate(handle, size_to_allocate);
        let object: *mut Wrappable = rt::new_at(memory as *mut Wrappable, Wrappable::new());
        cppgc_MakeGarbageCollectedTraitBase_Wrappable_a1d09::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

// *
// Constructs a managed object of type T where T transitively inherits from
// GarbageCollected.
//
// \param args List of arguments with which an instance of T will be
//  constructed.
// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeNormalObject(
    handle: *mut AllocationHandle,
) -> *mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject {
    let object = MakeGarbageCollectedTrait_LargeNormalObject::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_MovableSampledGCed(handle: *mut AllocationHandle) -> *mut MovableSampledGCed {
    let object = MakeGarbageCollectedTrait_MovableSampledGCed::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_8ff2(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut MovableSampledHolder {
    let object = MakeGarbageCollectedTrait_MovableSampledHolder::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_AlignedCustomPadding_16(
    handle: *mut AllocationHandle,
) -> *mut AlignedCustomPadding_16 {
    let object = MakeGarbageCollectedTrait_AlignedCustomPadding_16::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ce3b(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut AllocatingFinalizer {
    let object = MakeGarbageCollectedTrait_AllocatingFinalizer::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CallbackInCtor_Lambda(
    handle: *mut AllocationHandle,
    args: *mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda,
) -> *mut CallbackInCtor {
    let object = MakeGarbageCollectedTrait_CallbackInCtor::Call_Lambda(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_283c(
    handle: *mut AllocationHandle,
) -> *mut CheckGCedWithMixinInConstructionBeforeInitializerList {
    let object = MakeGarbageCollectedTrait_1c88::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9cc4(
    handle: *mut AllocationHandle,
) -> *mut CheckObjectInConstructionBeforeInitializerList {
    let object = MakeGarbageCollectedTrait_588d::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Child_AllocationHandle_ref_336_9373b(
    handle: *mut AllocationHandle,
) -> *mut Child {
    let object = cppgc_MakeGarbageCollectedTrait_Child_0a9e6::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Child_AllocationHandle_ref_336_0058c(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child {
    let object = cppgc_MakeGarbageCollectedTrait_Child_b55cb::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ClassWithName_i8_array_ref(
    handle: *mut AllocationHandle,
    args: *const [i8; 11],
) -> *mut ClassWithName {
    let object = MakeGarbageCollectedTrait_ClassWithName::Call_i8_array_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_7c8e(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner_Persistent {
    let object = MakeGarbageCollectedTrait_Cloner_Persistent::Call_AllocationHandle_ref_i32(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_5c94(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner_Persistent {
    let object = MakeGarbageCollectedTrait_Cloner_Persistent::Call_AllocationHandle_ref_usize(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9816(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner_WeakPersistent {
    let object = MakeGarbageCollectedTrait_Cloner_WeakPersistent::Call_AllocationHandle_ref_i32(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_6a15(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner_WeakPersistent {
    let object = MakeGarbageCollectedTrait_Cloner_WeakPersistent::Call_AllocationHandle_ref_usize(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ad80(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner_CrossThreadPersistent {
    let object =
        MakeGarbageCollectedTrait_Cloner_CrossThreadPersistent::Call_AllocationHandle_ref_i32(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_4399(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner_CrossThreadPersistent {
    let object =
        MakeGarbageCollectedTrait_Cloner_CrossThreadPersistent::Call_AllocationHandle_ref_usize(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_974b(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner_WeakCrossThreadPersistent {
    let object =
        MakeGarbageCollectedTrait_Cloner_WeakCrossThreadPersistent::Call_AllocationHandle_ref_i32(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_2ca3(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner_WeakCrossThreadPersistent {
    let object = MakeGarbageCollectedTrait_Cloner_WeakCrossThreadPersistent::Call_AllocationHandle_ref_usize(
        handle, args, args_3,
    );
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_9da65(
    handle: *mut AllocationHandle,
) -> *mut CompactableGCed {
    let object = cppgc_MakeGarbageCollectedTrait_CompactableGCed_2a4af::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_cb183(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed {
    let object = cppgc_MakeGarbageCollectedTrait_CompactableGCed_69bb5::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_656d(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut CompactableHolder_10 {
    let object = MakeGarbageCollectedTrait_CompactableHolder_10::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_cd5d(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut CompactableHolder_1 {
    let object = MakeGarbageCollectedTrait_CompactableHolder_1::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_76fe(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut CompactableHolder_3 {
    let object = MakeGarbageCollectedTrait_CompactableHolder_3::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ConcurrentlyTraceable(handle: *mut AllocationHandle) -> *mut ConcurrentlyTraceable {
    let object = MakeGarbageCollectedTrait_ConcurrentlyTraceable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomGCed1(handle: *mut AllocationHandle) -> *mut CustomGCed1 {
    let object = MakeGarbageCollectedTrait_CustomGCed1::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomGCed2(handle: *mut AllocationHandle) -> *mut CustomGCed2 {
    let object = MakeGarbageCollectedTrait_CustomGCed2::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomGCedFinal1(handle: *mut AllocationHandle) -> *mut CustomGCedFinal1 {
    let object = MakeGarbageCollectedTrait_CustomGCedFinal1::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomGCedFinal2(handle: *mut AllocationHandle) -> *mut CustomGCedFinal2 {
    let object = MakeGarbageCollectedTrait_CustomGCedFinal2::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_5208(handle: *mut AllocationHandle) -> *mut CustomGCedWithDoubleWordAlignment {
    let object = MakeGarbageCollectedTrait_d804::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomPadding_16(handle: *mut AllocationHandle) -> *mut CustomPadding_16 {
    let object = MakeGarbageCollectedTrait_CustomPadding_16::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DefaultCompactableGCed(
    handle: *mut AllocationHandle,
) -> *mut DefaultCompactableGCed {
    let object = MakeGarbageCollectedTrait_DefaultCompactableGCed::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(
    handle: *mut AllocationHandle,
) -> *mut DerivedGCed {
    let object = cppgc_MakeGarbageCollectedTrait_DerivedGCed_55d9c::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_125e7(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed {
    let object = cppgc_MakeGarbageCollectedTrait_DerivedGCed_d1e57::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DestructionCounter(handle: *mut AllocationHandle) -> *mut DestructionCounter {
    let object = MakeGarbageCollectedTrait_DestructionCounter::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DoubleWordAligned(handle: *mut AllocationHandle) -> *mut DoubleWordAligned {
    let object = MakeGarbageCollectedTrait_DoubleWordAligned::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DynamicallySized(handle: *mut AllocationHandle) -> *mut DynamicallySized {
    let object = MakeGarbageCollectedTrait_DynamicallySized::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronHolder_ebd0(
    handle: *mut AllocationHandle,
    args: *mut *mut GCed,
    args_3: *mut *mut GCed,
) -> *mut EphemeronHolder {
    let object = MakeGarbageCollectedTrait_EphemeronHolder::Call_GCed_ptr_ref_GCed_ptr_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronHolder_f744(
    handle: *mut AllocationHandle,
    args: *mut *mut GCed,
    args_3: *mut *mut rt::c_void,
) -> *mut EphemeronHolder {
    let object = MakeGarbageCollectedTrait_EphemeronHolder::Call_GCed_ptr_ref_mutrtcvoid(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronHolder_ff0d(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_3: *mut *mut GCed,
) -> *mut EphemeronHolder {
    let object = MakeGarbageCollectedTrait_EphemeronHolder::Call_mutrtcvoid_GCed_ptr_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_24cf(
    handle: *mut AllocationHandle,
    args: *mut *mut KeyWithCallback,
    args_3: *const *mut GCed,
) -> *mut EphemeronHolderForKeyWithCallback {
    let object = MakeGarbageCollectedTrait_4bd6::Call_3f14(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9c10(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMixin,
    args_3: *mut *mut GCedWithMixin,
) -> *mut EphemeronHolderWithMixins {
    let object = MakeGarbageCollectedTrait_EphemeronHolderWithMixins::Call_3f9b(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_6685(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMixin,
    args_3: *mut *mut rt::c_void,
) -> *mut EphemeronHolderWithMixins {
    let object = MakeGarbageCollectedTrait_EphemeronHolderWithMixins::Call_GCedWithMixin_ptr_ref_mutrtcvoid(
        handle, args, args_3,
    );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ExpectAtomicPause_Heap_ref(
    handle: *mut AllocationHandle,
    args: *mut Heap,
) -> *mut ExpectAtomicPause {
    let object = MakeGarbageCollectedTrait_ExpectAtomicPause::Call_Heap_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeFinalizable(handle: *mut AllocationHandle) -> *mut LargeFinalizable {
    let object = MakeGarbageCollectedTrait_LargeFinalizable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NormalFinalizable(handle: *mut AllocationHandle) -> *mut NormalFinalizable {
    let object = MakeGarbageCollectedTrait_NormalFinalizable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Foo(handle: *mut AllocationHandle) -> *mut Foo {
    let object = MakeGarbageCollectedTrait_Foo::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCInDestructor_Heap_ptr_ref(
    handle: *mut AllocationHandle,
    args: *mut *mut Heap,
) -> *mut GCInDestructor {
    let object = MakeGarbageCollectedTrait_GCInDestructor::Call_Heap_ptr_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCed_GCed_ptr_ref(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_6f4c1::Call_GCed_ptr_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_9456d(
    handle: *mut AllocationHandle,
) -> *mut GCed_128 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_128_87e2f::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_4040b(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_128_9b9c0::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_4ba50(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_128 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_128_f9aec::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_fe17d(
    handle: *mut AllocationHandle,
) -> *mut GCed_131072 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_131072_0bbce::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_131072_f5c66::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_85add(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_131072 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_131072_26360::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_84f10(
    handle: *mut AllocationHandle,
) -> *mut GCed_1 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_1_22b26::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_1c359(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed_1 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_1_78414::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_e3f6e(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_1 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_1_931ce::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_197d7(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_1 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_1_bf0f9::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCed_240(handle: *mut AllocationHandle) -> *mut GCed_240 {
    let object = MakeGarbageCollectedTrait_GCed_240::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCed_256(handle: *mut AllocationHandle) -> *mut GCed_256 {
    let object = MakeGarbageCollectedTrait_GCed_256::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab(
    handle: *mut AllocationHandle,
) -> *mut GCed_32 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_32_e8a85::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_fba05(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_32 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_32_e7aff::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_b4551(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_32 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_32_f8aa5::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_48613(
    handle: *mut AllocationHandle,
) -> *mut GCed_64 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_64_f3a9a::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_e9079(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed_64 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_64_dd3c2::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_c0da9(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_64 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_64_3b4f0::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCed_65536(handle: *mut AllocationHandle) -> *mut GCed_65536 {
    let object = MakeGarbageCollectedTrait_GCed_65536::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_0a5ee(
    handle: *mut AllocationHandle,
) -> *mut GCed_8 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_8_873d8::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_8 {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_8_c2f62::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_97f6c(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_4da08::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
    handle: *mut AllocationHandle,
) -> *mut GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_b0039::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f4093(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_59a4e::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_165ba(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_b3ed4::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d36bd(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_a6d81::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_30a96(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_a56d3::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_6f4c1::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_ace68::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_fd0bf::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_a2852(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_e48ca::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_58f2b::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_e5059(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_bf022::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_43c5a(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_88eaf::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d441b(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_99edc::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_3aef9(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::allocation_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_7f0d5::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_67c74::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_51070(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_109ad::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f602(
    handle: *mut AllocationHandle,
    args: *mut Heap,
) -> *mut GCedExpectSweepingOnOwningThread {
    let object = MakeGarbageCollectedTrait_GCedExpectSweepingOnOwningThread::Call_Heap_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedHolder_ConcurrentlyTraceable(
    handle: *mut AllocationHandle,
) -> *mut GCedHolder_ConcurrentlyTraceable {
    let object = MakeGarbageCollectedTrait_GCedHolder_ConcurrentlyTraceable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedHolder_GCed(handle: *mut AllocationHandle) -> *mut GCedHolder_GCed {
    let object = MakeGarbageCollectedTrait_GCedHolder_GCed::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedHolder_GCedWithCallback(
    handle: *mut AllocationHandle,
) -> *mut GCedHolder_GCedWithCallback {
    let object = MakeGarbageCollectedTrait_GCedHolder_GCedWithCallback::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedHolder_Mixin(handle: *mut AllocationHandle) -> *mut GCedHolder_Mixin {
    let object = MakeGarbageCollectedTrait_GCedHolder_Mixin::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_957a(handle: *mut AllocationHandle) -> *mut GCedHolder_NotConcurrentlyTraceable {
    let object = MakeGarbageCollectedTrait_591a::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedMixinApplication(handle: *mut AllocationHandle) -> *mut GCedMixinApplication {
    let object = MakeGarbageCollectedTrait_GCedMixinApplication::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_50fb2(
    handle: *mut AllocationHandle,
    args: *mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda,
) -> *mut GCedWithCallback {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithCallback_76fd0::Call_Lambda(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_db24f(
    handle: *mut AllocationHandle,
    args: *mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithCallback_59d6a::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_17058(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_cc86e(
    handle: *mut AllocationHandle,
    args: *mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithCallback_59d6a::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_a2800(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithCallback_Lambda_GCed_ptr(
    handle: *mut AllocationHandle,
    args: *mut RegisterInConstructionObject_Lambda,
    args_3: *mut *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithCallback_59d6a::Call_Lambda_GCed_ptr(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_f8b9d(
    handle: *mut AllocationHandle,
    args: *mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithCallback_59d6a::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_1c451(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_a75de(
    handle: *mut AllocationHandle,
    args: *mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda,
) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithCallback_a75b2::Call_Lambda(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_08f4(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    args_3: *mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda,
) -> *mut GCedWithCallbackAndChild {
    let object = MakeGarbageCollectedTrait_GCedWithCallbackAndChild::Call_GCed_ptr_Lambda(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithComposite(handle: *mut AllocationHandle) -> *mut GCedWithComposite {
    let object = MakeGarbageCollectedTrait_GCedWithComposite::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithCompositeWithVtable(
    handle: *mut AllocationHandle,
) -> *mut GCedWithCompositeWithVtable {
    let object = MakeGarbageCollectedTrait_GCedWithCompositeWithVtable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9ae0(
    handle: *mut AllocationHandle,
    args: *const BasicPersistent_e05b,
) -> *mut GCedWithConstWeakMember {
    let object = MakeGarbageCollectedTrait_GCedWithConstWeakMember::Call_ec4f(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_a2edc(
    handle: *mut AllocationHandle,
) -> *mut GCedWithCustomWeakCallback {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithCustomWeakCallback_164fd::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_76e1f(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithCustomWeakCallback_47f53::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithDestructor(handle: *mut AllocationHandle) -> *mut GCedWithDestructor {
    let object = MakeGarbageCollectedTrait_GCedWithDestructor::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithFinalizer(handle: *mut AllocationHandle) -> *mut GCedWithFinalizer {
    let object = MakeGarbageCollectedTrait_GCedWithFinalizer::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_d313(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait_GCedWithInConstructionCallback::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_01f13(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_4aa4(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait_GCedWithInConstructionCallback::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_e0012(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_5415(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait_GCedWithInConstructionCallback::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_18970(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_654e(
    handle: *mut AllocationHandle,
    args: *mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda,
) -> *mut GCedWithInConstructionCallbackWithMember {
    let object = MakeGarbageCollectedTrait_f192::Call_Lambda(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_7368(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
) -> *mut GCedWithInlinedArray {
    let object = MakeGarbageCollectedTrait_GCedWithInlinedArray::Call_GCed_ptr_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_2040(
    handle: *mut AllocationHandle,
    args: *mut HeapHandle,
    args_3: *mut AllocationHandle,
) -> *mut GCedWithInlinedArray_Large {
    let object = MakeGarbageCollectedTrait_GCedWithInlinedArray_Large::Call_HeapHandle_ref_7e42(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_5372(
    handle: *mut AllocationHandle,
    args: *mut HeapHandle,
    args_3: *mut AllocationHandle,
) -> *mut GCedWithInlinedArray_Small {
    let object = MakeGarbageCollectedTrait_GCedWithInlinedArray_Small::Call_HeapHandle_ref_4a41(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMembers_c3b6(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMembers,
    args_3: *mut *mut GCedWithMembers,
) -> *mut GCedWithMembers {
    let object = MakeGarbageCollectedTrait_GCedWithMembers::Call_d688(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMembers_129e(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_3: *mut *mut GCedWithMembers,
) -> *mut GCedWithMembers {
    let object = MakeGarbageCollectedTrait_GCedWithMembers::Call_mutrtcvoid_5494(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMembers(handle: *mut AllocationHandle) -> *mut GCedWithMembers {
    let object = MakeGarbageCollectedTrait_GCedWithMembers::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_f9891(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithMixin_f9a63::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_d23d8(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithMixin_4de6d::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_c7498(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithMixin_6d014::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_6e35a(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithMixin_8eff6::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_fedf9(
    handle: *mut AllocationHandle,
) -> *mut GCedWithMixin {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithMixin_855b9::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_1323f(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin {
    let object = cppgc_MakeGarbageCollectedTrait_GCedWithMixin_33cbd::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f1c1(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithMixinWithInConstructionCallback {
    let object =
        MakeGarbageCollectedTrait_7941::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_bc2b5(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9c63(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithMixinWithInConstructionCallback {
    let object =
        MakeGarbageCollectedTrait_7941::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_6852f(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_90a8(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithMixinWithInConstructionCallback {
    let object =
        MakeGarbageCollectedTrait_7941::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_dc893(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_c71b(
    handle: *mut AllocationHandle,
) -> *mut GCedWithMixinWithPostConstructionCallback {
    let object = MakeGarbageCollectedTrait_5e1d::Call(handle);
    PostConstructionCallbackTrait_4514::Call(object);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMixins(handle: *mut AllocationHandle) -> *mut GCedWithMixins {
    let object = MakeGarbageCollectedTrait_GCedWithMixins::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMultipleComposite(
    handle: *mut AllocationHandle,
) -> *mut GCedWithMultipleComposite {
    let object = MakeGarbageCollectedTrait_GCedWithMultipleComposite::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_8dcf(
    handle: *mut AllocationHandle,
    args: *mut usize,
) -> *mut GCedWithMultipleCompositeUninitializedVtable {
    let object = MakeGarbageCollectedTrait_f3b1::Call_usize(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_a270(
    handle: *mut AllocationHandle,
) -> *mut GCedWithMultipleMember_Member_GCedWithComposite {
    let object = MakeGarbageCollectedTrait_e13d::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ab30(handle: *mut AllocationHandle) -> *mut GCedWithMultipleMember_d124 {
    let object = MakeGarbageCollectedTrait_f66e::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithPostConstructionCallback(
    handle: *mut AllocationHandle,
) -> *mut GCedWithPostConstructionCallback {
    let object = MakeGarbageCollectedTrait_GCedWithPostConstructionCallback::Call(handle);
    PostConstructionCallbackTrait_GCedWithPostConstructionCallback::Call(object);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_HeapAllocatedArray(handle: *mut AllocationHandle) -> *mut HeapAllocatedArray {
    let object = MakeGarbageCollectedTrait_HeapAllocatedArray::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Holder_GCedWithCallbackAndChild(
    handle: *mut AllocationHandle,
) -> *mut Holder_GCedWithCallbackAndChild {
    let object = MakeGarbageCollectedTrait_Holder_GCedWithCallbackAndChild::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_cb21a(
    handle: *mut AllocationHandle,
) -> *mut Holder {
    let object = cppgc_MakeGarbageCollectedTrait_Holder_9e8d8::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_ff47f(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder {
    let object = cppgc_MakeGarbageCollectedTrait_Holder_f923a::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_aebf(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithStack_Test,
) -> *mut InConstructionWithYoungRef_1 {
    let object = MakeGarbageCollectedTrait_InConstructionWithYoungRef_1::Call_0d3d(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_4f4f(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest_RevisitInConstructionObjectsMajorMinorWithoutStack_Test,
) -> *mut InConstructionWithYoungRef_1 {
    let object = MakeGarbageCollectedTrait_InConstructionWithYoungRef_1::Call_e31e(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_784b(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest_PreviousInConstructionObjectsAreDroppedAfterFullGC_Test,
) -> *mut InConstructionWithYoungRef_0 {
    let object = MakeGarbageCollectedTrait_InConstructionWithYoungRef_0::Call_8623(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_38d8(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithStack_Test,
) -> *mut InConstructionWithYoungRef_0 {
    let object = MakeGarbageCollectedTrait_InConstructionWithYoungRef_0::Call_1849(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_71fd(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest_RevisitInConstructionObjectsMinorMinorWithoutStack_Test,
) -> *mut InConstructionWithYoungRef_0 {
    let object = MakeGarbageCollectedTrait_InConstructionWithYoungRef_0::Call_da43(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_KeyWithCallback_Lambda(
    handle: *mut AllocationHandle,
    args: *mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda,
) -> *mut KeyWithCallback {
    let object = MakeGarbageCollectedTrait_KeyWithCallback::Call_Lambda(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeDoubleWordAligned(
    handle: *mut AllocationHandle,
) -> *mut LargeDoubleWordAligned {
    let object = MakeGarbageCollectedTrait_LargeDoubleWordAligned::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_1c54(handle: *mut AllocationHandle) -> *mut LargeObjectCheckingPayloadForZeroMemory {
    let object = MakeGarbageCollectedTrait_368c::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeObjectGCDuringCtor_Heap_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::include::cppgc::heap::Heap,
) -> *mut LargeObjectGCDuringCtor {
    let object = MakeGarbageCollectedTrait_LargeObjectGCDuringCtor::Call_Heap_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeSampledObject(handle: *mut AllocationHandle) -> *mut LargeSampledObject {
    let object = MakeGarbageCollectedTrait_LargeSampledObject::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LinkedNode_LinkedNode_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut LinkedNode,
) -> *mut LinkedNode {
    let object = MakeGarbageCollectedTrait_LinkedNode::Call_LinkedNode_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LinkedNode_mutrtcvoid(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
) -> *mut LinkedNode {
    let object = MakeGarbageCollectedTrait_LinkedNode::Call_mutrtcvoid(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_MixinInstanceWithoutTrace(
    handle: *mut AllocationHandle,
) -> *mut MixinInstanceWithoutTrace {
    let object = MakeGarbageCollectedTrait_MixinInstanceWithoutTrace::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f1a5(
    handle: *mut AllocationHandle,
    args: *mut *mut LinkedNode,
) -> *mut MutatingPrefinalizer {
    let object = MakeGarbageCollectedTrait_MutatingPrefinalizer::Call_LinkedNode_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_545e(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest,
    args_3: *mut usize,
    args_4: *mut usize,
) -> *mut NestedInConstructionWithYoungRef_0 {
    let object = MakeGarbageCollectedTrait_df77::Call_MinorGCTest_ref_usize_usize_ref(handle, args, args_3, args_4);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_8ca9(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest_RevisitNestedInConstructionObjects_Test,
    args_3: *mut i32,
) -> *mut NestedInConstructionWithYoungRef_0 {
    let object = MakeGarbageCollectedTrait_df77::Call_0232(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NoName(handle: *mut AllocationHandle) -> *mut NoName {
    let object = MakeGarbageCollectedTrait_NoName::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeNonFinalizable(handle: *mut AllocationHandle) -> *mut LargeNonFinalizable {
    let object = MakeGarbageCollectedTrait_LargeNonFinalizable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NormalNonFinalizable(handle: *mut AllocationHandle) -> *mut NormalNonFinalizable {
    let object = MakeGarbageCollectedTrait_NormalNonFinalizable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NonTraceableGCed(handle: *mut AllocationHandle) -> *mut NonTraceableGCed {
    let object = MakeGarbageCollectedTrait_NonTraceableGCed::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NotCompactableGCed(handle: *mut AllocationHandle) -> *mut NotCompactableGCed {
    let object = MakeGarbageCollectedTrait_NotCompactableGCed::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NotConcurrentlyTraceable(
    handle: *mut AllocationHandle,
) -> *mut NotConcurrentlyTraceable {
    let object = MakeGarbageCollectedTrait_NotConcurrentlyTraceable::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_d757(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut ObjectWithEphemeronPair {
    let object = MakeGarbageCollectedTrait_ObjectWithEphemeronPair::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_OtherNoName(handle: *mut AllocationHandle) -> *mut OtherNoName {
    let object = MakeGarbageCollectedTrait_OtherNoName::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ParentWithMixinPointer(
    handle: *mut AllocationHandle,
) -> *mut ParentWithMixinPointer {
    let object = MakeGarbageCollectedTrait_ParentWithMixinPointer::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_PointsBack(handle: *mut AllocationHandle) -> *mut PointsBack {
    let object = MakeGarbageCollectedTrait_PointsBack::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_RegularGCed(handle: *mut AllocationHandle) -> *mut RegularGCed {
    let object = MakeGarbageCollectedTrait_RegularGCed::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SampledObject(handle: *mut AllocationHandle) -> *mut SampledObject {
    let object = MakeGarbageCollectedTrait_SampledObject::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Large(handle: *mut AllocationHandle) -> *mut Large {
    let object = MakeGarbageCollectedTrait_Large::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SimpleGCed_16(handle: *mut AllocationHandle) -> *mut SimpleGCed_16 {
    let object = MakeGarbageCollectedTrait_SimpleGCed_16::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Small(handle: *mut AllocationHandle) -> *mut Small {
    let object = MakeGarbageCollectedTrait_Small::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SimpleObject(handle: *mut AllocationHandle) -> *mut SimpleObject {
    let object = MakeGarbageCollectedTrait_SimpleObject::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SubClass_7990(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut BasicPersistent_PointsBack_6ce3,
) -> *mut SubClass {
    let object = MakeGarbageCollectedTrait_SubClass::Call_0048(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SubData(handle: *mut AllocationHandle) -> *mut SubData {
    let object = MakeGarbageCollectedTrait_SubData::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SuperClass_50b5(
    handle: *mut AllocationHandle,
    args: *mut BasicPersistent_PointsBack_6ce3,
) -> *mut SuperClass {
    let object = MakeGarbageCollectedTrait_SuperClass::Call_32dd(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TraceCounter(handle: *mut AllocationHandle) -> *mut TraceCounter {
    let object = MakeGarbageCollectedTrait_TraceCounter::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TraceableGCed(handle: *mut AllocationHandle) -> *mut TraceableGCed {
    let object = MakeGarbageCollectedTrait_TraceableGCed::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_WeakTableBacking_GCed_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
) -> *mut WeakTableBacking {
    let object = MakeGarbageCollectedTrait_WeakTableBacking::Call_GCed_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_WeakTableHolder_8ce2(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut WeakTableHolder {
    let object = MakeGarbageCollectedTrait_WeakTableHolder::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedInherited(handle: *mut AllocationHandle) -> *mut GCedInherited {
    let object = MakeGarbageCollectedTrait_GCedInherited::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ConsoleImpl(handle: *mut AllocationHandle) -> *mut ConsoleImpl {
    let object = MakeGarbageCollectedTrait_ConsoleImpl::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_BaseWithoutName(handle: *mut AllocationHandle) -> *mut BaseWithoutName {
    let object = MakeGarbageCollectedTrait_BaseWithoutName::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ExternalData(handle: *mut AllocationHandle) -> *mut ExternalData {
    let object = MakeGarbageCollectedTrait_ExternalData::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ExternalDataWithJSRef(handle: *mut AllocationHandle) -> *mut ExternalDataWithJSRef {
    let object = MakeGarbageCollectedTrait_ExternalDataWithJSRef::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_eef50(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_5f36d::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
    let object = cppgc_MakeGarbageCollectedTrait_GCed_1da73::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithCppHeapExternalJSRef(
    handle: *mut AllocationHandle,
) -> *mut GCedWithCppHeapExternalJSRef {
    let object = MakeGarbageCollectedTrait_GCedWithCppHeapExternalJSRef::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithDynamicName(handle: *mut AllocationHandle) -> *mut GCedWithDynamicName {
    let object = MakeGarbageCollectedTrait_GCedWithDynamicName::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithHeapRef(handle: *mut AllocationHandle) -> *mut GCedWithHeapRef {
    let object = MakeGarbageCollectedTrait_GCedWithHeapRef::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithJSRef(handle: *mut AllocationHandle) -> *mut GCedWithJSRef {
    let object = MakeGarbageCollectedTrait_GCedWithJSRef::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithTracedReference(
    handle: *mut AllocationHandle,
) -> *mut GCedWithTracedReference {
    let object = MakeGarbageCollectedTrait_GCedWithTracedReference::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_c19f(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::src::heap::heap::Heap,
    args_3: *mut Local_Object,
) -> *mut InConstructionObjectReferringToGlobalHandle {
    let object = MakeGarbageCollectedTrait_637c::Call_Heap_ptr_Local_Object_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f146(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::src::heap::heap::Heap,
    args_3: *mut Local_Object,
) -> *mut ResetReferenceInDestructorObject {
    let object = MakeGarbageCollectedTrait_ResetReferenceInDestructorObject::Call_Heap_ptr_Local_Object_ref(
        handle, args, args_3,
    );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_c17e(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local_Object,
) -> *mut ResettingPreFinalizer {
    let object = MakeGarbageCollectedTrait_ResettingPreFinalizer::Call_Isolate_ptr_Local_Object(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrappable_c235(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local_Object,
) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
    let object =
        cppgc_MakeGarbageCollectedTrait_Wrappable_e51b1::Call_Isolate_ptr_Local_Object_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrappable_Wrappable_ref(
    handle: *mut AllocationHandle,
    args: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
    let object = cppgc_MakeGarbageCollectedTrait_Wrappable_e51b1::Call_Wrappable_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrappable_Wrappable(
    handle: *mut AllocationHandle,
    args: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
    let object = cppgc_MakeGarbageCollectedTrait_Wrappable_e51b1::Call_Wrappable(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(
    handle: *mut AllocationHandle,
) -> *mut Wrappable {
    let object = cppgc_MakeGarbageCollectedTrait_Wrappable_0f7b8::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
    let object = cppgc_MakeGarbageCollectedTrait_Wrappable_e51b1::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_WrappedContext_6b32(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local_Object,
    args_4: *mut Local_Context,
) -> *mut WrappedContext {
    let object = MakeGarbageCollectedTrait_WrappedContext::Call_Isolate_ptr_ref_e0d4(handle, args, args_3, args_4);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_WrappedData_7edf(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local_Private,
) -> *mut WrappedData {
    let object = MakeGarbageCollectedTrait_WrappedData::Call_Isolate_ptr_ref_Local_Private(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_39a8(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local_Private,
    args_4: *mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda,
) -> *mut WrappedWithConservativeGCInCtor {
    let object = MakeGarbageCollectedTrait_WrappedWithConservativeGCInCtor::Call_Isolate_ptr_ref_84fb(
        handle, args, args_3, args_4,
    );
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_bd0ca(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed {
    let object = cppgc_MakeGarbageCollectedTrait_CompactableGCed_65e36::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_edf4(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut CompactableHolder {
    let object = MakeGarbageCollectedTrait_CompactableHolder::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_eaa7(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_DeleteNative,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_9695(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_8386(
    handle: *mut AllocationHandle,
    args: *const ManagedTypeId,
    args_3: *mut usize,
    args_4: *mut *mut shared_ptr_DeleteCounter,
    args_5: Option<unsafe fn(*mut rt::c_void)>,
    args_6: *mut *mut Isolate,
    args_7: *mut shared_ptr_bool,
) -> *mut CppGCManagedWrapper {
    let object =
        MakeGarbageCollectedTrait_CppGCManagedWrapper::Call_5ff9(handle, args, args_3, args_4, args_5, args_6, args_7);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_963d(
    handle: *mut AllocationHandle,
    args: *mut *mut EphemeronContainerBacking,
) -> *mut EphemeronContainer {
    let object = MakeGarbageCollectedTrait_EphemeronContainer::Call_04c4(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronContainerBacking(
    handle: *mut AllocationHandle,
) -> *mut EphemeronContainerBacking {
    let object = MakeGarbageCollectedTrait_EphemeronContainerBacking::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronKey(handle: *mut AllocationHandle) -> *mut EphemeronKey {
    let object = MakeGarbageCollectedTrait_EphemeronKey::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronValue(handle: *mut AllocationHandle) -> *mut EphemeronValue {
    let object = MakeGarbageCollectedTrait_EphemeronValue::Call(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_46b8(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut GCedWithWeakMember {
    let object = MakeGarbageCollectedTrait_GCedWithWeakMember::Call_AllocationHandle_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DummyWrappable(handle: *mut AllocationHandle) -> *mut DummyWrappable {
    let object = MakeGarbageCollectedTrait_DummyWrappable::Call(handle);
    object
}

// *
// Constructs a managed object of type T where T transitively inherits from
// GarbageCollected. Created objects will have additional bytes appended to
// it. Allocated memory would suffice for `sizeof(T) + additional_bytes`.
//
// \param additional_bytes Denotes how many bytes to append to T.
// \param args List of arguments with which an instance of T will be
//  constructed.
// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_DynamicallySized_AdditionalBytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut DynamicallySized {
    let object = MakeGarbageCollectedTrait_DynamicallySized::Call_AdditionalBytes(handle, additional_bytes);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DynamicallySizedObject(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut DynamicallySizedObject {
    let object = MakeGarbageCollectedTrait_DynamicallySizedObject::Call(handle, additional_bytes);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Foo_AdditionalBytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut Foo {
    let object = MakeGarbageCollectedTrait_Foo::Call_AdditionalBytes(handle, additional_bytes);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Small_AdditionalBytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut Small {
    let object = MakeGarbageCollectedTrait_Small::Call_AdditionalBytes(handle, additional_bytes);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrappable_AdditionalBytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut Wrappable {
    let object = cppgc_MakeGarbageCollectedTrait_Wrappable_0f7b8::Call_AdditionalBytes(handle, additional_bytes);
    object
}
