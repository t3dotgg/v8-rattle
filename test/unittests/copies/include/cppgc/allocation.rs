// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/allocation.h

use crate::include::cppgc::allocation::{
    AdditionalBytes, MakeGarbageCollectedTrait, MakeGarbageCollectedTraitBase,
    MakeGarbageCollectedTraitBase_CompactableHolder_10, MakeGarbageCollectedTraitBase_CompactableHolder_3,
    MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large, MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small,
    MakeGarbageCollectedTraitInternal, MakeGarbageCollectedTraitInternal_AllocationDispatcher_1048,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_17f4,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_3569,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_700e,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_94ec,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_10_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_1_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_3_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_GCed_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_Mixin_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_240_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_256_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_65536_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeFinalizable_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNonFinalizable_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_Large_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalFinalizable_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalNonFinalizable_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleGCed_16_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_Small_void_8_0,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_b1bf,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_c457,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_dc57,
    MakeGarbageCollectedTraitInternal_AllocationDispatcher_ee0e, MakeGarbageCollectedTrait_CompactableHolder_10,
    MakeGarbageCollectedTrait_CompactableHolder_3, MakeGarbageCollectedTrait_GCedWithInlinedArray_Large,
    MakeGarbageCollectedTrait_GCedWithInlinedArray_Small,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_9c1a5,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_a32c7,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_ad779,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_00a11,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_24d6b,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_54abe,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_4058c,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_9ed36,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_b1621,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_c3f2b,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_02b6d,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_1d47d,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_c8948,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_2aaa4,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_c0e2a,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_cc14b,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_3c6f9,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_44342,
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_d6d29,
};
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::gc_info::{
    GCInfoTrait, GCInfoTrait_CompactableHolder_10, GCInfoTrait_CompactableHolder_3,
    GCInfoTrait_GCedWithInlinedArray_Large, GCInfoTrait_GCedWithInlinedArray_Small,
};
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::{Object, Private};
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding_16, CallbackInCtor, CompactableCustomSpaceForSampler,
    CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
    CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda, CustomPadding_16,
    DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned, LargeObjectCheckingPayloadForZeroMemory,
    LargeSampledObject, MovableSampledGCed, MovableSampledHolder, SampledObject,
};
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda, ConcurrentlyTraceable, GCedHolder,
    GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTableBacking, WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, NonFinalizable};
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CompactableCustomSpace, CompactableGCed, CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2,
    CustomGCedWithDoubleWordAlignment, CustomSpace1, CustomSpace2, DefaultCompactableCustomSpace,
    DefaultCompactableGCed, NotCompactableCustomSpace, NotCompactableGCed, RegularGCed,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins,
    EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda, GCedWithMixin, KeyWithCallback,
};
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
    GCedWithMixinWithPostConstructionCallback, GCedWithPostConstructionCallback, PostConstructionCallbackTrait_4514,
    PostConstructionCallbackTrait_GCedWithPostConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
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
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    InConstructionWithYoungRef, MinorGCTest, MinorGCTest_RevisitNestedInConstructionObjects_Test,
    NestedInConstructionWithYoungRef_0, SimpleGCed,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithCustomWeakCallback,
    GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember,
    MixinInstanceWithoutTrace,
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
    CustomSpaceForTest, GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject,
    UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda, WrappedData, WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

/// Dispatch based on compile-time information.
///
/// Default implementation is for a custom space with >`kDefaultAlignment` byte
/// alignment.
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
            GCInfoTrait::<CustomGCedWithDoubleWordAlignment>::internal_Index_9f7e1(),
            CustomSpaceIndex::new(CustomSpace1::kSpaceIndex),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_b422b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<
                CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
            >::internal_Index_0e5f7(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<MovableSampledHolder, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_87b56(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<MovableSampledHolder>::internal_Index_d7182(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<AllocatingFinalizer, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_16bee(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<AllocatingFinalizer>::internal_Index_c280d(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<CallbackInCtor, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_6e40b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<CallbackInCtor>::internal_Index_114bf())
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        CheckGCedWithMixinInConstructionBeforeInitializerList,
        1,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_92dbc(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<CheckGCedWithMixinInConstructionBeforeInitializerList>::internal_Index_14bd3(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        CheckObjectInConstructionBeforeInitializerList,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_fd531(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<CheckObjectInConstructionBeforeInitializerList>::internal_Index_3d424(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Child, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_bbe0a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Child>::internal_Index_195eb())
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child,
        1,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_06caa(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child>::internal_Index_6b7ec(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ClassWithName, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_8ec11(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<ClassWithName>::internal_Index_410ec())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Cloner, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_e83f7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Cloner>::internal_Index_8fd30())
    }

    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_80f93(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Cloner>::internal_Index_73eb6())
    }

    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7f575(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Cloner>::internal_Index_db644())
    }

    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c47b7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Cloner>::internal_Index_33f25())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_10_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_539a3(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait_CompactableHolder_10::internal_Index_10228(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_1_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_97d69(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<CompactableHolder<1>>::internal_Index_8dfdd(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_3_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_49376(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait_CompactableHolder_3::internal_Index_11c1c(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ConcurrentlyTraceable, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f47a0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ConcurrentlyTraceable>::internal_Index_8dea2(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<CustomPadding_16, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_47fdb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<CustomPadding_16>::internal_Index_a49cc(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<DerivedGCed, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_924c9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<DerivedGCed>::internal_Index_85705())
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed,
        1,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_2cacb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>::internal_Index_c3677(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<DestructionCounter, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_88435(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<DestructionCounter>::internal_Index_82fb9(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<DynamicallySized, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a1e99(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<DynamicallySized>::internal_Index_a7502(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<DynamicallySizedObject, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_10791(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<DynamicallySizedObject>::internal_Index_1cb12(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<EphemeronHolder, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c8bd8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<EphemeronHolder>::internal_Index_f906b(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<EphemeronHolderForKeyWithCallback, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_16667(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<EphemeronHolderForKeyWithCallback>::internal_Index_34363(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<EphemeronHolderWithMixins, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_6773b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<EphemeronHolderWithMixins>::internal_Index_6cc8b(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ExpectAtomicPause, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_1893b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ExpectAtomicPause>::internal_Index_f1862(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeFinalizable_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_512ff(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<Finalizable<131072>>::internal_Index_e0635(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalFinalizable_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f3a7b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<Finalizable<32>>::internal_Index_78aa8(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Foo, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_e3423(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Foo>::internal_Index_261b5())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCInDestructor, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_3ee47(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<GCInDestructor>::internal_Index_169fc())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCed, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c4c26(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<GCed>::internal_Index_4aac4())
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::allocation_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_42b27(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed>::internal_Index_dfa89(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_03e07(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_Index_5c2bb(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f425b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::internal_Index_b743e(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_1ed36(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_Index_e057c(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::member_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c72e4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::internal_Index_71804(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_6c27e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::internal_Index_5914b(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_86c43(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_Index_1eb92(
            ),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_45d0b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::internal_Index_b9eff(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_4c784(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::internal_Index_1515e())
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::testing_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_e2e6b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::internal_Index_d22ae(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_ade12(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed>::internal_Index_f0f84(
            ),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_0ff6a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::internal_Index_8cf4b(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f29e8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed>::internal_Index_6a038(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_edd65(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>::internal_Index_343d0(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_177d6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_Index_9b79d(
            ),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_b6bb7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed>::internal_Index_108e0(
            ),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_ad779 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_55e4d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>>::internal_Index_5d649(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_9c1a5 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_32c49(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>::internal_Index_fa015(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_a32c7 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_0406b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>>::internal_Index_57435(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_54abe {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a8877(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>>::internal_Index_0d1f7(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_00a11 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_3515d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>>::internal_Index_7a9ed(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_24d6b {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f0b6c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>::internal_Index_14345(
            ),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_b1621 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_5fb4a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>>::internal_Index_8a03a(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_9ed36 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a105a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>>::internal_Index_b6f19())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_c3f2b {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f4859(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_Index_679c2(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_4058c {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_b2931(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>>::internal_Index_9c75a(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_240_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_33541(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::internal_Index_2dafe(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_256_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_28e57(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::internal_Index_520bf(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_1d47d {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_00403(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>>::internal_Index_1fcef(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_02b6d {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_21c93(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>>::internal_Index_05d32(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_c8948 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_25bdb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>::internal_Index_4da57(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_cc14b {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_df72e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>::internal_Index_0a7ec(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_c0e2a {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_3334b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>>::internal_Index_f982d(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_2aaa4 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f302a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>>::internal_Index_53b7c(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_65536_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7f12b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>>::internal_Index_10fbc())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_44342 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_132a6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>::internal_Index_6cb2d(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_3c6f9 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f88da(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::internal_Index_8850b(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedExpectSweepingOnOwningThread, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_af635(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedExpectSweepingOnOwningThread>::internal_Index_b3b8a(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_1048 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_4c484(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedHolder<ConcurrentlyTraceable>>::internal_Index_75ffa(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_GCed_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f8ac6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>>::internal_Index_25d33())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_17f4 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_ad310(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedHolder<GCedWithCallback>>::internal_Index_93172(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_Mixin_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_1a14e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedHolder<Mixin>>::internal_Index_9d9a7(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_b1bf {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f3528(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedHolder<NotConcurrentlyTraceable>>::internal_Index_0dff1(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedMixinApplication, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_aabe0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<GCedMixinApplication>::internal_Index_12d06(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_edad4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::internal_Index_b9b23())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithCallback, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7bc0b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithCallback>::internal_Index_dfaeb(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_fbdfb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback>::internal_Index_980c3())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithCallbackAndChild, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_67950(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithCallbackAndChild>::internal_Index_9d955(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithComposite, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7d614(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithComposite>::internal_Index_7a37e(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithCompositeWithVtable, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_68b34(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithCompositeWithVtable>::internal_Index_33235(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithConstWeakMember, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_d80ca(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithConstWeakMember>::internal_Index_949a3(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithCustomWeakCallback, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_8e87e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithCustomWeakCallback>::internal_Index_c2911(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c0179(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback>::internal_Index_3573f())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithDestructor, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_0582d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithDestructor>::internal_Index_50f0c(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithFinalizer, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f2f7e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithFinalizer>::internal_Index_57e38(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithInConstructionCallback, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_08c22(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithInConstructionCallback>::internal_Index_16f61(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithInConstructionCallbackWithMember, 0>
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a30b8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithInConstructionCallbackWithMember>::internal_Index_932ef(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithInlinedArray, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7ad48(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithInlinedArray>::internal_Index_cd6dd(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_94ec {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_6857b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait_GCedWithInlinedArray_Large::internal_Index_de880(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_700e {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_5efe0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait_GCedWithInlinedArray_Small::internal_Index_73d5e(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMembers, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_90ef6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithMembers>::internal_Index_11a3b(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMixin, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_daa3e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<GCedWithMixin>::internal_Index_c632b(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin,
        1,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_35b88(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin>::internal_Index_c2728(), MakeGarbageCollectedTraitInternal::kMixinTag)
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin,
        1,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a6952(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin>::internal_Index_9e576(), MakeGarbageCollectedTraitInternal::kMixinTag)
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin,
        1,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_67dce(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin>::internal_Index_e85ee(), MakeGarbageCollectedTraitInternal::kMixinTag)
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin,
        1,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_6528f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin>::internal_Index_c36b0(), MakeGarbageCollectedTraitInternal::kMixinTag)
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin,
        1,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_20b0f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin>::internal_Index_0902b(), MakeGarbageCollectedTraitInternal::kMixinTag)
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMixinWithInConstructionCallback, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_09c13(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<GCedWithMixinWithInConstructionCallback>::internal_Index_d2cdc(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMixinWithPostConstructionCallback, 0>
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_4660c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithMixinWithPostConstructionCallback>::internal_Index_3a951(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMixins, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_b5901(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<GCedWithMixins>::internal_Index_fa7b9(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithMultipleComposite, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_b4207(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithMultipleComposite>::internal_Index_dfc52(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        GCedWithMultipleCompositeUninitializedVtable,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_53482(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithMultipleCompositeUninitializedVtable>::internal_Index_4fe84(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_ee0e {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c5b00(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithMultipleMember<CompressedPointer>>::internal_Index_eb581(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_dc57 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_6d07b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithMultipleMember<RawPointer>>::internal_Index_424b7(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithPostConstructionCallback, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_49fd8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithPostConstructionCallback>::internal_Index_8836c(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<HeapAllocatedArray, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_0fa71(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<HeapAllocatedArray>::internal_Index_628cf(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Holder, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_37b78(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Holder>::internal_Index_1c38e())
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_b449d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>::internal_Index_418ef(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Holder_GCedWithCallbackAndChild, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_2bd9a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<Holder_GCedWithCallbackAndChild>::internal_Index_5d2e8(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_c457 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_fb8e3(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<InConstructionWithYoungRef<1>>::internal_Index_5a292(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_3569 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7cfa4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<InConstructionWithYoungRef<0>>::internal_Index_4992e(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<KeyWithCallback, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7afc5(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<KeyWithCallback>::internal_Index_00edb(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<LargeObjectCheckingPayloadForZeroMemory, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_dabb5(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<LargeObjectCheckingPayloadForZeroMemory>::internal_Index_ebf41(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<LargeObjectGCDuringCtor, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_42cec(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<LargeObjectGCDuringCtor>::internal_Index_e6463(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<LargeSampledObject, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_4eeaa(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<LargeSampledObject>::internal_Index_32ebc(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<LinkedNode, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_33cea(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<LinkedNode>::internal_Index_3e33b())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<MixinInstanceWithoutTrace, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_db905(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<MixinInstanceWithoutTrace>::internal_Index_25837(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<MutatingPrefinalizer, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_ae530(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<MutatingPrefinalizer>::internal_Index_48b6c(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<NestedInConstructionWithYoungRef_0, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_d8cbe(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<NestedInConstructionWithYoungRef_0>::internal_Index_56c9d(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<NoName, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_6d748(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<NoName>::internal_Index_4562a())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNonFinalizable_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_85bea(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<NonFinalizable<131072>>::internal_Index_23e8d(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalNonFinalizable_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_7cf49(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<NonFinalizable<32>>::internal_Index_a73e4(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<NonTraceableGCed, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_266a7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<NonTraceableGCed>::internal_Index_76696(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<NotConcurrentlyTraceable, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_ad744(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<NotConcurrentlyTraceable>::internal_Index_ac166(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ObjectWithEphemeronPair, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_de089(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ObjectWithEphemeronPair>::internal_Index_aea33(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<OtherNoName, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_db499(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<OtherNoName>::internal_Index_8dab6())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ParentWithMixinPointer, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_2b012(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ParentWithMixinPointer>::internal_Index_f21fe(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<PointsBack, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_e5cbf(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<PointsBack>::internal_Index_41e8f())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<RegularGCed, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c4b2e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<RegularGCed>::internal_Index_9442b())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<SampledObject, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_360e5(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<SampledObject>::internal_Index_fdee4())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Large_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a125e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<SimpleGCed<131072>>::internal_Index_c74ef(),
        )
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleGCed_16_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_5551f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<SimpleGCed<16>>::internal_Index_a5ac0())
    }
}

impl MakeGarbageCollectedTraitInternal_AllocationDispatcher_Small_void_8_0 {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_bc97e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<SimpleGCed<64>>::internal_Index_bf38d())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<SimpleObject, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_e5923(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<SimpleObject>::internal_Index_21d37())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<SubClass, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_10a94(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<SubClass>::internal_Index_8e224())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<SubData, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_4fe28(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<SubData>::internal_Index_ce521())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<SuperClass, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f9e57(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<SuperClass>::internal_Index_37097())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<TraceCounter, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_8c75b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<TraceCounter>::internal_Index_9bec2())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<TraceableGCed, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_9c085(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<TraceableGCed>::internal_Index_31778())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<WeakTableBacking, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_08f8c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<WeakTableBacking>::internal_Index_3f903(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<WeakTableHolder, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_e1bff(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<WeakTableHolder>::internal_Index_3dae8(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedInherited, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_d9b4e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<GCedInherited>::internal_Index_f2a25())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ConsoleImpl, 1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_d4296(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_MixinTag(
            handle,
            size,
            GCInfoTrait::<ConsoleImpl>::internal_Index_4a68e(),
            MakeGarbageCollectedTraitInternal::kMixinTag,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<BaseWithoutName, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_0e7a8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<BaseWithoutName>::internal_Index_e25da(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ExternalData, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_66531(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<ExternalData>::internal_Index_183e5())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ExternalDataWithJSRef, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_4b6de(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ExternalDataWithJSRef>::internal_Index_ac7a3(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_0c066(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_Index_3be16())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithCppHeapExternalJSRef, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_d0c44(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithCppHeapExternalJSRef>::internal_Index_4435d(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithDynamicName, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_fbc4b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithDynamicName>::internal_Index_2cc9a(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithHeapRef, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_2d1ce(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithHeapRef>::internal_Index_9d38d(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithJSRef, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_782d9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<GCedWithJSRef>::internal_Index_ed857())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithTracedReference, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_50bf9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithTracedReference>::internal_Index_d0f06(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        InConstructionObjectReferringToGlobalHandle,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_225bd(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<InConstructionObjectReferringToGlobalHandle>::internal_Index_bec3a(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ResetReferenceInDestructorObject, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_45fd8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ResetReferenceInDestructorObject>::internal_Index_e9e3d(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<ResettingPreFinalizer, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_37000(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<ResettingPreFinalizer>::internal_Index_48b16(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<Wrappable, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_59728(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<Wrappable>::internal_Index_61ad6())
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_770e4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable>::internal_Index_e1970())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<WrappedContext, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_c6468(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<WrappedContext>::internal_Index_b4512())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<WrappedData, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_d202b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<WrappedData>::internal_Index_f0da3())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<WrappedWithConservativeGCInCtor, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_e92d5(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<WrappedWithConservativeGCInCtor>::internal_Index_8b22d(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
        0,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_cd786(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder>::internal_Index_86952())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<EphemeronContainer, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_731a6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<EphemeronContainer>::internal_Index_47e12(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<EphemeronContainerBacking, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_33a72(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<EphemeronContainerBacking>::internal_Index_b3d53(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<EphemeronKey, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_9ffc7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<EphemeronKey>::internal_Index_bcc26())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<EphemeronValue, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a2b19(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<EphemeronValue>::internal_Index_5752f())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<GCedWithWeakMember, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_707b6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(
            handle,
            size,
            GCInfoTrait::<GCedWithWeakMember>::internal_Index_bb4fb(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69<DummyWrappable, 0> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_cf4aa(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate(handle, size, GCInfoTrait::<DummyWrappable>::internal_Index_dbebf())
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_d6d29<AlignedCustomPadding_16> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_5748b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_AllocationHandle_ref_usize_align_val_t_u16(
            handle,
            size,
            16,
            GCInfoTrait::<AlignedCustomPadding_16>::internal_Index_8232e(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_d6d29<DoubleWordAligned> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_67042(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_AllocationHandle_ref_usize_align_val_t_u16(
            handle,
            size,
            16,
            GCInfoTrait::<DoubleWordAligned>::internal_Index_f6b87(),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_d6d29<LargeDoubleWordAligned> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_8ead7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::Allocate_AllocationHandle_ref_usize_align_val_t_u16(
            handle,
            size,
            16,
            GCInfoTrait::<LargeDoubleWordAligned>::internal_Index_299bb(),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<
        MovableSampledGCed,
        CompactableCustomSpaceForSampler,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_a1094(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<MovableSampledGCed>::internal_Index_e1a48(),
            CompactableCustomSpaceForSampler::kSpaceIndex,
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<CompactableGCed, CompactableCustomSpace> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_f583d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<CompactableGCed>::internal_Index_63d32(),
            CustomSpaceIndex::new(CompactableCustomSpace::kSpaceIndex),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<
        crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed,
        crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableCustomSpace,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_95e45(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed>::internal_Index_8b846(), CustomSpaceIndex::new(crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableCustomSpace::kSpaceIndex))
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<CustomGCed1, CustomSpace1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_583df(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<CustomGCed1>::internal_Index_ac1b3(),
            CustomSpaceIndex::new(CustomSpace1::kSpaceIndex),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<CustomGCed2, CustomSpace2> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_07f4c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<CustomGCed2>::internal_Index_aaf96(),
            CustomSpaceIndex::new(CustomSpace2::kSpaceIndex),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<CustomGCedFinal1, CustomSpace1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_b2fad(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<CustomGCedFinal1>::internal_Index_4a92c(),
            CustomSpaceIndex::new(CustomSpace1::kSpaceIndex),
        )
    }
}

impl internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<CustomGCedFinal2, CustomSpace1> {
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_4e5fb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<CustomGCedFinal2>::internal_Index_46121(),
            CustomSpaceIndex::new(CustomSpace1::kSpaceIndex),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<
        DefaultCompactableGCed,
        DefaultCompactableCustomSpace,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_10d98(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<DefaultCompactableGCed>::internal_Index_e3db3(),
            CustomSpaceIndex::new(DefaultCompactableCustomSpace::kSpaceIndex),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<NotCompactableGCed, NotCompactableCustomSpace>
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_442a6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<NotCompactableGCed>::internal_Index_0bd20(),
            CustomSpaceIndex::new(NotCompactableCustomSpace::kSpaceIndex),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<
        crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
        CustomSpaceForTest,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_713a8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(
            handle,
            size,
            GCInfoTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::internal_Index_294a4(),
            CustomSpaceIndex::new(CustomSpaceForTest::kSpaceIndex),
        )
    }
}

impl
    internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace,
    >
{
    #[inline]
    pub unsafe fn internal_Invoke_AllocationHandle_ref_usize_ae77f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal::internal_Allocate_AllocationHandle_ref_usize_u16_CustomSpaceIndex_8fd2a(handle, size, GCInfoTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>::internal_Index_1aa98(), CustomSpaceIndex::new(crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace::kSpaceIndex))
    }
}

impl
    MakeGarbageCollectedTraitBase<
        CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
    >
{
    /// *
    /// Allocates memory for an object of type T.
    ///
    /// \param handle AllocationHandle identifying the heap to allocate the object
    ///  on.
    /// \param size The size that should be reserved for the object.
    /// \returns the memory to construct an object of type T on.
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_05829(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_b422b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<MovableSampledGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_77a01(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<
            MovableSampledGCed,
            CompactableCustomSpaceForSampler,
        >::internal_Invoke_AllocationHandle_ref_usize_a1094(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<MovableSampledHolder> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_09bc4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<MovableSampledHolder, 0>::internal_Invoke_AllocationHandle_ref_usize_87b56(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<AlignedCustomPadding_16> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_267eb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_d6d29::<AlignedCustomPadding_16>::internal_Invoke_AllocationHandle_ref_usize_5748b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<AllocatingFinalizer> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_541e2(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<AllocatingFinalizer, 0>::internal_Invoke_AllocationHandle_ref_usize_16bee(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CallbackInCtor> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_cef90(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<CallbackInCtor, 0>::internal_Invoke_AllocationHandle_ref_usize_6e40b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_08971(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            CheckGCedWithMixinInConstructionBeforeInitializerList,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_92dbc(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CheckObjectInConstructionBeforeInitializerList> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_3fed5(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            CheckObjectInConstructionBeforeInitializerList,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_fd531(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Child> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d6fa2(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Child, 0>::internal_Invoke_AllocationHandle_ref_usize_bbe0a(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_6805c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_06caa(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ClassWithName> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ac8da(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ClassWithName, 0>::internal_Invoke_AllocationHandle_ref_usize_8ec11(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Cloner> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_f6de1(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Cloner, 0>::internal_Invoke_AllocationHandle_ref_usize_e83f7(handle, size)
    }

    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ce8bb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Cloner, 0>::internal_Invoke_AllocationHandle_ref_usize_80f93(handle, size)
    }

    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_93b57(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Cloner, 0>::internal_Invoke_AllocationHandle_ref_usize_7f575(handle, size)
    }

    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8a3bd(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Cloner, 0>::internal_Invoke_AllocationHandle_ref_usize_c47b7(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_7eb74(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<
            crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed,
            crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableCustomSpace,
        >::internal_Invoke_AllocationHandle_ref_usize_95e45(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CompactableGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_bc852(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<CompactableGCed, CompactableCustomSpace>::internal_Invoke_AllocationHandle_ref_usize_f583d(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder_10 {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_74f1d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_10_void_8_0::internal_Invoke_AllocationHandle_ref_usize_539a3(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CompactableHolder<1>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_75150(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_1_void_8_0::internal_Invoke_AllocationHandle_ref_usize_97d69(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_CompactableHolder_3 {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d5240(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_CompactableHolder_3_void_8_0::internal_Invoke_AllocationHandle_ref_usize_49376(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ConcurrentlyTraceable> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_6fedb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ConcurrentlyTraceable, 0>::internal_Invoke_AllocationHandle_ref_usize_f47a0(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CustomGCed1> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_86f0e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<CustomGCed1, CustomSpace1>::internal_Invoke_AllocationHandle_ref_usize_583df(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CustomGCed2> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_acec6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<CustomGCed2, CustomSpace2>::internal_Invoke_AllocationHandle_ref_usize_07f4c(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CustomGCedFinal1> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_66c1b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<CustomGCedFinal1, CustomSpace1>::internal_Invoke_AllocationHandle_ref_usize_b2fad(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CustomGCedFinal2> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_5a60c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<CustomGCedFinal2, CustomSpace1>::internal_Invoke_AllocationHandle_ref_usize_4e5fb(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CustomGCedWithDoubleWordAlignment> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_f66b8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_d292::Invoke(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<CustomPadding_16> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_04824(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<CustomPadding_16, 0>::internal_Invoke_AllocationHandle_ref_usize_47fdb(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<DefaultCompactableGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b5d03(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<
            DefaultCompactableGCed,
            DefaultCompactableCustomSpace,
        >::internal_Invoke_AllocationHandle_ref_usize_10d98(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ff628(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_2cacb(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<DerivedGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_a8c21(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<DerivedGCed, 0>::internal_Invoke_AllocationHandle_ref_usize_924c9(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<DestructionCounter> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d640e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<DestructionCounter, 0>::internal_Invoke_AllocationHandle_ref_usize_88435(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<DoubleWordAligned> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_632f8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_d6d29::<DoubleWordAligned>::internal_Invoke_AllocationHandle_ref_usize_67042(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<DynamicallySized> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_1e90e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<DynamicallySized, 0>::internal_Invoke_AllocationHandle_ref_usize_a1e99(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<DynamicallySizedObject> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ed2d2(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<DynamicallySizedObject, 0>::internal_Invoke_AllocationHandle_ref_usize_10791(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<EphemeronHolder> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_e8196(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<EphemeronHolder, 0>::internal_Invoke_AllocationHandle_ref_usize_c8bd8(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<EphemeronHolderForKeyWithCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b98db(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<EphemeronHolderForKeyWithCallback, 0>::internal_Invoke_AllocationHandle_ref_usize_16667(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<EphemeronHolderWithMixins> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_438e1(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<EphemeronHolderWithMixins, 0>::internal_Invoke_AllocationHandle_ref_usize_6773b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ExpectAtomicPause> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_a44ff(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ExpectAtomicPause, 0>::internal_Invoke_AllocationHandle_ref_usize_1893b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Finalizable<131072>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_63f78(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeFinalizable_void_8_0::internal_Invoke_AllocationHandle_ref_usize_512ff(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Finalizable<32>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_979bb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalFinalizable_void_8_0::internal_Invoke_AllocationHandle_ref_usize_f3a7b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Foo> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_2e428(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Foo, 0>::internal_Invoke_AllocationHandle_ref_usize_e3423(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCInDestructor> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ae9a1(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCInDestructor, 0>::internal_Invoke_AllocationHandle_ref_usize_3ee47(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_695ae(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_ad779::internal_Invoke_AllocationHandle_ref_usize_55e4d(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_5fe48(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_a32c7::internal_Invoke_AllocationHandle_ref_usize_0406b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_f2945(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_128_void_8_0_9c1a5::internal_Invoke_AllocationHandle_ref_usize_32c49(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_6909d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_24d6b::internal_Invoke_AllocationHandle_ref_usize_f0b6c(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ba5cd(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_54abe::internal_Invoke_AllocationHandle_ref_usize_a8877(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_781cb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_131072_void_8_0_00a11::internal_Invoke_AllocationHandle_ref_usize_3515d(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_84658(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_4058c::internal_Invoke_AllocationHandle_ref_usize_b2931(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8da79(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_b1621::internal_Invoke_AllocationHandle_ref_usize_5fb4a(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_2e0c8(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_c3f2b::internal_Invoke_AllocationHandle_ref_usize_f4859(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_84bff(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_1_void_8_0_9ed36::internal_Invoke_AllocationHandle_ref_usize_a105a(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_f7232(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_240_void_8_0::internal_Invoke_AllocationHandle_ref_usize_33541(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_3769c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_256_void_8_0::internal_Invoke_AllocationHandle_ref_usize_28e57(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_c07f4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_1d47d::internal_Invoke_AllocationHandle_ref_usize_00403(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_e33b6(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_c8948::internal_Invoke_AllocationHandle_ref_usize_25bdb(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_9986e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_32_void_8_0_02b6d::internal_Invoke_AllocationHandle_ref_usize_21c93(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_13fdc(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_cc14b::internal_Invoke_AllocationHandle_ref_usize_df72e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_2ed1f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_2aaa4::internal_Invoke_AllocationHandle_ref_usize_f302a(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_c07d2(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_64_void_8_0_c0e2a::internal_Invoke_AllocationHandle_ref_usize_3334b(handle, size)
    }
}

impl
    MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>>
{
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_49cb2(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_65536_void_8_0::internal_Invoke_AllocationHandle_ref_usize_7f12b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b4456(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_44342::internal_Invoke_AllocationHandle_ref_usize_132a6(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_09893(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCed_8_void_8_0_3c6f9::internal_Invoke_AllocationHandle_ref_usize_f88da(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_a0852(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCed, 0>::internal_Invoke_AllocationHandle_ref_usize_c4c26(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_4e556(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_4c784(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d15a4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_86c43(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_813b2(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_6c27e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::marker_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_830ac(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_1ed36(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_27f0c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_0ff6a(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_90d52(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_ade12(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_f4e0b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_03e07(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_6f474(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_f29e8(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_497df(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_45d0b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_35445(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_f425b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_34860(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_b6bb7(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_cdb42(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_edd65(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_3680e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::allocation_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_42b27(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::testing_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_e0bf0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::testing_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_e2e6b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::member_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_93ece(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::member_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_c72e4(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8dc1d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_177d6(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedExpectSweepingOnOwningThread> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_83c24(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedExpectSweepingOnOwningThread, 0>::internal_Invoke_AllocationHandle_ref_usize_af635(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedHolder<ConcurrentlyTraceable>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b1414(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_1048::internal_Invoke_AllocationHandle_ref_usize_4c484(
            handle, size,
        )
    }
}

impl
    MakeGarbageCollectedTraitBase<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>>
{
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_29fd4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_GCed_void_8_0::internal_Invoke_AllocationHandle_ref_usize_f8ac6(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedHolder<GCedWithCallback>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_eb1e3(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_17f4::internal_Invoke_AllocationHandle_ref_usize_ad310(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase<GCedHolder<Mixin>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_7da8b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_GCedHolder_Mixin_void_8_0::internal_Invoke_AllocationHandle_ref_usize_1a14e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b8a63(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_b1bf::internal_Invoke_AllocationHandle_ref_usize_f3528(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase<GCedMixinApplication> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d5d5f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedMixinApplication, 1>::internal_Invoke_AllocationHandle_ref_usize_aabe0(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d74ed(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_fbdfb(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_0e925(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_edad4(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_fd6f1(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithCallback, 0>::internal_Invoke_AllocationHandle_ref_usize_7bc0b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithCallbackAndChild> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ca6d0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithCallbackAndChild, 0>::internal_Invoke_AllocationHandle_ref_usize_67950(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithComposite> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b723c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithComposite, 0>::internal_Invoke_AllocationHandle_ref_usize_7d614(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithCompositeWithVtable> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b1b86(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithCompositeWithVtable, 0>::internal_Invoke_AllocationHandle_ref_usize_68b34(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithConstWeakMember> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_09b45(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithConstWeakMember, 0>::internal_Invoke_AllocationHandle_ref_usize_d80ca(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithCustomWeakCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_078e0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithCustomWeakCallback, 0>::internal_Invoke_AllocationHandle_ref_usize_8e87e(handle, size)
    }
}

impl
    MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback>
{
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d9381(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_c0179(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithDestructor> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_80729(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithDestructor, 0>::internal_Invoke_AllocationHandle_ref_usize_0582d(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithFinalizer> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_54389(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithFinalizer, 0>::internal_Invoke_AllocationHandle_ref_usize_f2f7e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithInConstructionCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_7ba9a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithInConstructionCallback, 0>::internal_Invoke_AllocationHandle_ref_usize_08c22(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithInConstructionCallbackWithMember> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_19ca1(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            GCedWithInConstructionCallbackWithMember,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_a30b8(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_73942(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_94ec::internal_Invoke_AllocationHandle_ref_usize_6857b(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_55519(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_700e::internal_Invoke_AllocationHandle_ref_usize_5efe0(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithInlinedArray> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_2a29a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithInlinedArray, 0>::internal_Invoke_AllocationHandle_ref_usize_7ad48(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMembers> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_0a945(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithMembers, 0>::internal_Invoke_AllocationHandle_ref_usize_90ef6(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_f0cce(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_a6952(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_fc1b9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_20b0f(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_3d2a0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_67dce(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_13c73(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_35b88(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_93948(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithMixin, 1>::internal_Invoke_AllocationHandle_ref_usize_daa3e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_86aea(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_6528f(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMixinWithInConstructionCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d1b97(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            GCedWithMixinWithInConstructionCallback,
            1,
        >::internal_Invoke_AllocationHandle_ref_usize_09c13(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMixinWithPostConstructionCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d24d4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            GCedWithMixinWithPostConstructionCallback,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_4660c(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMixins> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_a6445(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithMixins, 1>::internal_Invoke_AllocationHandle_ref_usize_b5901(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMultipleComposite> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_2acc5(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithMultipleComposite, 0>::internal_Invoke_AllocationHandle_ref_usize_b4207(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8277e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            GCedWithMultipleCompositeUninitializedVtable,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_53482(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMultipleMember<CompressedPointer>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_f756f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_ee0e::internal_Invoke_AllocationHandle_ref_usize_c5b00(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithMultipleMember<RawPointer>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_bcc6c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_dc57::internal_Invoke_AllocationHandle_ref_usize_6d07b(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithPostConstructionCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_0eb8e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithPostConstructionCallback, 0>::internal_Invoke_AllocationHandle_ref_usize_49fd8(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<HeapAllocatedArray> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_45b26(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<HeapAllocatedArray, 0>::internal_Invoke_AllocationHandle_ref_usize_0fa71(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Holder_GCedWithCallbackAndChild> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_a7d32(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Holder_GCedWithCallbackAndChild, 0>::internal_Invoke_AllocationHandle_ref_usize_2bd9a(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_25b28(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_b449d(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Holder> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_65f65(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Holder, 0>::internal_Invoke_AllocationHandle_ref_usize_37b78(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<InConstructionWithYoungRef<1>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_80f80(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_c457::internal_Invoke_AllocationHandle_ref_usize_fb8e3(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase<InConstructionWithYoungRef<0>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_59fda(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_3569::internal_Invoke_AllocationHandle_ref_usize_7cfa4(
            handle, size,
        )
    }
}

impl MakeGarbageCollectedTraitBase<KeyWithCallback> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b8ab9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<KeyWithCallback, 0>::internal_Invoke_AllocationHandle_ref_usize_7afc5(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<LargeDoubleWordAligned> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ffdd7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_d6d29::<LargeDoubleWordAligned>::internal_Invoke_AllocationHandle_ref_usize_8ead7(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_51f82(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            LargeObjectCheckingPayloadForZeroMemory,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_dabb5(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<LargeObjectGCDuringCtor> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_a1c2a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<LargeObjectGCDuringCtor, 0>::internal_Invoke_AllocationHandle_ref_usize_42cec(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<LargeSampledObject> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_bbee4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<LargeSampledObject, 0>::internal_Invoke_AllocationHandle_ref_usize_4eeaa(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<LinkedNode> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8f3ca(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<LinkedNode, 0>::internal_Invoke_AllocationHandle_ref_usize_33cea(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<MixinInstanceWithoutTrace> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_5b131(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<MixinInstanceWithoutTrace, 1>::internal_Invoke_AllocationHandle_ref_usize_db905(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<MutatingPrefinalizer> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_aa28e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<MutatingPrefinalizer, 0>::internal_Invoke_AllocationHandle_ref_usize_ae530(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<NestedInConstructionWithYoungRef_0> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_d6542(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<NestedInConstructionWithYoungRef_0, 0>::internal_Invoke_AllocationHandle_ref_usize_d8cbe(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<NoName> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_1e164(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<NoName, 0>::internal_Invoke_AllocationHandle_ref_usize_6d748(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<NonFinalizable<131072>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ba078(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_LargeNonFinalizable_void_8_0::internal_Invoke_AllocationHandle_ref_usize_85bea(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<NonFinalizable<32>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_45032(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_NormalNonFinalizable_void_8_0::internal_Invoke_AllocationHandle_ref_usize_7cf49(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<NonTraceableGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_853c9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<NonTraceableGCed, 0>::internal_Invoke_AllocationHandle_ref_usize_266a7(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<NotCompactableGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_e91e4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<
            NotCompactableGCed,
            NotCompactableCustomSpace,
        >::internal_Invoke_AllocationHandle_ref_usize_442a6(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<NotConcurrentlyTraceable> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_eae07(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<NotConcurrentlyTraceable, 0>::internal_Invoke_AllocationHandle_ref_usize_ad744(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ObjectWithEphemeronPair> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_006fb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ObjectWithEphemeronPair, 0>::internal_Invoke_AllocationHandle_ref_usize_de089(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<OtherNoName> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_ed091(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<OtherNoName, 0>::internal_Invoke_AllocationHandle_ref_usize_db499(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ParentWithMixinPointer> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_243e9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ParentWithMixinPointer, 0>::internal_Invoke_AllocationHandle_ref_usize_2b012(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<PointsBack> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_fb417(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<PointsBack, 0>::internal_Invoke_AllocationHandle_ref_usize_e5cbf(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<RegularGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_0e088(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<RegularGCed, 0>::internal_Invoke_AllocationHandle_ref_usize_c4b2e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<SampledObject> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_f2e25(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<SampledObject, 0>::internal_Invoke_AllocationHandle_ref_usize_360e5(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<SimpleGCed<131072>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_090ed(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Large_void_8_0::internal_Invoke_AllocationHandle_ref_usize_a125e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<SimpleGCed<16>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_5f31c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_SimpleGCed_16_void_8_0::internal_Invoke_AllocationHandle_ref_usize_5551f(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<SimpleGCed<64>> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_9bce4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        MakeGarbageCollectedTraitInternal_AllocationDispatcher_Small_void_8_0::internal_Invoke_AllocationHandle_ref_usize_bc97e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<SimpleObject> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_9d5a0(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<SimpleObject, 0>::internal_Invoke_AllocationHandle_ref_usize_e5923(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<SubClass> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_fd1a3(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<SubClass, 0>::internal_Invoke_AllocationHandle_ref_usize_10a94(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<SubData> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_11013(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<SubData, 0>::internal_Invoke_AllocationHandle_ref_usize_4fe28(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<SuperClass> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_6fdfa(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<SuperClass, 0>::internal_Invoke_AllocationHandle_ref_usize_f9e57(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<TraceCounter> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_bbbe4(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<TraceCounter, 0>::internal_Invoke_AllocationHandle_ref_usize_8c75b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<TraceableGCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_2715c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<TraceableGCed, 0>::internal_Invoke_AllocationHandle_ref_usize_9c085(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<WeakTableBacking> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_9168e(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<WeakTableBacking, 0>::internal_Invoke_AllocationHandle_ref_usize_08f8c(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<WeakTableHolder> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_33929(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<WeakTableHolder, 0>::internal_Invoke_AllocationHandle_ref_usize_e1bff(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedInherited> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b258d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedInherited, 0>::internal_Invoke_AllocationHandle_ref_usize_d9b4e(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ConsoleImpl> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8126d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ConsoleImpl, 1>::internal_Invoke_AllocationHandle_ref_usize_d4296(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<BaseWithoutName> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_71b5c(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<BaseWithoutName, 0>::internal_Invoke_AllocationHandle_ref_usize_0e7a8(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ExternalData> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_3bfed(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ExternalData, 0>::internal_Invoke_AllocationHandle_ref_usize_66531(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ExternalDataWithJSRef> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_39733(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ExternalDataWithJSRef, 0>::internal_Invoke_AllocationHandle_ref_usize_4b6de(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8832f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
            CustomSpaceForTest,
        >::internal_Invoke_AllocationHandle_ref_usize_713a8(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_47f3a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_0c066(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithCppHeapExternalJSRef> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_0aba7(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithCppHeapExternalJSRef, 0>::internal_Invoke_AllocationHandle_ref_usize_d0c44(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithDynamicName> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_71f86(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithDynamicName, 0>::internal_Invoke_AllocationHandle_ref_usize_fbc4b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithHeapRef> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_4211d(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithHeapRef, 0>::internal_Invoke_AllocationHandle_ref_usize_2d1ce(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithJSRef> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_683bd(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithJSRef, 0>::internal_Invoke_AllocationHandle_ref_usize_782d9(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithTracedReference> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_b896f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithTracedReference, 0>::internal_Invoke_AllocationHandle_ref_usize_50bf9(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<InConstructionObjectReferringToGlobalHandle> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_faa37(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            InConstructionObjectReferringToGlobalHandle,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_225bd(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ResetReferenceInDestructorObject> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_5452a(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ResetReferenceInDestructorObject, 0>::internal_Invoke_AllocationHandle_ref_usize_45fd8(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<ResettingPreFinalizer> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_a2186(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<ResettingPreFinalizer, 0>::internal_Invoke_AllocationHandle_ref_usize_37000(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8a4fd(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_770e4(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<Wrappable> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_cd7fb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<Wrappable, 0>::internal_Invoke_AllocationHandle_ref_usize_59728(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<WrappedContext> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_95406(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<WrappedContext, 0>::internal_Invoke_AllocationHandle_ref_usize_c6468(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<WrappedData> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_5e832(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<WrappedData, 0>::internal_Invoke_AllocationHandle_ref_usize_d202b(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<WrappedWithConservativeGCInCtor> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_02cfb(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<WrappedWithConservativeGCInCtor, 0>::internal_Invoke_AllocationHandle_ref_usize_e92d5(handle, size)
    }
}

impl
    MakeGarbageCollectedTraitBase<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    >
{
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_966f9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_9229f::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableCustomSpace,
        >::internal_Invoke_AllocationHandle_ref_usize_ae77f(handle, size)
    }
}

impl
    MakeGarbageCollectedTraitBase<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
    >
{
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_4e65b(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
            0,
        >::internal_Invoke_AllocationHandle_ref_usize_cd786(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<EphemeronContainer> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_bb7a9(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<EphemeronContainer, 0>::internal_Invoke_AllocationHandle_ref_usize_731a6(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<EphemeronContainerBacking> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_8fc54(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<EphemeronContainerBacking, 0>::internal_Invoke_AllocationHandle_ref_usize_33a72(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<EphemeronKey> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_52e3f(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<EphemeronKey, 0>::internal_Invoke_AllocationHandle_ref_usize_9ffc7(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<EphemeronValue> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_c66b3(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<EphemeronValue, 0>::internal_Invoke_AllocationHandle_ref_usize_a2b19(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<GCedWithWeakMember> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_6d787(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<GCedWithWeakMember, 0>::internal_Invoke_AllocationHandle_ref_usize_707b6(handle, size)
    }
}

impl MakeGarbageCollectedTraitBase<DummyWrappable> {
    #[inline(always)]
    pub unsafe fn cppgc_Allocate_AllocationHandle_ref_usize_2f526(
        handle: *mut AllocationHandle,
        size: usize,
    ) -> *mut rt::c_void {
        internal_MakeGarbageCollectedTraitInternal_AllocationDispatcher_98c69::<DummyWrappable, 0>::internal_Invoke_AllocationHandle_ref_usize_cf4aa(handle, size)
    }
}

impl
    MakeGarbageCollectedTrait<
        CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
    >
{
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_f4ef4(
        handle: *mut AllocationHandle,
    ) -> *mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject {
        let memory = MakeGarbageCollectedTraitBase::<
            CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
        >::cppgc_Allocate_AllocationHandle_ref_usize_05829(
            handle,
            size_of::<
                CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
            >(),
        );
        let object = rt::new_at(memory as *mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject, rt::zeroed!(CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject));
        MakeGarbageCollectedTraitBase::<
            CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
        >::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<MovableSampledGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_0ebfb(handle: *mut AllocationHandle) -> *mut MovableSampledGCed {
        let memory =
            MakeGarbageCollectedTraitBase::<MovableSampledGCed>::cppgc_Allocate_AllocationHandle_ref_usize_77a01(
                handle,
                size_of::<MovableSampledGCed>(),
            );
        let object = rt::new_at(memory as *mut MovableSampledGCed, MovableSampledGCed::new());
        MakeGarbageCollectedTraitBase::<MovableSampledGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<MovableSampledHolder> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_19b89(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut MovableSampledHolder {
        let memory =
            MakeGarbageCollectedTraitBase::<MovableSampledHolder>::cppgc_Allocate_AllocationHandle_ref_usize_09bc4(
                handle,
                size_of::<MovableSampledHolder>(),
            );
        let object = memory as *mut MovableSampledHolder;
        MovableSampledHolder::ctor(object, args);
        MakeGarbageCollectedTraitBase::<MovableSampledHolder>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<AlignedCustomPadding_16> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_5e3aa(
        handle: *mut AllocationHandle,
    ) -> *mut AlignedCustomPadding_16 {
        let memory =
            MakeGarbageCollectedTraitBase::<AlignedCustomPadding_16>::cppgc_Allocate_AllocationHandle_ref_usize_267eb(
                handle,
                size_of::<AlignedCustomPadding_16>(),
            );
        let object = rt::new_at(memory as *mut AlignedCustomPadding_16, rt::zeroed!(AlignedCustomPadding_16));
        MakeGarbageCollectedTraitBase::<AlignedCustomPadding_16>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_fc00b(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut AllocatingFinalizer {
        let memory =
            MakeGarbageCollectedTraitBase::<AllocatingFinalizer>::cppgc_Allocate_AllocationHandle_ref_usize_541e2(
                handle,
                size_of::<AllocatingFinalizer>(),
            );
        let object = rt::new_at(memory as *mut AllocatingFinalizer, AllocatingFinalizer::new(args));
        MakeGarbageCollectedTraitBase::<AllocatingFinalizer>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CallbackInCtor> {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_abded(
        handle: *mut AllocationHandle,
        args: *mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda,
    ) -> *mut CallbackInCtor {
        let memory = MakeGarbageCollectedTraitBase::<CallbackInCtor>::cppgc_Allocate_AllocationHandle_ref_usize_cef90(
            handle,
            size_of::<CallbackInCtor>(),
        );
        let object = memory as *mut CallbackInCtor;
        _ = CallbackInCtor::new_Lambda(*args);
        MakeGarbageCollectedTraitBase::<CallbackInCtor>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_31f55(
        handle: *mut AllocationHandle,
    ) -> *mut CheckGCedWithMixinInConstructionBeforeInitializerList {
        let memory = MakeGarbageCollectedTraitBase::<CheckGCedWithMixinInConstructionBeforeInitializerList>::cppgc_Allocate_AllocationHandle_ref_usize_08971(handle, size_of::<CheckGCedWithMixinInConstructionBeforeInitializerList>());
        let object = memory as *mut CheckGCedWithMixinInConstructionBeforeInitializerList;
        CheckGCedWithMixinInConstructionBeforeInitializerList::ctor(object);
        MakeGarbageCollectedTraitBase::<CheckGCedWithMixinInConstructionBeforeInitializerList>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CheckObjectInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_5c2cf(
        handle: *mut AllocationHandle,
    ) -> *mut CheckObjectInConstructionBeforeInitializerList {
        let memory = MakeGarbageCollectedTraitBase::<CheckObjectInConstructionBeforeInitializerList>::cppgc_Allocate_AllocationHandle_ref_usize_3fed5(handle, size_of::<CheckObjectInConstructionBeforeInitializerList>());
        let object = memory as *mut CheckObjectInConstructionBeforeInitializerList;
        CheckObjectInConstructionBeforeInitializerList::ctor(object);
        MakeGarbageCollectedTraitBase::<CheckObjectInConstructionBeforeInitializerList>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<Child> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_a67b6(handle: *mut AllocationHandle) -> *mut Child {
        let memory = MakeGarbageCollectedTraitBase::<Child>::cppgc_Allocate_AllocationHandle_ref_usize_d6fa2(
            handle,
            size_of::<Child>(),
        );
        let object = rt::new_at(memory as *mut Child, Child::new());
        MakeGarbageCollectedTraitBase::<Child>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_244d0(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child>::cppgc_Allocate_AllocationHandle_ref_usize_6805c(handle, size_of::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child,
            crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<ClassWithName> {
    #[inline]
    pub unsafe fn cppgc_Call_i8_array_ref_AllocationHandle_ref_i8_array_ref_288_7d88b(
        handle: *mut AllocationHandle,
        args: *const [i8; 11],
    ) -> *mut ClassWithName {
        let memory = MakeGarbageCollectedTraitBase::<ClassWithName>::cppgc_Allocate_AllocationHandle_ref_usize_ac8da(
            handle,
            size_of::<ClassWithName>(),
        );
        let object = rt::new_at(memory as *mut ClassWithName, ClassWithName::new(args as *const i8));
        MakeGarbageCollectedTraitBase::<ClassWithName>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Cloner> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_i32_AllocationHandle_ref_AllocationHandle_ref_i32_r_02d63(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::cppgc_Allocate_AllocationHandle_ref_usize_f6de1(
            handle,
            size_of::<Cloner>(),
        );
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_usize_AllocationHandle_ref_AllocationHandle_ref_usize_78044(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::cppgc_Allocate_AllocationHandle_ref_usize_f6de1(
            handle,
            size_of::<Cloner>(),
        );
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3));
        MakeGarbageCollectedTraitBase::<Cloner>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_i32_AllocationHandle_ref_AllocationHandle_ref_i32_r_a2cae(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::cppgc_Allocate_AllocationHandle_ref_usize_ce8bb(
            handle,
            size_of::<Cloner>(),
        );
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_usize_AllocationHandle_ref_AllocationHandle_ref_usize_93418(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::cppgc_Allocate_AllocationHandle_ref_usize_ce8bb(
            handle,
            size_of::<Cloner>(),
        );
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3));
        MakeGarbageCollectedTraitBase::<Cloner>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_i32_AllocationHandle_ref_AllocationHandle_ref_i32_r_741d4(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::cppgc_Allocate_AllocationHandle_ref_usize_93b57(
            handle,
            size_of::<Cloner>(),
        );
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_usize_AllocationHandle_ref_AllocationHandle_ref_usize_ecd42(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::cppgc_Allocate_AllocationHandle_ref_usize_93b57(
            handle,
            size_of::<Cloner>(),
        );
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3));
        MakeGarbageCollectedTraitBase::<Cloner>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_i32_AllocationHandle_ref_AllocationHandle_ref_i32_r_40959(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut i32,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::cppgc_Allocate_AllocationHandle_ref_usize_8a3bd(
            handle,
            size_of::<Cloner>(),
        );
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3 as usize));
        MakeGarbageCollectedTraitBase::<Cloner>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_usize_AllocationHandle_ref_AllocationHandle_ref_usize_fa55a(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut usize,
    ) -> *mut Cloner {
        let memory = MakeGarbageCollectedTraitBase::<Cloner>::cppgc_Allocate_AllocationHandle_ref_usize_8a3bd(
            handle,
            size_of::<Cloner>(),
        );
        let object = rt::new_at(memory as *mut Cloner, Cloner::new(args, *args_3));
        MakeGarbageCollectedTraitBase::<Cloner>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CompactableGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c2f5a(handle: *mut AllocationHandle) -> *mut CompactableGCed {
        let memory = MakeGarbageCollectedTraitBase::<CompactableGCed>::cppgc_Allocate_AllocationHandle_ref_usize_bc852(
            handle,
            size_of::<CompactableGCed>(),
        );
        let object = memory as *mut CompactableGCed;
        MakeGarbageCollectedTraitBase::<CompactableGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_86d55(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_7eb74(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed,
            crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait_CompactableHolder_10 {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_124e2(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut CompactableHolder<10, 10> {
        let memory =
            MakeGarbageCollectedTraitBase_CompactableHolder_10::cppgc_Allocate_AllocationHandle_ref_usize_74f1d(
                handle,
                size_of::<CompactableHolder<10, 10>>(),
            );
        let object = memory as *mut CompactableHolder<10, 10>;
        CompactableHolder::<10, 10>::local_ctor_AllocationHandle_ref_a559a(object, args);
        MakeGarbageCollectedTraitBase_CompactableHolder_10::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CompactableHolder<1>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_5f0ac(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut CompactableHolder<1> {
        let memory =
            MakeGarbageCollectedTraitBase::<CompactableHolder<1>>::cppgc_Allocate_AllocationHandle_ref_usize_75150(
                handle,
                size_of::<CompactableHolder<1>>(),
            );
        let object = memory as *mut CompactableHolder<1>;
        <CompactableHolder<1>>::local_ctor_AllocationHandle_ref_2ce01(object, args);
        MakeGarbageCollectedTraitBase::<CompactableHolder<1>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_CompactableHolder_3 {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_b2c29(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut CompactableHolder<3, 3> {
        let memory = MakeGarbageCollectedTraitBase_CompactableHolder_3::cppgc_Allocate_AllocationHandle_ref_usize_d5240(
            handle,
            size_of::<CompactableHolder<3, 3>>(),
        );
        let object = memory as *mut CompactableHolder<3, 3>;
        CompactableHolder::<3, 3>::local_ctor_AllocationHandle_ref_1eaf2(object, args);
        MakeGarbageCollectedTraitBase_CompactableHolder_3::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_6fc65(
        handle: *mut AllocationHandle,
    ) -> *mut ConcurrentlyTraceable {
        let memory =
            MakeGarbageCollectedTraitBase::<ConcurrentlyTraceable>::cppgc_Allocate_AllocationHandle_ref_usize_6fedb(
                handle,
                size_of::<ConcurrentlyTraceable>(),
            );
        let object = memory as *mut ConcurrentlyTraceable;
        MakeGarbageCollectedTraitBase::<ConcurrentlyTraceable>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<CustomGCed1> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_008d1(handle: *mut AllocationHandle) -> *mut CustomGCed1 {
        let memory = MakeGarbageCollectedTraitBase::<CustomGCed1>::cppgc_Allocate_AllocationHandle_ref_usize_86f0e(
            handle,
            size_of::<CustomGCed1>(),
        );
        let object = memory as *mut CustomGCed1;
        MakeGarbageCollectedTraitBase::<CustomGCed1>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CustomGCed2> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_f5390(handle: *mut AllocationHandle) -> *mut CustomGCed2 {
        let memory = MakeGarbageCollectedTraitBase::<CustomGCed2>::cppgc_Allocate_AllocationHandle_ref_usize_acec6(
            handle,
            size_of::<CustomGCed2>(),
        );
        let object = memory as *mut CustomGCed2;
        MakeGarbageCollectedTraitBase::<CustomGCed2>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_5031d(handle: *mut AllocationHandle) -> *mut CustomGCedFinal1 {
        let memory = MakeGarbageCollectedTraitBase::<CustomGCedFinal1>::cppgc_Allocate_AllocationHandle_ref_usize_66c1b(
            handle,
            size_of::<CustomGCedFinal1>(),
        );
        let object = memory as *mut CustomGCedFinal1;
        MakeGarbageCollectedTraitBase::<CustomGCedFinal1>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c9109(handle: *mut AllocationHandle) -> *mut CustomGCedFinal2 {
        let memory = MakeGarbageCollectedTraitBase::<CustomGCedFinal2>::cppgc_Allocate_AllocationHandle_ref_usize_5a60c(
            handle,
            size_of::<CustomGCedFinal2>(),
        );
        let object = memory as *mut CustomGCedFinal2;
        MakeGarbageCollectedTraitBase::<CustomGCedFinal2>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<CustomGCedWithDoubleWordAlignment> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c1790(
        handle: *mut AllocationHandle,
    ) -> *mut CustomGCedWithDoubleWordAlignment {
        let memory = MakeGarbageCollectedTraitBase::<CustomGCedWithDoubleWordAlignment>::cppgc_Allocate_AllocationHandle_ref_usize_f66b8(handle, size_of::<CustomGCedWithDoubleWordAlignment>());
        let object = memory as *mut CustomGCedWithDoubleWordAlignment;
        MakeGarbageCollectedTraitBase::<CustomGCedWithDoubleWordAlignment>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<CustomPadding_16> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_d3682(handle: *mut AllocationHandle) -> *mut CustomPadding_16 {
        let memory = MakeGarbageCollectedTraitBase::<CustomPadding_16>::cppgc_Allocate_AllocationHandle_ref_usize_04824(
            handle,
            size_of::<CustomPadding_16>(),
        );
        let object = rt::new_at(memory as *mut CustomPadding_16, rt::zeroed!(CustomPadding_16));
        MakeGarbageCollectedTraitBase::<CustomPadding_16>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<DefaultCompactableGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_2bf85(
        handle: *mut AllocationHandle,
    ) -> *mut DefaultCompactableGCed {
        let memory =
            MakeGarbageCollectedTraitBase::<DefaultCompactableGCed>::cppgc_Allocate_AllocationHandle_ref_usize_b5d03(
                handle,
                size_of::<DefaultCompactableGCed>(),
            );
        let object = memory as *mut DefaultCompactableGCed;
        MakeGarbageCollectedTraitBase::<DefaultCompactableGCed>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_6480c(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>::cppgc_Allocate_AllocationHandle_ref_usize_ff628(handle, size_of::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed,
            crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<DerivedGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_9b888(handle: *mut AllocationHandle) -> *mut DerivedGCed {
        let memory = MakeGarbageCollectedTraitBase::<DerivedGCed>::cppgc_Allocate_AllocationHandle_ref_usize_a8c21(
            handle,
            size_of::<DerivedGCed>(),
        );
        let object = rt::new_at(memory as *mut DerivedGCed, DerivedGCed::new());
        MakeGarbageCollectedTraitBase::<DerivedGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<DestructionCounter> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_69643(handle: *mut AllocationHandle) -> *mut DestructionCounter {
        let memory =
            MakeGarbageCollectedTraitBase::<DestructionCounter>::cppgc_Allocate_AllocationHandle_ref_usize_d640e(
                handle,
                size_of::<DestructionCounter>(),
            );
        let object = memory as *mut DestructionCounter;
        MakeGarbageCollectedTraitBase::<DestructionCounter>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<DoubleWordAligned> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c2902(handle: *mut AllocationHandle) -> *mut DoubleWordAligned {
        let memory =
            MakeGarbageCollectedTraitBase::<DoubleWordAligned>::cppgc_Allocate_AllocationHandle_ref_usize_632f8(
                handle,
                size_of::<DoubleWordAligned>(),
            );
        let object = memory as *mut DoubleWordAligned;
        MakeGarbageCollectedTraitBase::<DoubleWordAligned>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<DynamicallySized> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_cc29c(handle: *mut AllocationHandle) -> *mut DynamicallySized {
        let memory = MakeGarbageCollectedTraitBase::<DynamicallySized>::cppgc_Allocate_AllocationHandle_ref_usize_1e90e(
            handle,
            size_of::<DynamicallySized>(),
        );
        let object = memory as *mut DynamicallySized;
        MakeGarbageCollectedTraitBase::<DynamicallySized>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_061dd(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut DynamicallySized {
        let size_to_allocate: usize = size_of::<DynamicallySized>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<DynamicallySized>::cppgc_Allocate_AllocationHandle_ref_usize_1e90e(
            handle,
            size_to_allocate,
        );
        let object = memory as *mut DynamicallySized;
        MakeGarbageCollectedTraitBase::<DynamicallySized>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolder> {
    #[inline]
    pub unsafe fn Call_GCed_ptr_ref_GCed_ptr_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
        args_3: *mut *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
    ) -> *mut EphemeronHolder {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolder>::cppgc_Allocate_AllocationHandle_ref_usize_e8196(
            handle,
            size_of::<EphemeronHolder>(),
        );
        let object = memory as *mut EphemeronHolder;
        EphemeronHolder::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<EphemeronHolder>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_GCed_ptr_ref_mutrtcvoid(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
        args_3: *mut *mut rt::c_void,
    ) -> *mut EphemeronHolder {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolder>::cppgc_Allocate_AllocationHandle_ref_usize_e8196(
            handle,
            size_of::<EphemeronHolder>(),
        );
        let object = memory as *mut EphemeronHolder;
        EphemeronHolder::ctor(
            object,
            *args,
            std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>(),
        );
        MakeGarbageCollectedTraitBase::<EphemeronHolder>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_mutrtcvoid_GCed_ptr_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_3: *mut *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
    ) -> *mut EphemeronHolder {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolder>::cppgc_Allocate_AllocationHandle_ref_usize_e8196(
            handle,
            size_of::<EphemeronHolder>(),
        );
        let object = memory as *mut EphemeronHolder;
        EphemeronHolder::ctor(
            object,
            std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>(),
            *args_3,
        );
        MakeGarbageCollectedTraitBase::<EphemeronHolder>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn Call_3f14(
        handle: *mut AllocationHandle,
        args: *mut *mut KeyWithCallback,
        args_3: *const *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
    ) -> *mut EphemeronHolderForKeyWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronHolderForKeyWithCallback>::cppgc_Allocate_AllocationHandle_ref_usize_b98db(handle, size_of::<EphemeronHolderForKeyWithCallback>());
        let object = memory as *mut EphemeronHolderForKeyWithCallback;
        EphemeronHolderForKeyWithCallback::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<EphemeronHolderForKeyWithCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn Call_3f9b(
        handle: *mut AllocationHandle,
        args: *mut *mut GCedWithMixin,
        args_3: *mut *mut GCedWithMixin,
    ) -> *mut EphemeronHolderWithMixins {
        let memory =
            MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::cppgc_Allocate_AllocationHandle_ref_usize_438e1(
                handle,
                size_of::<EphemeronHolderWithMixins>(),
            );
        let object = memory as *mut EphemeronHolderWithMixins;
        EphemeronHolderWithMixins::ctor(
            object,
            if (*args).is_null() {
                std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin>()
            } else {
                &raw mut (**args).base_Mixin
            },
            if (*args_3).is_null() {
                std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin>()
            } else {
                &raw mut (**args_3).base_Mixin
            },
        );
        MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::MarkObjectAsFullyConstructed(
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
        let memory =
            MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::cppgc_Allocate_AllocationHandle_ref_usize_438e1(
                handle,
                size_of::<EphemeronHolderWithMixins>(),
            );
        let object = memory as *mut EphemeronHolderWithMixins;
        EphemeronHolderWithMixins::ctor(
            object,
            if (*args).is_null() {
                std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin>()
            } else {
                &raw mut (**args).base_Mixin
            },
            std::ptr::null_mut::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin>(),
        );
        MakeGarbageCollectedTraitBase::<EphemeronHolderWithMixins>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn cppgc_Call_Heap_ref_AllocationHandle_ref_Heap_ref_288_7f181(
        handle: *mut AllocationHandle,
        args: *mut Heap,
    ) -> *mut ExpectAtomicPause {
        let memory =
            MakeGarbageCollectedTraitBase::<ExpectAtomicPause>::cppgc_Allocate_AllocationHandle_ref_usize_a44ff(
                handle,
                size_of::<ExpectAtomicPause>(),
            );
        let object = memory as *mut ExpectAtomicPause;
        ExpectAtomicPause::ctor(object, &raw mut (*args).base_HeapBase.base_HeapHandle);
        MakeGarbageCollectedTraitBase::<ExpectAtomicPause>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Finalizable<131072>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_ba5d6(handle: *mut AllocationHandle) -> *mut Finalizable<131072> {
        let memory =
            MakeGarbageCollectedTraitBase::<Finalizable<131072>>::cppgc_Allocate_AllocationHandle_ref_usize_63f78(
                handle,
                size_of::<Finalizable<131072>>(),
            );
        let object = memory as *mut Finalizable<131072>;
        Finalizable::<131072>::ctor(object);
        MakeGarbageCollectedTraitBase::<Finalizable<131072>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Finalizable<32>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_85622(handle: *mut AllocationHandle) -> *mut Finalizable<32> {
        let memory = MakeGarbageCollectedTraitBase::<Finalizable<32>>::cppgc_Allocate_AllocationHandle_ref_usize_979bb(
            handle,
            size_of::<Finalizable<32>>(),
        );
        let object = rt::new_at(memory as *mut Finalizable<32>, Finalizable::<32>::new());
        MakeGarbageCollectedTraitBase::<Finalizable<32>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Foo> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b49a3(handle: *mut AllocationHandle) -> *mut Foo {
        let memory = MakeGarbageCollectedTraitBase::<Foo>::cppgc_Allocate_AllocationHandle_ref_usize_2e428(
            handle,
            size_of::<Foo>(),
        );
        let object = memory as *mut Foo;
        _ = Foo::new();
        MakeGarbageCollectedTraitBase::<Foo>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_f759e(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut Foo {
        let size_to_allocate: usize = size_of::<Foo>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<Foo>::cppgc_Allocate_AllocationHandle_ref_usize_2e428(
            handle,
            size_to_allocate,
        );
        let object = memory as *mut Foo;
        _ = Foo::new();
        MakeGarbageCollectedTraitBase::<Foo>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCInDestructor> {
    #[inline]
    pub unsafe fn Call_Heap_ptr_ref(handle: *mut AllocationHandle, args: *mut *mut Heap) -> *mut GCInDestructor {
        let memory = MakeGarbageCollectedTraitBase::<GCInDestructor>::cppgc_Allocate_AllocationHandle_ref_usize_ae9a1(
            handle,
            size_of::<GCInDestructor>(),
        );
        let object = rt::new_at(memory as *mut GCInDestructor, GCInDestructor::new(*args));
        MakeGarbageCollectedTraitBase::<GCInDestructor>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_08b98(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>>::cppgc_Allocate_AllocationHandle_ref_usize_5fe48(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>;
        *object = rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>);
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<128>::local_ctor_bc156(object);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_9978e(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>::cppgc_Allocate_AllocationHandle_ref_usize_f2945(handle, size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>;
        *object = rt::zeroed!(crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>);
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<128>::local_ctor_f5848(object);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_df2f6(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>>::cppgc_Allocate_AllocationHandle_ref_usize_695ae(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_ef5e8(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072> {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>,
        >::cppgc_Allocate_AllocationHandle_ref_usize_6909d(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>;
        *object = rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>);
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<131072>::local_ctor_4f425(object);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_0560b(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072> {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>,
        >::cppgc_Allocate_AllocationHandle_ref_usize_781cb(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>;
        *object = rt::zeroed!(crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>);
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<131072>::local_ctor_ee02a(object);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_ed2a1(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>>::cppgc_Allocate_AllocationHandle_ref_usize_ba5cd(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_daf97(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::cppgc_Allocate_AllocationHandle_ref_usize_2e0c8(handle, size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<1>::local_new_4d750(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_651e9(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1> {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>,
        >::cppgc_Allocate_AllocationHandle_ref_usize_84bff(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>),
        );
        MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>,
        >::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_6a778(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>>::cppgc_Allocate_AllocationHandle_ref_usize_8da79(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_0cece(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>>::cppgc_Allocate_AllocationHandle_ref_usize_84658(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>,
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<1>::local_new_14b2f(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8ecfc(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::cppgc_Allocate_AllocationHandle_ref_usize_f7232(handle, size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>;
        *object = rt::zeroed!(crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>);
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<240>::local_ctor_67273(object);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b1777(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::cppgc_Allocate_AllocationHandle_ref_usize_3769c(handle, size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>;
        *object = rt::zeroed!(crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>);
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<256>::local_ctor_13347(object);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_d5fe9(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>::cppgc_Allocate_AllocationHandle_ref_usize_e33b6(handle, size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>,
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<32>::local_new_53329(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_f5588(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>>::cppgc_Allocate_AllocationHandle_ref_usize_9986e(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>,
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<32>::local_new_72915(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_17de3(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>>::cppgc_Allocate_AllocationHandle_ref_usize_c07f4(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_61c4b(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>>::cppgc_Allocate_AllocationHandle_ref_usize_c07d2(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>,
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<64>::local_new_fcce5(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_a5ece(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>>::cppgc_Allocate_AllocationHandle_ref_usize_2ed1f(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_7ed39(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>::cppgc_Allocate_AllocationHandle_ref_usize_13fdc(handle, size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>,
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<64>::local_new_79a45(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_e958c(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536> {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>,
        >::cppgc_Allocate_AllocationHandle_ref_usize_49cb2(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>,
            rt::zeroed!(crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>),
        );
        MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>,
        >::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_53440(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::cppgc_Allocate_AllocationHandle_ref_usize_09893(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>,
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed::<8>::local_new_f1122(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_3e690(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8> {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>::cppgc_Allocate_AllocationHandle_ref_usize_b4456(handle, size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>,
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed::<8>::local_new_0cae5(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_6d8e6(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_6f474(handle, size_of::<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed;
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_f8fde(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_813b2(handle, size_of::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed;
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_25000(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_35445(handle, size_of::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
            crate::test_::unittests::heap::cppgc::visitor_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_1ac1e(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_8dc1d(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_d3c2f(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_27f0c(handle, size_of::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed;
        crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed::ctor(object);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_252eb(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_90d52(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed;
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_45acf(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_497df(handle, size_of::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
            crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_GCed_ptr_ref_AllocationHandle_ref_GCed_ptr_ref_288_3666f(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    ) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_497df(handle, size_of::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed;
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::marker_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_a77d3(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_830ac(handle, size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
            crate::test_::unittests::heap::cppgc::marker_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_9561c(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_d15a4(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8ba7c(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_34860(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::member_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_806ac(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_93ece(handle, size_of::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed,
            crate::test_::unittests::heap::cppgc::member_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_36ed7(handle: *mut AllocationHandle) -> *mut GCed {
        let memory = MakeGarbageCollectedTraitBase::<GCed>::cppgc_Allocate_AllocationHandle_ref_usize_a0852(
            handle,
            size_of::<GCed>(),
        );
        let object = rt::new_at(memory as *mut GCed, GCed::new());
        MakeGarbageCollectedTraitBase::<GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_4f1de(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_cdb42(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed;
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_3bc28(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_4e556(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
            crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_a6dd2(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::allocation_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_3680e(handle, size_of::<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::allocation_unittest::GCed;
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_dafd3(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_f4e0b(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed;
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::testing_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_daa6f(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::cppgc_Allocate_AllocationHandle_ref_usize_e0bf0(handle, size_of::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>());
        let object = memory as *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed;
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn cppgc_Call_Heap_ref_AllocationHandle_ref_Heap_ref_288_4278b(
        handle: *mut AllocationHandle,
        args: *mut Heap,
    ) -> *mut GCedExpectSweepingOnOwningThread {
        let memory = MakeGarbageCollectedTraitBase::<GCedExpectSweepingOnOwningThread>::cppgc_Allocate_AllocationHandle_ref_usize_83c24(handle, size_of::<GCedExpectSweepingOnOwningThread>());
        let object = rt::new_at(
            memory as *mut GCedExpectSweepingOnOwningThread,
            GCedExpectSweepingOnOwningThread::new(&raw const (*args).base_HeapBase.base_HeapHandle),
        );
        MakeGarbageCollectedTraitBase::<GCedExpectSweepingOnOwningThread>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedHolder<ConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_9e3d1(
        handle: *mut AllocationHandle,
    ) -> *mut GCedHolder<ConcurrentlyTraceable> {
        let memory = MakeGarbageCollectedTraitBase::<GCedHolder<ConcurrentlyTraceable>>::cppgc_Allocate_AllocationHandle_ref_usize_b1414(handle, size_of::<GCedHolder<ConcurrentlyTraceable>>());
        let object =
            rt::new_at(memory as *mut GCedHolder<ConcurrentlyTraceable>, GCedHolder::<ConcurrentlyTraceable>::new());
        MakeGarbageCollectedTraitBase::<GCedHolder<ConcurrentlyTraceable>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b5f16(
        handle: *mut AllocationHandle,
    ) -> *mut GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed> {
        let memory = MakeGarbageCollectedTraitBase::<
            GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
        >::cppgc_Allocate_AllocationHandle_ref_usize_29fd4(
            handle,
            size_of::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>>(),
        );
        let object = rt::new_at(
            memory as *mut GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
            GCedHolder::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::new(),
        );
        MakeGarbageCollectedTraitBase::<
            GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
        >::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedHolder<GCedWithCallback>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_0006f(
        handle: *mut AllocationHandle,
    ) -> *mut GCedHolder<GCedWithCallback> {
        let memory = MakeGarbageCollectedTraitBase::<GCedHolder<GCedWithCallback>>::cppgc_Allocate_AllocationHandle_ref_usize_eb1e3(handle, size_of::<GCedHolder<GCedWithCallback>>());
        let object = rt::new_at(memory as *mut GCedHolder<GCedWithCallback>, GCedHolder::<GCedWithCallback>::new());
        MakeGarbageCollectedTraitBase::<GCedHolder<GCedWithCallback>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_9d33a(handle: *mut AllocationHandle) -> *mut GCedHolder<Mixin> {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedHolder<Mixin>>::cppgc_Allocate_AllocationHandle_ref_usize_7da8b(
                handle,
                size_of::<GCedHolder<Mixin>>(),
            );
        let object = rt::new_at(memory as *mut GCedHolder<Mixin>, GCedHolder::<Mixin>::new());
        MakeGarbageCollectedTraitBase::<GCedHolder<Mixin>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_1dcbd(
        handle: *mut AllocationHandle,
    ) -> *mut GCedHolder<NotConcurrentlyTraceable> {
        let memory = MakeGarbageCollectedTraitBase::<GCedHolder<NotConcurrentlyTraceable>>::cppgc_Allocate_AllocationHandle_ref_usize_b8a63(handle, size_of::<GCedHolder<NotConcurrentlyTraceable>>());
        let object = rt::new_at(
            memory as *mut GCedHolder<NotConcurrentlyTraceable>,
            GCedHolder::<NotConcurrentlyTraceable>::new(),
        );
        MakeGarbageCollectedTraitBase::<GCedHolder<NotConcurrentlyTraceable>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedMixinApplication> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8c3e0(
        handle: *mut AllocationHandle,
    ) -> *mut GCedMixinApplication {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedMixinApplication>::cppgc_Allocate_AllocationHandle_ref_usize_d5d5f(
                handle,
                size_of::<GCedMixinApplication>(),
            );
        let object = rt::new_at(memory as *mut GCedMixinApplication, GCedMixinApplication::new());
        MakeGarbageCollectedTraitBase::<GCedMixinApplication>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_2aa9e(
        handle: *mut AllocationHandle,
        args: *mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda,
    ) -> *mut GCedWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCallback>::cppgc_Allocate_AllocationHandle_ref_usize_fd6f1(
            handle,
            size_of::<GCedWithCallback>(),
        );
        let object = memory as *mut GCedWithCallback;
        GCedWithCallback::ctor_Lambda(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithCallback>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_17058(
        handle: *mut AllocationHandle,
        args: *mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback,
        >::cppgc_Allocate_AllocationHandle_ref_usize_0e925(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::local_ctor_Lambda_Lambda_224_67830(
            object, *args,
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_a2800(
        handle: *mut AllocationHandle,
        args: *mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback,
        >::cppgc_Allocate_AllocationHandle_ref_usize_0e925(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::local_ctor_Lambda_Lambda_224_4889b(
            object, *args,
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_Lambda_GCed_ptr(
        handle: *mut AllocationHandle,
        args: *mut RegisterInConstructionObject_Lambda,
        args_3: *mut *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback,
        >::cppgc_Allocate_AllocationHandle_ref_usize_0e925(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::ctor_Lambda_GCed_ptr(
            object, *args, *args_3,
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_1c451(
        handle: *mut AllocationHandle,
        args: *mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda,
    ) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback,
        >::cppgc_Allocate_AllocationHandle_ref_usize_0e925(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback::local_ctor_Lambda_Lambda_224_7c43f(
            object, *args,
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_1e449(
        handle: *mut AllocationHandle,
        args: *mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback,
        >::cppgc_Allocate_AllocationHandle_ref_usize_d74ed(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback;
        crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback::ctor_Lambda(object, *args);
        MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback,
        >::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn Call_GCed_ptr_Lambda(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
        args_3: *mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda,
    ) -> *mut GCedWithCallbackAndChild {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithCallbackAndChild>::cppgc_Allocate_AllocationHandle_ref_usize_ca6d0(
                handle,
                size_of::<GCedWithCallbackAndChild>(),
            );
        let object = memory as *mut GCedWithCallbackAndChild;
        GCedWithCallbackAndChild::ctor_Lambda(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<GCedWithCallbackAndChild>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithComposite> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_e83ec(handle: *mut AllocationHandle) -> *mut GCedWithComposite {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithComposite>::cppgc_Allocate_AllocationHandle_ref_usize_b723c(
                handle,
                size_of::<GCedWithComposite>(),
            );
        let object = rt::new_at(memory as *mut GCedWithComposite, GCedWithComposite::new());
        MakeGarbageCollectedTraitBase::<GCedWithComposite>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_0b60a(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithCompositeWithVtable {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCompositeWithVtable>::cppgc_Allocate_AllocationHandle_ref_usize_b1b86(handle, size_of::<GCedWithCompositeWithVtable>());
        let object = rt::new_at(memory as *mut GCedWithCompositeWithVtable, GCedWithCompositeWithVtable::new());
        MakeGarbageCollectedTraitBase::<GCedWithCompositeWithVtable>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn Call_ec4f(
        handle: *mut AllocationHandle,
        args: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
    ) -> *mut GCedWithConstWeakMember {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithConstWeakMember>::cppgc_Allocate_AllocationHandle_ref_usize_09b45(
                handle,
                size_of::<GCedWithConstWeakMember>(),
            );
        let object = memory as *mut GCedWithConstWeakMember;
        GCedWithConstWeakMember::ctor(
            object,
            BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::to_GCedWithMembers_ptr(args),
        );
        MakeGarbageCollectedTraitBase::<GCedWithConstWeakMember>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8f87b(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithCustomWeakCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCustomWeakCallback>::cppgc_Allocate_AllocationHandle_ref_usize_078e0(handle, size_of::<GCedWithCustomWeakCallback>());
        let object = memory as *mut GCedWithCustomWeakCallback;
        MakeGarbageCollectedTraitBase::<GCedWithCustomWeakCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_d6e10(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
        >::cppgc_Allocate_AllocationHandle_ref_usize_d9381(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback;
        MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
        >::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithDestructor> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_714b7(handle: *mut AllocationHandle) -> *mut GCedWithDestructor {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithDestructor>::cppgc_Allocate_AllocationHandle_ref_usize_80729(
                handle,
                size_of::<GCedWithDestructor>(),
            );
        let object = rt::new_at(memory as *mut GCedWithDestructor, GCedWithDestructor::new(false));
        MakeGarbageCollectedTraitBase::<GCedWithDestructor>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_65bfe(handle: *mut AllocationHandle) -> *mut GCedWithFinalizer {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithFinalizer>::cppgc_Allocate_AllocationHandle_ref_usize_54389(
                handle,
                size_of::<GCedWithFinalizer>(),
            );
        let object = memory as *mut GCedWithFinalizer;
        _ = GCedWithFinalizer::new();
        MakeGarbageCollectedTraitBase::<GCedWithFinalizer>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_01f13(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallback>::cppgc_Allocate_AllocationHandle_ref_usize_7ba9a(handle, size_of::<GCedWithInConstructionCallback>());
        let object = memory as *mut GCedWithInConstructionCallback;
        GCedWithInConstructionCallback::local_ctor_Lambda_Lambda_200_d28af(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_e0012(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallback>::cppgc_Allocate_AllocationHandle_ref_usize_7ba9a(handle, size_of::<GCedWithInConstructionCallback>());
        let object = memory as *mut GCedWithInConstructionCallback;
        GCedWithInConstructionCallback::local_ctor_Lambda_Lambda_200_2164a(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_18970(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallback>::cppgc_Allocate_AllocationHandle_ref_usize_7ba9a(handle, size_of::<GCedWithInConstructionCallback>());
        let object = memory as *mut GCedWithInConstructionCallback;
        GCedWithInConstructionCallback::local_ctor_Lambda_Lambda_200_bdce8(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_07c32(
        handle: *mut AllocationHandle,
        args: *mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda,
    ) -> *mut GCedWithInConstructionCallbackWithMember {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallbackWithMember>::cppgc_Allocate_AllocationHandle_ref_usize_19ca1(handle, size_of::<GCedWithInConstructionCallbackWithMember>());
        let object = memory as *mut GCedWithInConstructionCallbackWithMember;
        GCedWithInConstructionCallbackWithMember::ctor_Lambda(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithInConstructionCallbackWithMember>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait_GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn Call_HeapHandle_ref_7e42(
        handle: *mut AllocationHandle,
        args: *mut HeapHandle,
        args_3: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray<SimpleGCed<131072>> {
        let memory =
            MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Large::cppgc_Allocate_AllocationHandle_ref_usize_73942(
                handle,
                size_of::<
                    crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray<SimpleGCed<131072>>,
                >(),
            );
        let object = memory
            as *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray<SimpleGCed<131072>>;
        crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray::<SimpleGCed<131072>>::ctor(
            object, args, args_3,
        );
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
    ) -> *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray<SimpleGCed<64>> {
        let memory =
            MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small::cppgc_Allocate_AllocationHandle_ref_usize_55519(
                handle,
                size_of::<crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray<SimpleGCed<64>>>(
                ),
            );
        let object = memory
            as *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray<SimpleGCed<64>>;
        crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray::<SimpleGCed<64>>::ctor(
            object, args, args_3,
        );
        MakeGarbageCollectedTraitBase_GCedWithInlinedArray_Small::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithInlinedArray> {
    #[inline]
    pub unsafe fn cppgc_Call_GCed_ptr_ref_AllocationHandle_ref_GCed_ptr_ref_288_f9639(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    ) -> *mut GCedWithInlinedArray {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithInlinedArray>::cppgc_Allocate_AllocationHandle_ref_usize_2a29a(
                handle,
                size_of::<GCedWithInlinedArray>(),
            );
        let object = memory as *mut GCedWithInlinedArray;
        GCedWithInlinedArray::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithInlinedArray>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMembers> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_1cb8a(handle: *mut AllocationHandle) -> *mut GCedWithMembers {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMembers>::cppgc_Allocate_AllocationHandle_ref_usize_0a945(
            handle,
            size_of::<GCedWithMembers>(),
        );
        let object = memory as *mut GCedWithMembers;
        GCedWithMembers::ctor(object);
        MakeGarbageCollectedTraitBase::<GCedWithMembers>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_d688(
        handle: *mut AllocationHandle,
        args: *mut *mut GCedWithMembers,
        args_3: *mut *mut GCedWithMembers,
    ) -> *mut GCedWithMembers {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMembers>::cppgc_Allocate_AllocationHandle_ref_usize_0a945(
            handle,
            size_of::<GCedWithMembers>(),
        );
        let object = memory as *mut GCedWithMembers;
        GCedWithMembers::ctor_GCedWithMembers_ptr(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<GCedWithMembers>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_mutrtcvoid_5494(
        handle: *mut AllocationHandle,
        args: *mut *mut rt::c_void,
        args_3: *mut *mut GCedWithMembers,
    ) -> *mut GCedWithMembers {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMembers>::cppgc_Allocate_AllocationHandle_ref_usize_0a945(
            handle,
            size_of::<GCedWithMembers>(),
        );
        let object = memory as *mut GCedWithMembers;
        GCedWithMembers::ctor_GCedWithMembers_ptr(object, std::ptr::null_mut::<GCedWithMembers>(), *args_3);
        MakeGarbageCollectedTraitBase::<GCedWithMembers>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_dc4f5(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin,
        >::cppgc_Allocate_AllocationHandle_ref_usize_13c73(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin,
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c849b(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin,
        >::cppgc_Allocate_AllocationHandle_ref_usize_86aea(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin,
            crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_a3500(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin,
        >::cppgc_Allocate_AllocationHandle_ref_usize_fc1b9(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin,
            crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8dff4(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin,
        >::cppgc_Allocate_AllocationHandle_ref_usize_f0cce(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin,
            crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMixin> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_f02ba(handle: *mut AllocationHandle) -> *mut GCedWithMixin {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixin>::cppgc_Allocate_AllocationHandle_ref_usize_93948(
            handle,
            size_of::<GCedWithMixin>(),
        );
        let object = rt::new_at(memory as *mut GCedWithMixin, GCedWithMixin::new());
        MakeGarbageCollectedTraitBase::<GCedWithMixin>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_19db2(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin,
        >::cppgc_Allocate_AllocationHandle_ref_usize_3d2a0(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin>(),
        );
        let object = memory as *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin;
        crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin::ctor(object);
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMixinWithInConstructionCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_bc2b5(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithMixinWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixinWithInConstructionCallback>::cppgc_Allocate_AllocationHandle_ref_usize_d1b97(handle, size_of::<GCedWithMixinWithInConstructionCallback>());
        let object = memory as *mut GCedWithMixinWithInConstructionCallback;
        GCedWithMixinWithInConstructionCallback::local_ctor_Lambda_Lambda_218_cf279(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithMixinWithInConstructionCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_6852f(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithMixinWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixinWithInConstructionCallback>::cppgc_Allocate_AllocationHandle_ref_usize_d1b97(handle, size_of::<GCedWithMixinWithInConstructionCallback>());
        let object = memory as *mut GCedWithMixinWithInConstructionCallback;
        GCedWithMixinWithInConstructionCallback::local_ctor_Lambda_Lambda_218_1bba9(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithMixinWithInConstructionCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_dc893(
        handle: *mut AllocationHandle,
        args: *mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda,
    ) -> *mut GCedWithMixinWithInConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixinWithInConstructionCallback>::cppgc_Allocate_AllocationHandle_ref_usize_d1b97(handle, size_of::<GCedWithMixinWithInConstructionCallback>());
        let object = memory as *mut GCedWithMixinWithInConstructionCallback;
        GCedWithMixinWithInConstructionCallback::local_ctor_Lambda_Lambda_218_64729(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithMixinWithInConstructionCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMixinWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_6019b(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithMixinWithPostConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixinWithPostConstructionCallback>::cppgc_Allocate_AllocationHandle_ref_usize_d24d4(handle, size_of::<GCedWithMixinWithPostConstructionCallback>());
        let object = rt::new_at(
            memory as *mut GCedWithMixinWithPostConstructionCallback,
            GCedWithMixinWithPostConstructionCallback::new(),
        );
        MakeGarbageCollectedTraitBase::<GCedWithMixinWithPostConstructionCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMixins> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_61fb6(handle: *mut AllocationHandle) -> *mut GCedWithMixins {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMixins>::cppgc_Allocate_AllocationHandle_ref_usize_a6445(
            handle,
            size_of::<GCedWithMixins>(),
        );
        let object = memory as *mut GCedWithMixins;
        GCedWithMixins::ctor(object);
        MakeGarbageCollectedTraitBase::<GCedWithMixins>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMultipleComposite> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8010a(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithMultipleComposite {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithMultipleComposite>::cppgc_Allocate_AllocationHandle_ref_usize_2acc5(
                handle,
                size_of::<GCedWithMultipleComposite>(),
            );
        let object = rt::new_at(memory as *mut GCedWithMultipleComposite, GCedWithMultipleComposite::new());
        MakeGarbageCollectedTraitBase::<GCedWithMultipleComposite>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn Call_usize(
        handle: *mut AllocationHandle,
        args: *mut usize,
    ) -> *mut GCedWithMultipleCompositeUninitializedVtable {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::cppgc_Allocate_AllocationHandle_ref_usize_8277e(handle, size_of::<GCedWithMultipleCompositeUninitializedVtable>());
        let object = memory as *mut GCedWithMultipleCompositeUninitializedVtable;
        GCedWithMultipleCompositeUninitializedVtable::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMultipleMember<CompressedPointer>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_00713(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithMultipleMember<CompressedPointer> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMultipleMember<CompressedPointer>>::cppgc_Allocate_AllocationHandle_ref_usize_f756f(handle, size_of::<GCedWithMultipleMember<CompressedPointer>>());
        let object = rt::new_at(
            memory as *mut GCedWithMultipleMember<CompressedPointer>,
            GCedWithMultipleMember::<CompressedPointer>::new(),
        );
        MakeGarbageCollectedTraitBase::<GCedWithMultipleMember<CompressedPointer>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8cba7(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithMultipleMember<RawPointer> {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithMultipleMember<RawPointer>>::cppgc_Allocate_AllocationHandle_ref_usize_bcc6c(handle, size_of::<GCedWithMultipleMember<RawPointer>>());
        let object = memory as *mut GCedWithMultipleMember<RawPointer>;
        GCedWithMultipleMember::<RawPointer>::ctor(object);
        MakeGarbageCollectedTraitBase::<GCedWithMultipleMember<RawPointer>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_6fab5(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithPostConstructionCallback {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithPostConstructionCallback>::cppgc_Allocate_AllocationHandle_ref_usize_0eb8e(handle, size_of::<GCedWithPostConstructionCallback>());
        let object =
            rt::new_at(memory as *mut GCedWithPostConstructionCallback, GCedWithPostConstructionCallback::new());
        MakeGarbageCollectedTraitBase::<GCedWithPostConstructionCallback>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<HeapAllocatedArray> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_afeb2(handle: *mut AllocationHandle) -> *mut HeapAllocatedArray {
        let memory =
            MakeGarbageCollectedTraitBase::<HeapAllocatedArray>::cppgc_Allocate_AllocationHandle_ref_usize_45b26(
                handle,
                size_of::<HeapAllocatedArray>(),
            );
        let object = memory as *mut HeapAllocatedArray;
        HeapAllocatedArray::ctor(object);
        MakeGarbageCollectedTraitBase::<HeapAllocatedArray>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Holder_GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b3d1a(
        handle: *mut AllocationHandle,
    ) -> *mut Holder_GCedWithCallbackAndChild {
        let memory = MakeGarbageCollectedTraitBase::<Holder_GCedWithCallbackAndChild>::cppgc_Allocate_AllocationHandle_ref_usize_a7d32(handle, size_of::<Holder_GCedWithCallbackAndChild>());
        let object = rt::new_at(memory as *mut Holder_GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild::new());
        MakeGarbageCollectedTraitBase::<Holder_GCedWithCallbackAndChild>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<Holder> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_67e1d(handle: *mut AllocationHandle) -> *mut Holder {
        let memory = MakeGarbageCollectedTraitBase::<Holder>::cppgc_Allocate_AllocationHandle_ref_usize_65f65(
            handle,
            size_of::<Holder>(),
        );
        let object = rt::new_at(memory as *mut Holder, Holder::new());
        MakeGarbageCollectedTraitBase::<Holder>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_87f8e(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder {
        let memory = MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>::cppgc_Allocate_AllocationHandle_ref_usize_25b28(handle, size_of::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>());
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder,
            crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<KeyWithCallback> {
    #[inline]
    pub unsafe fn cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_6e908(
        handle: *mut AllocationHandle,
        args: *mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda,
    ) -> *mut KeyWithCallback {
        let memory = MakeGarbageCollectedTraitBase::<KeyWithCallback>::cppgc_Allocate_AllocationHandle_ref_usize_b8ab9(
            handle,
            size_of::<KeyWithCallback>(),
        );
        let object = memory as *mut KeyWithCallback;
        KeyWithCallback::ctor_Lambda(object, *args);
        MakeGarbageCollectedTraitBase::<KeyWithCallback>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<LargeDoubleWordAligned> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_feb2b(
        handle: *mut AllocationHandle,
    ) -> *mut LargeDoubleWordAligned {
        let memory =
            MakeGarbageCollectedTraitBase::<LargeDoubleWordAligned>::cppgc_Allocate_AllocationHandle_ref_usize_ffdd7(
                handle,
                size_of::<LargeDoubleWordAligned>(),
            );
        let object = memory as *mut LargeDoubleWordAligned;
        *object = rt::zeroed!(LargeDoubleWordAligned);
        LargeDoubleWordAligned::ctor(object);
        MakeGarbageCollectedTraitBase::<LargeDoubleWordAligned>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_a3751(
        handle: *mut AllocationHandle,
    ) -> *mut LargeObjectCheckingPayloadForZeroMemory {
        let memory = MakeGarbageCollectedTraitBase::<LargeObjectCheckingPayloadForZeroMemory>::cppgc_Allocate_AllocationHandle_ref_usize_51f82(handle, size_of::<LargeObjectCheckingPayloadForZeroMemory>());
        let object = memory as *mut LargeObjectCheckingPayloadForZeroMemory;
        LargeObjectCheckingPayloadForZeroMemory::ctor(object);
        MakeGarbageCollectedTraitBase::<LargeObjectCheckingPayloadForZeroMemory>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<LargeObjectGCDuringCtor> {
    #[inline]
    pub unsafe fn Call_Heap_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::include::cppgc::heap::Heap,
    ) -> *mut LargeObjectGCDuringCtor {
        let memory =
            MakeGarbageCollectedTraitBase::<LargeObjectGCDuringCtor>::cppgc_Allocate_AllocationHandle_ref_usize_a1c2a(
                handle,
                size_of::<LargeObjectGCDuringCtor>(),
            );
        let object = memory as *mut LargeObjectGCDuringCtor;
        LargeObjectGCDuringCtor::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<LargeObjectGCDuringCtor>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<LargeSampledObject> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_d1113(handle: *mut AllocationHandle) -> *mut LargeSampledObject {
        let memory =
            MakeGarbageCollectedTraitBase::<LargeSampledObject>::cppgc_Allocate_AllocationHandle_ref_usize_bbee4(
                handle,
                size_of::<LargeSampledObject>(),
            );
        let object = rt::new_at(memory as *mut LargeSampledObject, rt::zeroed!(LargeSampledObject));
        MakeGarbageCollectedTraitBase::<LargeSampledObject>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<LinkedNode> {
    #[inline]
    pub unsafe fn cppgc_Call_LinkedNode_ptr_AllocationHandle_ref_LinkedNode_ptr_ref_288_0621e(
        handle: *mut AllocationHandle,
        args: *mut *mut LinkedNode,
    ) -> *mut LinkedNode {
        let memory = MakeGarbageCollectedTraitBase::<LinkedNode>::cppgc_Allocate_AllocationHandle_ref_usize_8f3ca(
            handle,
            size_of::<LinkedNode>(),
        );
        let object = memory as *mut LinkedNode;
        LinkedNode::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<LinkedNode>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_mutrtcvoid(handle: *mut AllocationHandle, args: *mut *mut rt::c_void) -> *mut LinkedNode {
        let memory = MakeGarbageCollectedTraitBase::<LinkedNode>::cppgc_Allocate_AllocationHandle_ref_usize_8f3ca(
            handle,
            size_of::<LinkedNode>(),
        );
        let object = memory as *mut LinkedNode;
        LinkedNode::ctor(object, std::ptr::null_mut::<LinkedNode>());
        MakeGarbageCollectedTraitBase::<LinkedNode>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<MixinInstanceWithoutTrace> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_60e70(
        handle: *mut AllocationHandle,
    ) -> *mut MixinInstanceWithoutTrace {
        let memory =
            MakeGarbageCollectedTraitBase::<MixinInstanceWithoutTrace>::cppgc_Allocate_AllocationHandle_ref_usize_5b131(
                handle,
                size_of::<MixinInstanceWithoutTrace>(),
            );
        let object = rt::new_at(memory as *mut MixinInstanceWithoutTrace, MixinInstanceWithoutTrace::new());
        MakeGarbageCollectedTraitBase::<MixinInstanceWithoutTrace>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn cppgc_Call_LinkedNode_ptr_AllocationHandle_ref_LinkedNode_ptr_ref_288_e86cd(
        handle: *mut AllocationHandle,
        args: *mut *mut LinkedNode,
    ) -> *mut MutatingPrefinalizer {
        let memory =
            MakeGarbageCollectedTraitBase::<MutatingPrefinalizer>::cppgc_Allocate_AllocationHandle_ref_usize_aa28e(
                handle,
                size_of::<MutatingPrefinalizer>(),
            );
        let object = memory as *mut MutatingPrefinalizer;
        MutatingPrefinalizer::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<MutatingPrefinalizer>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<NestedInConstructionWithYoungRef_0> {
    #[inline]
    pub unsafe fn Call_MinorGCTest_ref_usize_usize_ref(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest,
        args_3: *mut usize,
        args_4: *mut usize,
    ) -> *mut NestedInConstructionWithYoungRef_0 {
        let memory = MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef_0>::cppgc_Allocate_AllocationHandle_ref_usize_d6542(handle, size_of::<NestedInConstructionWithYoungRef_0>());
        let object = memory as *mut NestedInConstructionWithYoungRef_0;
        NestedInConstructionWithYoungRef_0::ctor_usize(object, args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef_0>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }

    #[inline]
    pub unsafe fn Call_0232(
        handle: *mut AllocationHandle,
        args: *mut MinorGCTest_RevisitNestedInConstructionObjects_Test,
        args_3: *mut i32,
    ) -> *mut NestedInConstructionWithYoungRef_0 {
        let memory = MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef_0>::cppgc_Allocate_AllocationHandle_ref_usize_d6542(handle, size_of::<NestedInConstructionWithYoungRef_0>());
        let object = memory as *mut NestedInConstructionWithYoungRef_0;
        NestedInConstructionWithYoungRef_0::ctor(object, args as *mut MinorGCTest, *args_3 as usize);
        MakeGarbageCollectedTraitBase::<NestedInConstructionWithYoungRef_0>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<NoName> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c5cdb(handle: *mut AllocationHandle) -> *mut NoName {
        let memory = MakeGarbageCollectedTraitBase::<NoName>::cppgc_Allocate_AllocationHandle_ref_usize_1e164(
            handle,
            size_of::<NoName>(),
        );
        let object = rt::new_at(memory as *mut NoName, NoName::new());
        MakeGarbageCollectedTraitBase::<NoName>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<NonFinalizable<131072>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_d548b(
        handle: *mut AllocationHandle,
    ) -> *mut NonFinalizable<131072> {
        let memory =
            MakeGarbageCollectedTraitBase::<NonFinalizable<131072>>::cppgc_Allocate_AllocationHandle_ref_usize_ba078(
                handle,
                size_of::<NonFinalizable<131072>>(),
            );
        let object = memory as *mut NonFinalizable<131072>;
        *object = rt::zeroed!(NonFinalizable<131072>);
        NonFinalizable::<131072>::ctor(object);
        MakeGarbageCollectedTraitBase::<NonFinalizable<131072>>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<NonFinalizable<32>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_3fcba(handle: *mut AllocationHandle) -> *mut NonFinalizable<32> {
        let memory =
            MakeGarbageCollectedTraitBase::<NonFinalizable<32>>::cppgc_Allocate_AllocationHandle_ref_usize_45032(
                handle,
                size_of::<NonFinalizable<32>>(),
            );
        let object = rt::new_at(memory as *mut NonFinalizable<32>, NonFinalizable::<32>::new());
        MakeGarbageCollectedTraitBase::<NonFinalizable<32>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<NonTraceableGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_2e072(handle: *mut AllocationHandle) -> *mut NonTraceableGCed {
        let memory = MakeGarbageCollectedTraitBase::<NonTraceableGCed>::cppgc_Allocate_AllocationHandle_ref_usize_853c9(
            handle,
            size_of::<NonTraceableGCed>(),
        );
        let object = rt::new_at(memory as *mut NonTraceableGCed, NonTraceableGCed::new());
        MakeGarbageCollectedTraitBase::<NonTraceableGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<NotCompactableGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_49221(handle: *mut AllocationHandle) -> *mut NotCompactableGCed {
        let memory =
            MakeGarbageCollectedTraitBase::<NotCompactableGCed>::cppgc_Allocate_AllocationHandle_ref_usize_e91e4(
                handle,
                size_of::<NotCompactableGCed>(),
            );
        let object = memory as *mut NotCompactableGCed;
        MakeGarbageCollectedTraitBase::<NotCompactableGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_74ae7(
        handle: *mut AllocationHandle,
    ) -> *mut NotConcurrentlyTraceable {
        let memory =
            MakeGarbageCollectedTraitBase::<NotConcurrentlyTraceable>::cppgc_Allocate_AllocationHandle_ref_usize_eae07(
                handle,
                size_of::<NotConcurrentlyTraceable>(),
            );
        let object = memory as *mut NotConcurrentlyTraceable;
        MakeGarbageCollectedTraitBase::<NotConcurrentlyTraceable>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_6c3c8(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut ObjectWithEphemeronPair {
        let memory =
            MakeGarbageCollectedTraitBase::<ObjectWithEphemeronPair>::cppgc_Allocate_AllocationHandle_ref_usize_006fb(
                handle,
                size_of::<ObjectWithEphemeronPair>(),
            );
        let object = memory as *mut ObjectWithEphemeronPair;
        ObjectWithEphemeronPair::ctor(object, args);
        MakeGarbageCollectedTraitBase::<ObjectWithEphemeronPair>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<OtherNoName> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_5e1d8(handle: *mut AllocationHandle) -> *mut OtherNoName {
        let memory = MakeGarbageCollectedTraitBase::<OtherNoName>::cppgc_Allocate_AllocationHandle_ref_usize_ed091(
            handle,
            size_of::<OtherNoName>(),
        );
        let object = rt::new_at(memory as *mut OtherNoName, OtherNoName::new());
        MakeGarbageCollectedTraitBase::<OtherNoName>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<ParentWithMixinPointer> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_45e4f(
        handle: *mut AllocationHandle,
    ) -> *mut ParentWithMixinPointer {
        let memory =
            MakeGarbageCollectedTraitBase::<ParentWithMixinPointer>::cppgc_Allocate_AllocationHandle_ref_usize_243e9(
                handle,
                size_of::<ParentWithMixinPointer>(),
            );
        let object = rt::new_at(memory as *mut ParentWithMixinPointer, ParentWithMixinPointer::new());
        MakeGarbageCollectedTraitBase::<ParentWithMixinPointer>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<PointsBack> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8452d(handle: *mut AllocationHandle) -> *mut PointsBack {
        let memory = MakeGarbageCollectedTraitBase::<PointsBack>::cppgc_Allocate_AllocationHandle_ref_usize_fb417(
            handle,
            size_of::<PointsBack>(),
        );
        let object = rt::new_at(memory as *mut PointsBack, PointsBack::new());
        MakeGarbageCollectedTraitBase::<PointsBack>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<RegularGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_bb244(handle: *mut AllocationHandle) -> *mut RegularGCed {
        let memory = MakeGarbageCollectedTraitBase::<RegularGCed>::cppgc_Allocate_AllocationHandle_ref_usize_0e088(
            handle,
            size_of::<RegularGCed>(),
        );
        let object = memory as *mut RegularGCed;
        MakeGarbageCollectedTraitBase::<RegularGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SampledObject> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_cbe25(handle: *mut AllocationHandle) -> *mut SampledObject {
        let memory = MakeGarbageCollectedTraitBase::<SampledObject>::cppgc_Allocate_AllocationHandle_ref_usize_f2e25(
            handle,
            size_of::<SampledObject>(),
        );
        let object = rt::new_at(memory as *mut SampledObject, rt::zeroed!(SampledObject));
        MakeGarbageCollectedTraitBase::<SampledObject>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b43c5(handle: *mut AllocationHandle) -> *mut SimpleGCed<131072> {
        let memory =
            MakeGarbageCollectedTraitBase::<SimpleGCed<131072>>::cppgc_Allocate_AllocationHandle_ref_usize_090ed(
                handle,
                size_of::<SimpleGCed<131072>>(),
            );
        let object = memory as *mut SimpleGCed<131072>;
        *object = rt::zeroed!(SimpleGCed<131072>);
        SimpleGCed::<131072>::ctor(object);
        MakeGarbageCollectedTraitBase::<SimpleGCed<131072>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SimpleGCed<16>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_4f5f3(handle: *mut AllocationHandle) -> *mut SimpleGCed<16> {
        let memory = MakeGarbageCollectedTraitBase::<SimpleGCed<16>>::cppgc_Allocate_AllocationHandle_ref_usize_5f31c(
            handle,
            size_of::<SimpleGCed<16>>(),
        );
        let object = rt::new_at(memory as *mut SimpleGCed<16>, SimpleGCed::<16>::local_new_bc1c0());
        MakeGarbageCollectedTraitBase::<SimpleGCed<16>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_5b481(handle: *mut AllocationHandle) -> *mut SimpleGCed<64> {
        let memory = MakeGarbageCollectedTraitBase::<SimpleGCed<64>>::cppgc_Allocate_AllocationHandle_ref_usize_9bce4(
            handle,
            size_of::<SimpleGCed<64>>(),
        );
        let object = rt::new_at(memory as *mut SimpleGCed<64>, SimpleGCed::<64>::local_new_729e0());
        MakeGarbageCollectedTraitBase::<SimpleGCed<64>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_0f6f1(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut SimpleGCed<64> {
        let size_to_allocate: usize = size_of::<SimpleGCed<64>>().wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<SimpleGCed<64>>::cppgc_Allocate_AllocationHandle_ref_usize_9bce4(
            handle,
            size_to_allocate,
        );
        let object = rt::new_at(memory as *mut SimpleGCed<64>, SimpleGCed::<64>::local_new_729e0());
        MakeGarbageCollectedTraitBase::<SimpleGCed<64>>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SimpleObject> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_eefda(handle: *mut AllocationHandle) -> *mut SimpleObject {
        let memory = MakeGarbageCollectedTraitBase::<SimpleObject>::cppgc_Allocate_AllocationHandle_ref_usize_9d5a0(
            handle,
            size_of::<SimpleObject>(),
        );
        let object = memory as *mut SimpleObject;
        MakeGarbageCollectedTraitBase::<SimpleObject>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SubClass> {
    #[inline]
    pub unsafe fn Call_0048(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
        args_3: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
    ) -> *mut SubClass {
        let memory = MakeGarbageCollectedTraitBase::<SubClass>::cppgc_Allocate_AllocationHandle_ref_usize_fd1a3(
            handle,
            size_of::<SubClass>(),
        );
        let object = memory as *mut SubClass;
        SubClass::ctor(object, args, BasicPersistent::<PointsBack, StrongPersistentPolicy>::to_PointsBack_ptr(args_3));
        MakeGarbageCollectedTraitBase::<SubClass>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SubData> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_d3901(handle: *mut AllocationHandle) -> *mut SubData {
        let memory = MakeGarbageCollectedTraitBase::<SubData>::cppgc_Allocate_AllocationHandle_ref_usize_11013(
            handle,
            size_of::<SubData>(),
        );
        let object = memory as *mut SubData;
        _ = SubData::new();
        MakeGarbageCollectedTraitBase::<SubData>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<SuperClass> {
    #[inline]
    pub unsafe fn Call_32dd(
        handle: *mut AllocationHandle,
        args: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
    ) -> *mut SuperClass {
        let memory = MakeGarbageCollectedTraitBase::<SuperClass>::cppgc_Allocate_AllocationHandle_ref_usize_6fdfa(
            handle,
            size_of::<SuperClass>(),
        );
        let object = memory as *mut SuperClass;
        SuperClass::ctor(object, BasicPersistent::<PointsBack, StrongPersistentPolicy>::to_PointsBack_ptr(args));
        MakeGarbageCollectedTraitBase::<SuperClass>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<TraceCounter> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b1ffe(handle: *mut AllocationHandle) -> *mut TraceCounter {
        let memory = MakeGarbageCollectedTraitBase::<TraceCounter>::cppgc_Allocate_AllocationHandle_ref_usize_bbbe4(
            handle,
            size_of::<TraceCounter>(),
        );
        let object = rt::new_at(memory as *mut TraceCounter, TraceCounter::new());
        MakeGarbageCollectedTraitBase::<TraceCounter>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<TraceableGCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_7cfb8(handle: *mut AllocationHandle) -> *mut TraceableGCed {
        let memory = MakeGarbageCollectedTraitBase::<TraceableGCed>::cppgc_Allocate_AllocationHandle_ref_usize_2715c(
            handle,
            size_of::<TraceableGCed>(),
        );
        let object = rt::new_at(memory as *mut TraceableGCed, TraceableGCed::new());
        MakeGarbageCollectedTraitBase::<TraceableGCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<WeakTableBacking> {
    #[inline]
    pub unsafe fn Call_GCed_ptr(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    ) -> *mut WeakTableBacking {
        let memory = MakeGarbageCollectedTraitBase::<WeakTableBacking>::cppgc_Allocate_AllocationHandle_ref_usize_9168e(
            handle,
            size_of::<WeakTableBacking>(),
        );
        let object = memory as *mut WeakTableBacking;
        WeakTableBacking::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<WeakTableBacking>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<WeakTableHolder> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_ef32a(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut WeakTableHolder {
        let memory = MakeGarbageCollectedTraitBase::<WeakTableHolder>::cppgc_Allocate_AllocationHandle_ref_usize_33929(
            handle,
            size_of::<WeakTableHolder>(),
        );
        let object = memory as *mut WeakTableHolder;
        WeakTableHolder::ctor(object, args);
        MakeGarbageCollectedTraitBase::<WeakTableHolder>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedInherited> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c7047(handle: *mut AllocationHandle) -> *mut GCedInherited {
        let memory = MakeGarbageCollectedTraitBase::<GCedInherited>::cppgc_Allocate_AllocationHandle_ref_usize_b258d(
            handle,
            size_of::<GCedInherited>(),
        );
        let object = memory as *mut GCedInherited;
        GCedInherited::ctor(object);
        MakeGarbageCollectedTraitBase::<GCedInherited>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<ConsoleImpl> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_3025e(handle: *mut AllocationHandle) -> *mut ConsoleImpl {
        let memory = MakeGarbageCollectedTraitBase::<ConsoleImpl>::cppgc_Allocate_AllocationHandle_ref_usize_8126d(
            handle,
            size_of::<ConsoleImpl>(),
        );
        let object = rt::new_at(memory as *mut ConsoleImpl, ConsoleImpl::new());
        MakeGarbageCollectedTraitBase::<ConsoleImpl>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<BaseWithoutName> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_e3503(handle: *mut AllocationHandle) -> *mut BaseWithoutName {
        let memory = MakeGarbageCollectedTraitBase::<BaseWithoutName>::cppgc_Allocate_AllocationHandle_ref_usize_71b5c(
            handle,
            size_of::<BaseWithoutName>(),
        );
        let object = rt::new_at(memory as *mut BaseWithoutName, BaseWithoutName::new());
        MakeGarbageCollectedTraitBase::<BaseWithoutName>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<ExternalData> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_77409(handle: *mut AllocationHandle) -> *mut ExternalData {
        let memory = MakeGarbageCollectedTraitBase::<ExternalData>::cppgc_Allocate_AllocationHandle_ref_usize_3bfed(
            handle,
            size_of::<ExternalData>(),
        );
        let object = memory as *mut ExternalData;
        MakeGarbageCollectedTraitBase::<ExternalData>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<ExternalDataWithJSRef> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_403ee(
        handle: *mut AllocationHandle,
    ) -> *mut ExternalDataWithJSRef {
        let memory =
            MakeGarbageCollectedTraitBase::<ExternalDataWithJSRef>::cppgc_Allocate_AllocationHandle_ref_usize_39733(
                handle,
                size_of::<ExternalDataWithJSRef>(),
            );
        let object = rt::new_at(memory as *mut ExternalDataWithJSRef, ExternalDataWithJSRef::new());
        MakeGarbageCollectedTraitBase::<ExternalDataWithJSRef>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b0411(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_8832f(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
            rt::zeroed!(crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b3068(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_47f3a(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_af2b9(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithCppHeapExternalJSRef {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithCppHeapExternalJSRef>::cppgc_Allocate_AllocationHandle_ref_usize_0aba7(handle, size_of::<GCedWithCppHeapExternalJSRef>());
        let object = rt::new_at(memory as *mut GCedWithCppHeapExternalJSRef, GCedWithCppHeapExternalJSRef::new());
        MakeGarbageCollectedTraitBase::<GCedWithCppHeapExternalJSRef>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_18ea0(handle: *mut AllocationHandle) -> *mut GCedWithDynamicName {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithDynamicName>::cppgc_Allocate_AllocationHandle_ref_usize_71f86(
                handle,
                size_of::<GCedWithDynamicName>(),
            );
        let object = rt::new_at(memory as *mut GCedWithDynamicName, GCedWithDynamicName::new());
        MakeGarbageCollectedTraitBase::<GCedWithDynamicName>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithHeapRef> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_e17b0(handle: *mut AllocationHandle) -> *mut GCedWithHeapRef {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithHeapRef>::cppgc_Allocate_AllocationHandle_ref_usize_4211d(
            handle,
            size_of::<GCedWithHeapRef>(),
        );
        let object = rt::new_at(memory as *mut GCedWithHeapRef, GCedWithHeapRef::new());
        MakeGarbageCollectedTraitBase::<GCedWithHeapRef>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithJSRef> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_a0834(handle: *mut AllocationHandle) -> *mut GCedWithJSRef {
        let memory = MakeGarbageCollectedTraitBase::<GCedWithJSRef>::cppgc_Allocate_AllocationHandle_ref_usize_683bd(
            handle,
            size_of::<GCedWithJSRef>(),
        );
        let object = rt::new_at(memory as *mut GCedWithJSRef, GCedWithJSRef::new());
        MakeGarbageCollectedTraitBase::<GCedWithJSRef>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithTracedReference> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_c6b5b(
        handle: *mut AllocationHandle,
    ) -> *mut GCedWithTracedReference {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithTracedReference>::cppgc_Allocate_AllocationHandle_ref_usize_b896f(
                handle,
                size_of::<GCedWithTracedReference>(),
            );
        let object = rt::new_at(memory as *mut GCedWithTracedReference, GCedWithTracedReference::new());
        MakeGarbageCollectedTraitBase::<GCedWithTracedReference>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<InConstructionObjectReferringToGlobalHandle> {
    #[inline]
    pub unsafe fn cppgc_Call_Heap_ptr_Local_Object_ref_AllocationHandle_ref_Heap_ptr_ref_Local_Object__1c824(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::src::heap::heap::Heap,
        args_3: *mut Local<Object>,
    ) -> *mut InConstructionObjectReferringToGlobalHandle {
        let memory = MakeGarbageCollectedTraitBase::<InConstructionObjectReferringToGlobalHandle>::cppgc_Allocate_AllocationHandle_ref_usize_faa37(handle, size_of::<InConstructionObjectReferringToGlobalHandle>());
        let object = memory as *mut InConstructionObjectReferringToGlobalHandle;
        InConstructionObjectReferringToGlobalHandle::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<InConstructionObjectReferringToGlobalHandle>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn cppgc_Call_Heap_ptr_Local_Object_ref_AllocationHandle_ref_Heap_ptr_ref_Local_Object__132e6(
        handle: *mut AllocationHandle,
        args: *mut *mut crate::src::heap::heap::Heap,
        args_3: *mut Local<Object>,
    ) -> *mut ResetReferenceInDestructorObject {
        let memory = MakeGarbageCollectedTraitBase::<ResetReferenceInDestructorObject>::cppgc_Allocate_AllocationHandle_ref_usize_5452a(handle, size_of::<ResetReferenceInDestructorObject>());
        let object = memory as *mut ResetReferenceInDestructorObject;
        ResetReferenceInDestructorObject::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<ResetReferenceInDestructorObject>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_Local_Object(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local<Object>,
    ) -> *mut ResettingPreFinalizer {
        let memory =
            MakeGarbageCollectedTraitBase::<ResettingPreFinalizer>::cppgc_Allocate_AllocationHandle_ref_usize_a2186(
                handle,
                size_of::<ResettingPreFinalizer>(),
            );
        let object = memory as *mut ResettingPreFinalizer;
        ResettingPreFinalizer::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<ResettingPreFinalizer>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_90e9d(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable,
        >::cppgc_Allocate_AllocationHandle_ref_usize_8a4fd(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable,
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_13c7f(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable {
        let size_to_allocate: usize =
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable>()
                .wrapping_add(additional_bytes.value as usize);
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable,
        >::cppgc_Allocate_AllocationHandle_ref_usize_8a4fd(handle, size_to_allocate);
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable,
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable::new(),
        );
        MakeGarbageCollectedTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<Wrappable> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_2ad5c(handle: *mut AllocationHandle) -> *mut Wrappable {
        let memory = MakeGarbageCollectedTraitBase::<Wrappable>::cppgc_Allocate_AllocationHandle_ref_usize_cd7fb(
            handle,
            size_of::<Wrappable>(),
        );
        let object = rt::new_at(memory as *mut Wrappable, Wrappable::new());
        MakeGarbageCollectedTraitBase::<Wrappable>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_Isolate_ptr_Local_Object_ref(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local<Object>,
    ) -> *mut Wrappable {
        let memory = MakeGarbageCollectedTraitBase::<Wrappable>::cppgc_Allocate_AllocationHandle_ref_usize_cd7fb(
            handle,
            size_of::<Wrappable>(),
        );
        let object = memory as *mut Wrappable;
        Wrappable::ctor_Isolate_ptr(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<Wrappable>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_Wrappable_ref(handle: *mut AllocationHandle, args: *mut Wrappable) -> *mut Wrappable {
        let memory = MakeGarbageCollectedTraitBase::<Wrappable>::cppgc_Allocate_AllocationHandle_ref_usize_cd7fb(
            handle,
            size_of::<Wrappable>(),
        );
        let object = memory as *mut Wrappable;
        Wrappable::local_ctor_Wrappable_ref_4db84(object, args);
        MakeGarbageCollectedTraitBase::<Wrappable>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }

    #[inline]
    pub unsafe fn Call_Wrappable(handle: *mut AllocationHandle, args: *mut Wrappable) -> *mut Wrappable {
        let memory = MakeGarbageCollectedTraitBase::<Wrappable>::cppgc_Allocate_AllocationHandle_ref_usize_cd7fb(
            handle,
            size_of::<Wrappable>(),
        );
        let object = memory as *mut Wrappable;
        Wrappable::local_ctor_Wrappable_ref_43e7b(object, args);
        MakeGarbageCollectedTraitBase::<Wrappable>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<WrappedContext> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_e0d4(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local<Object>,
        args_4: *mut Local<Context>,
    ) -> *mut WrappedContext {
        let memory = MakeGarbageCollectedTraitBase::<WrappedContext>::cppgc_Allocate_AllocationHandle_ref_usize_95406(
            handle,
            size_of::<WrappedContext>(),
        );
        let object = memory as *mut WrappedContext;
        WrappedContext::ctor(object, *args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase::<WrappedContext>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<WrappedData> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_Local_Private(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local<Private>,
    ) -> *mut WrappedData {
        let memory = MakeGarbageCollectedTraitBase::<WrappedData>::cppgc_Allocate_AllocationHandle_ref_usize_5e832(
            handle,
            size_of::<WrappedData>(),
        );
        let object = memory as *mut WrappedData;
        WrappedData::ctor(object, *args, *args_3);
        MakeGarbageCollectedTraitBase::<WrappedData>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<WrappedWithConservativeGCInCtor> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_ref_84fb(
        handle: *mut AllocationHandle,
        args: *mut *mut Isolate,
        args_3: *mut Local<Private>,
        args_4: *mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda,
    ) -> *mut WrappedWithConservativeGCInCtor {
        let memory = MakeGarbageCollectedTraitBase::<WrappedWithConservativeGCInCtor>::cppgc_Allocate_AllocationHandle_ref_usize_02cfb(handle, size_of::<WrappedWithConservativeGCInCtor>());
        let object = memory as *mut WrappedWithConservativeGCInCtor;
        WrappedWithConservativeGCInCtor::ctor_Lambda(object, *args, *args_3, *args_4);
        MakeGarbageCollectedTraitBase::<WrappedWithConservativeGCInCtor>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl
    MakeGarbageCollectedTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>
{
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_8e1e6(
        handle: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
        >::cppgc_Allocate_AllocationHandle_ref_usize_966f9(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>(),
        );
        let object = rt::new_at(
            memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed::new(),
        );
        MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
        >::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl
    MakeGarbageCollectedTrait<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
    >
{
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_f6a8e(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder {
        let memory = MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
        >::cppgc_Allocate_AllocationHandle_ref_usize_4e65b(
            handle,
            size_of::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder>(),
        );
        let object =
            memory as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder;
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder::ctor(object, args);
        MakeGarbageCollectedTraitBase::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
        >::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronContainer> {
    #[inline]
    pub unsafe fn Call_04c4(
        handle: *mut AllocationHandle,
        args: *mut *mut EphemeronContainerBacking,
    ) -> *mut EphemeronContainer {
        let memory =
            MakeGarbageCollectedTraitBase::<EphemeronContainer>::cppgc_Allocate_AllocationHandle_ref_usize_bb7a9(
                handle,
                size_of::<EphemeronContainer>(),
            );
        let object = memory as *mut EphemeronContainer;
        EphemeronContainer::ctor(object, *args);
        MakeGarbageCollectedTraitBase::<EphemeronContainer>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronContainerBacking> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_03109(
        handle: *mut AllocationHandle,
    ) -> *mut EphemeronContainerBacking {
        let memory =
            MakeGarbageCollectedTraitBase::<EphemeronContainerBacking>::cppgc_Allocate_AllocationHandle_ref_usize_8fc54(
                handle,
                size_of::<EphemeronContainerBacking>(),
            );
        let object = memory as *mut EphemeronContainerBacking;
        EphemeronContainerBacking::ctor(object);
        MakeGarbageCollectedTraitBase::<EphemeronContainerBacking>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronKey> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_6fd3b(handle: *mut AllocationHandle) -> *mut EphemeronKey {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronKey>::cppgc_Allocate_AllocationHandle_ref_usize_52e3f(
            handle,
            size_of::<EphemeronKey>(),
        );
        let object = memory as *mut EphemeronKey;
        MakeGarbageCollectedTraitBase::<EphemeronKey>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<EphemeronValue> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_0328e(handle: *mut AllocationHandle) -> *mut EphemeronValue {
        let memory = MakeGarbageCollectedTraitBase::<EphemeronValue>::cppgc_Allocate_AllocationHandle_ref_usize_c66b3(
            handle,
            size_of::<EphemeronValue>(),
        );
        let object = memory as *mut EphemeronValue;
        MakeGarbageCollectedTraitBase::<EphemeronValue>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_1eb0f(
        handle: *mut AllocationHandle,
        args: *mut AllocationHandle,
    ) -> *mut GCedWithWeakMember {
        let memory =
            MakeGarbageCollectedTraitBase::<GCedWithWeakMember>::cppgc_Allocate_AllocationHandle_ref_usize_6d787(
                handle,
                size_of::<GCedWithWeakMember>(),
            );
        let object = rt::new_at(memory as *mut GCedWithWeakMember, GCedWithWeakMember::new(*args));
        MakeGarbageCollectedTraitBase::<GCedWithWeakMember>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<DummyWrappable> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_288_b6892(handle: *mut AllocationHandle) -> *mut DummyWrappable {
        let memory = MakeGarbageCollectedTraitBase::<DummyWrappable>::cppgc_Allocate_AllocationHandle_ref_usize_2f526(
            handle,
            size_of::<DummyWrappable>(),
        );
        let object = rt::new_at(memory as *mut DummyWrappable, DummyWrappable::new());
        MakeGarbageCollectedTraitBase::<DummyWrappable>::MarkObjectAsFullyConstructed(object as *const rt::c_void);
        object
    }
}

impl MakeGarbageCollectedTrait<DynamicallySizedObject> {
    #[inline]
    pub unsafe fn cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_315f7(
        handle: *mut AllocationHandle,
        additional_bytes: AdditionalBytes,
    ) -> *mut DynamicallySizedObject {
        let size_to_allocate: usize = size_of::<DynamicallySizedObject>().wrapping_add(additional_bytes.value as usize);
        let memory =
            MakeGarbageCollectedTraitBase::<DynamicallySizedObject>::cppgc_Allocate_AllocationHandle_ref_usize_ed2d2(
                handle,
                size_to_allocate,
            );
        let object = memory as *mut DynamicallySizedObject;
        MakeGarbageCollectedTraitBase::<DynamicallySizedObject>::MarkObjectAsFullyConstructed(
            object as *const rt::c_void,
        );
        object
    }
}

/// *
/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected.
///
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeNormalObject(
    handle: *mut AllocationHandle,
) -> *mut CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject {
    let object = MakeGarbageCollectedTrait::<
        CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
    >::cppgc_Call_AllocationHandle_ref_288_f4ef4(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_MovableSampledGCed(handle: *mut AllocationHandle) -> *mut MovableSampledGCed {
    let object = MakeGarbageCollectedTrait::<MovableSampledGCed>::cppgc_Call_AllocationHandle_ref_288_0ebfb(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_8ff2(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut MovableSampledHolder {
    let object = MakeGarbageCollectedTrait::<MovableSampledHolder>::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_19b89(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_AlignedCustomPadding_16(
    handle: *mut AllocationHandle,
) -> *mut AlignedCustomPadding_16 {
    let object =
        MakeGarbageCollectedTrait::<AlignedCustomPadding_16>::cppgc_Call_AllocationHandle_ref_288_5e3aa(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ce3b(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut AllocatingFinalizer {
    let object = MakeGarbageCollectedTrait::<AllocatingFinalizer>::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_fc00b(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CallbackInCtor_Lambda(
    handle: *mut AllocationHandle,
    args: *mut CppgcAllocationTest_ConservativeGCDuringAllocationDoesNotReclaimObject_Test_TestBody_Lambda,
) -> *mut CallbackInCtor {
    let object =
        MakeGarbageCollectedTrait::<CallbackInCtor>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_abded(
            handle, args,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_283c(
    handle: *mut AllocationHandle,
) -> *mut CheckGCedWithMixinInConstructionBeforeInitializerList {
    let object = MakeGarbageCollectedTrait::<CheckGCedWithMixinInConstructionBeforeInitializerList>::cppgc_Call_AllocationHandle_ref_288_31f55(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9cc4(
    handle: *mut AllocationHandle,
) -> *mut CheckObjectInConstructionBeforeInitializerList {
    let object = MakeGarbageCollectedTrait::<CheckObjectInConstructionBeforeInitializerList>::cppgc_Call_AllocationHandle_ref_288_5c2cf(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Child_AllocationHandle_ref_336_9373b(
    handle: *mut AllocationHandle,
) -> *mut Child {
    let object = MakeGarbageCollectedTrait::<Child>::cppgc_Call_AllocationHandle_ref_288_a67b6(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Child_AllocationHandle_ref_336_0058c(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child>::cppgc_Call_AllocationHandle_ref_288_244d0(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ClassWithName_i8_array_ref(
    handle: *mut AllocationHandle,
    args: *const [i8; 11],
) -> *mut ClassWithName {
    let object =
        MakeGarbageCollectedTrait::<ClassWithName>::cppgc_Call_i8_array_ref_AllocationHandle_ref_i8_array_ref_288_7d88b(
            handle, args,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_7c8e(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::cppgc_Call_AllocationHandle_ref_i32_AllocationHandle_ref_AllocationHandle_ref_i32_r_02d63(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_5c94(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::cppgc_Call_AllocationHandle_ref_usize_AllocationHandle_ref_AllocationHandle_ref_usize_78044(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9816(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::cppgc_Call_AllocationHandle_ref_i32_AllocationHandle_ref_AllocationHandle_ref_i32_r_a2cae(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_6a15(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::cppgc_Call_AllocationHandle_ref_usize_AllocationHandle_ref_AllocationHandle_ref_usize_93418(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ad80(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::cppgc_Call_AllocationHandle_ref_i32_AllocationHandle_ref_AllocationHandle_ref_i32_r_741d4(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_4399(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::cppgc_Call_AllocationHandle_ref_usize_AllocationHandle_ref_AllocationHandle_ref_usize_ecd42(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_974b(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut i32,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::cppgc_Call_AllocationHandle_ref_i32_AllocationHandle_ref_AllocationHandle_ref_i32_r_40959(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_2ca3(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut usize,
) -> *mut Cloner {
    let object = MakeGarbageCollectedTrait::<Cloner>::cppgc_Call_AllocationHandle_ref_usize_AllocationHandle_ref_AllocationHandle_ref_usize_fa55a(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_9da65(
    handle: *mut AllocationHandle,
) -> *mut CompactableGCed {
    let object = MakeGarbageCollectedTrait::<CompactableGCed>::cppgc_Call_AllocationHandle_ref_288_c2f5a(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_cb183(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed>::cppgc_Call_AllocationHandle_ref_288_86d55(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_656d(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut CompactableHolder<10, 10> {
    let object = MakeGarbageCollectedTrait_CompactableHolder_10::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_124e2(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_cd5d(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut CompactableHolder<1> {
    let object = MakeGarbageCollectedTrait::<CompactableHolder<1>>::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_5f0ac(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_76fe(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut CompactableHolder<3, 3> {
    let object = MakeGarbageCollectedTrait_CompactableHolder_3::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_b2c29(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ConcurrentlyTraceable(handle: *mut AllocationHandle) -> *mut ConcurrentlyTraceable {
    let object = MakeGarbageCollectedTrait::<ConcurrentlyTraceable>::cppgc_Call_AllocationHandle_ref_288_6fc65(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomGCed1(handle: *mut AllocationHandle) -> *mut CustomGCed1 {
    let object = MakeGarbageCollectedTrait::<CustomGCed1>::cppgc_Call_AllocationHandle_ref_288_008d1(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomGCed2(handle: *mut AllocationHandle) -> *mut CustomGCed2 {
    let object = MakeGarbageCollectedTrait::<CustomGCed2>::cppgc_Call_AllocationHandle_ref_288_f5390(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomGCedFinal1(handle: *mut AllocationHandle) -> *mut CustomGCedFinal1 {
    let object = MakeGarbageCollectedTrait::<CustomGCedFinal1>::cppgc_Call_AllocationHandle_ref_288_5031d(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomGCedFinal2(handle: *mut AllocationHandle) -> *mut CustomGCedFinal2 {
    let object = MakeGarbageCollectedTrait::<CustomGCedFinal2>::cppgc_Call_AllocationHandle_ref_288_c9109(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_5208(handle: *mut AllocationHandle) -> *mut CustomGCedWithDoubleWordAlignment {
    let object =
        MakeGarbageCollectedTrait::<CustomGCedWithDoubleWordAlignment>::cppgc_Call_AllocationHandle_ref_288_c1790(
            handle,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_CustomPadding_16(handle: *mut AllocationHandle) -> *mut CustomPadding_16 {
    let object = MakeGarbageCollectedTrait::<CustomPadding_16>::cppgc_Call_AllocationHandle_ref_288_d3682(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DefaultCompactableGCed(
    handle: *mut AllocationHandle,
) -> *mut DefaultCompactableGCed {
    let object = MakeGarbageCollectedTrait::<DefaultCompactableGCed>::cppgc_Call_AllocationHandle_ref_288_2bf85(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_a3195(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>::cppgc_Call_AllocationHandle_ref_288_6480c(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_DerivedGCed_AllocationHandle_ref_336_125e7(
    handle: *mut AllocationHandle,
) -> *mut DerivedGCed {
    let object = MakeGarbageCollectedTrait::<DerivedGCed>::cppgc_Call_AllocationHandle_ref_288_9b888(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DestructionCounter(handle: *mut AllocationHandle) -> *mut DestructionCounter {
    let object = MakeGarbageCollectedTrait::<DestructionCounter>::cppgc_Call_AllocationHandle_ref_288_69643(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DoubleWordAligned(handle: *mut AllocationHandle) -> *mut DoubleWordAligned {
    let object = MakeGarbageCollectedTrait::<DoubleWordAligned>::cppgc_Call_AllocationHandle_ref_288_c2902(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DynamicallySized(handle: *mut AllocationHandle) -> *mut DynamicallySized {
    let object = MakeGarbageCollectedTrait::<DynamicallySized>::cppgc_Call_AllocationHandle_ref_288_cc29c(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronHolder_ebd0(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
    args_3: *mut *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
) -> *mut EphemeronHolder {
    let object = MakeGarbageCollectedTrait::<EphemeronHolder>::Call_GCed_ptr_ref_GCed_ptr_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronHolder_f744(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
    args_3: *mut *mut rt::c_void,
) -> *mut EphemeronHolder {
    let object = MakeGarbageCollectedTrait::<EphemeronHolder>::Call_GCed_ptr_ref_mutrtcvoid(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronHolder_ff0d(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_3: *mut *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
) -> *mut EphemeronHolder {
    let object = MakeGarbageCollectedTrait::<EphemeronHolder>::Call_mutrtcvoid_GCed_ptr_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_24cf(
    handle: *mut AllocationHandle,
    args: *mut *mut KeyWithCallback,
    args_3: *const *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
) -> *mut EphemeronHolderForKeyWithCallback {
    let object = MakeGarbageCollectedTrait::<EphemeronHolderForKeyWithCallback>::Call_3f14(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9c10(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMixin,
    args_3: *mut *mut GCedWithMixin,
) -> *mut EphemeronHolderWithMixins {
    let object = MakeGarbageCollectedTrait::<EphemeronHolderWithMixins>::Call_3f9b(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_6685(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMixin,
    args_3: *mut *mut rt::c_void,
) -> *mut EphemeronHolderWithMixins {
    let object = MakeGarbageCollectedTrait::<EphemeronHolderWithMixins>::Call_GCedWithMixin_ptr_ref_mutrtcvoid(
        handle, args, args_3,
    );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ExpectAtomicPause_Heap_ref(
    handle: *mut AllocationHandle,
    args: *mut Heap,
) -> *mut ExpectAtomicPause {
    let object =
        MakeGarbageCollectedTrait::<ExpectAtomicPause>::cppgc_Call_Heap_ref_AllocationHandle_ref_Heap_ref_288_7f181(
            handle, args,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeFinalizable(handle: *mut AllocationHandle) -> *mut Finalizable<131072> {
    let object = MakeGarbageCollectedTrait::<Finalizable<131072>>::cppgc_Call_AllocationHandle_ref_288_ba5d6(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NormalFinalizable(handle: *mut AllocationHandle) -> *mut Finalizable<32> {
    let object = MakeGarbageCollectedTrait::<Finalizable<32>>::cppgc_Call_AllocationHandle_ref_288_85622(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Foo(handle: *mut AllocationHandle) -> *mut Foo {
    let object = MakeGarbageCollectedTrait::<Foo>::cppgc_Call_AllocationHandle_ref_288_b49a3(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCInDestructor_Heap_ptr_ref(
    handle: *mut AllocationHandle,
    args: *mut *mut Heap,
) -> *mut GCInDestructor {
    let object = MakeGarbageCollectedTrait::<GCInDestructor>::Call_Heap_ptr_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCed_GCed_ptr_ref(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::cppgc_Call_GCed_ptr_ref_AllocationHandle_ref_GCed_ptr_ref_288_3666f(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_9456d(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>>::cppgc_Call_AllocationHandle_ref_288_08b98(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_4040b(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>>::cppgc_Call_AllocationHandle_ref_288_9978e(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_128_AllocationHandle_ref_336_4ba50(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>>::cppgc_Call_AllocationHandle_ref_288_df2f6(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_fe17d(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>::cppgc_Call_AllocationHandle_ref_288_ef5e8(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_10a50(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>>::cppgc_Call_AllocationHandle_ref_288_0560b(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_131072_AllocationHandle_ref_336_85add(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>>::cppgc_Call_AllocationHandle_ref_288_ed2a1(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_84f10(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::cppgc_Call_AllocationHandle_ref_288_daf97(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_1c359(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1> {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>,
    >::cppgc_Call_AllocationHandle_ref_288_651e9(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_e3f6e(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>>::cppgc_Call_AllocationHandle_ref_288_6a778(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_1_AllocationHandle_ref_336_197d7(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>>::cppgc_Call_AllocationHandle_ref_288_0cece(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCed_240(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::cppgc_Call_AllocationHandle_ref_288_8ecfc(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCed_256(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::cppgc_Call_AllocationHandle_ref_288_b1777(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_059ab(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>>::cppgc_Call_AllocationHandle_ref_288_d5fe9(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_fba05(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>>::cppgc_Call_AllocationHandle_ref_288_f5588(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_32_AllocationHandle_ref_336_b4551(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>>::cppgc_Call_AllocationHandle_ref_288_17de3(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_48613(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>>::cppgc_Call_AllocationHandle_ref_288_61c4b(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_e9079(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>>::cppgc_Call_AllocationHandle_ref_288_a5ece(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_64_AllocationHandle_ref_336_c0da9(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>>::cppgc_Call_AllocationHandle_ref_288_7ed39(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCed_65536(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536> {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>,
    >::cppgc_Call_AllocationHandle_ref_288_e958c(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_0a5ee(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::cppgc_Call_AllocationHandle_ref_288_53440(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_8_AllocationHandle_ref_336_6cd51(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8> {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>>::cppgc_Call_AllocationHandle_ref_288_3e690(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_97f6c(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_6d8e6(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_14e4a(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_f8fde(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f4093(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_25000(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_165ba(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_1ac1e(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d36bd(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_d3c2f(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_30a96(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_252eb(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_f2fb0(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_45acf(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_70f5f(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_a77d3(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_23068(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_9561c(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_a2852(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_8ba7c(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_49947(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_806ac(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_e5059(
    handle: *mut AllocationHandle,
) -> *mut GCed {
    let object = MakeGarbageCollectedTrait::<GCed>::cppgc_Call_AllocationHandle_ref_288_36ed7(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_43c5a(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_4f1de(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_d441b(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_3bc28(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_3aef9(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::allocation_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_a6dd2(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_794d0(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_dafd3(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_51070(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_daa6f(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f602(
    handle: *mut AllocationHandle,
    args: *mut Heap,
) -> *mut GCedExpectSweepingOnOwningThread {
    let object = MakeGarbageCollectedTrait::<GCedExpectSweepingOnOwningThread>::cppgc_Call_Heap_ref_AllocationHandle_ref_Heap_ref_288_4278b(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedHolder_ConcurrentlyTraceable(
    handle: *mut AllocationHandle,
) -> *mut GCedHolder<ConcurrentlyTraceable> {
    let object =
        MakeGarbageCollectedTrait::<GCedHolder<ConcurrentlyTraceable>>::cppgc_Call_AllocationHandle_ref_288_9e3d1(
            handle,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedHolder_GCed(
    handle: *mut AllocationHandle,
) -> *mut GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed> {
    let object = MakeGarbageCollectedTrait::<
        GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
    >::cppgc_Call_AllocationHandle_ref_288_b5f16(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedHolder_GCedWithCallback(
    handle: *mut AllocationHandle,
) -> *mut GCedHolder<GCedWithCallback> {
    let object =
        MakeGarbageCollectedTrait::<GCedHolder<GCedWithCallback>>::cppgc_Call_AllocationHandle_ref_288_0006f(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedHolder_Mixin(handle: *mut AllocationHandle) -> *mut GCedHolder<Mixin> {
    let object = MakeGarbageCollectedTrait::<GCedHolder<Mixin>>::cppgc_Call_AllocationHandle_ref_288_9d33a(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_957a(handle: *mut AllocationHandle) -> *mut GCedHolder<NotConcurrentlyTraceable> {
    let object =
        MakeGarbageCollectedTrait::<GCedHolder<NotConcurrentlyTraceable>>::cppgc_Call_AllocationHandle_ref_288_1dcbd(
            handle,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedMixinApplication(handle: *mut AllocationHandle) -> *mut GCedMixinApplication {
    let object = MakeGarbageCollectedTrait::<GCedMixinApplication>::cppgc_Call_AllocationHandle_ref_288_8c3e0(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_50fb2(
    handle: *mut AllocationHandle,
    args: *mut ConcurrentMarkingTest_MarkingInConstructionObjects_Test_TestBody_Lambda,
) -> *mut GCedWithCallback {
    let object =
        MakeGarbageCollectedTrait::<GCedWithCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_2aa9e(
            handle, args,
        );
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_db24f(
    handle: *mut AllocationHandle,
    args: *mut MarkerTest_InConstructionObjectIsEventuallyMarkedEmptyStack_Test_TestBody_Lambda,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_17058(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_cc86e(
    handle: *mut AllocationHandle,
    args: *mut MarkerTest_InConstructionObjectIsEventuallyMarkedNonEmptyStack_Test_TestBody_Lambda,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_a2800(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithCallback_Lambda_GCed_ptr(
    handle: *mut AllocationHandle,
    args: *mut RegisterInConstructionObject_Lambda,
    args_3: *mut *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::Call_Lambda_GCed_ptr(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_f8b9d(
    handle: *mut AllocationHandle,
    args: *mut IncrementalMarkingTest_IncrementalStepDuringAllocation_Test_TestBody_Lambda,
) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_1c451(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCallback_Lambda_AllocationHandle_ref_Lambda_ref_336_a75de(
    handle: *mut AllocationHandle,
    args: *mut MarkingVerifierTest_DoesNotDieOnInConstructionOnObject_Test_TestBody_Lambda,
) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback,
    >::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_1e449(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_08f4(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    args_3: *mut MarkingVerifierTest_DoesntDieOnInConstructionObjectWithWriteBarrier_Test_TestBody_Lambda,
) -> *mut GCedWithCallbackAndChild {
    let object = MakeGarbageCollectedTrait::<GCedWithCallbackAndChild>::Call_GCed_ptr_Lambda(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithComposite(handle: *mut AllocationHandle) -> *mut GCedWithComposite {
    let object = MakeGarbageCollectedTrait::<GCedWithComposite>::cppgc_Call_AllocationHandle_ref_288_e83ec(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithCompositeWithVtable(
    handle: *mut AllocationHandle,
) -> *mut GCedWithCompositeWithVtable {
    let object =
        MakeGarbageCollectedTrait::<GCedWithCompositeWithVtable>::cppgc_Call_AllocationHandle_ref_288_0b60a(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9ae0(
    handle: *mut AllocationHandle,
    args: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
) -> *mut GCedWithConstWeakMember {
    let object = MakeGarbageCollectedTrait::<GCedWithConstWeakMember>::Call_ec4f(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_a2edc(
    handle: *mut AllocationHandle,
) -> *mut GCedWithCustomWeakCallback {
    let object =
        MakeGarbageCollectedTrait::<GCedWithCustomWeakCallback>::cppgc_Call_AllocationHandle_ref_288_8f87b(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithCustomWeakCallback_AllocationHandle_ref_336_76e1f(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
    >::cppgc_Call_AllocationHandle_ref_288_d6e10(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithDestructor(handle: *mut AllocationHandle) -> *mut GCedWithDestructor {
    let object = MakeGarbageCollectedTrait::<GCedWithDestructor>::cppgc_Call_AllocationHandle_ref_288_714b7(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithFinalizer(handle: *mut AllocationHandle) -> *mut GCedWithFinalizer {
    let object = MakeGarbageCollectedTrait::<GCedWithFinalizer>::cppgc_Call_AllocationHandle_ref_288_65bfe(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_d313(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_MarkMemberInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait::<GCedWithInConstructionCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_01f13(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_4aa4(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_DontMarkWeakMemberInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait::<GCedWithInConstructionCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_e0012(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_5415(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_MarkPersistentInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait::<GCedWithInConstructionCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_18970(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_654e(
    handle: *mut AllocationHandle,
    args: *mut ConservativeTracerTest_TraceConservativelyInConstructionObject_Test_TestBody_Lambda,
) -> *mut GCedWithInConstructionCallbackWithMember {
    let object = MakeGarbageCollectedTrait::<GCedWithInConstructionCallbackWithMember>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_07c32(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_7368(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
) -> *mut GCedWithInlinedArray {
    let object = MakeGarbageCollectedTrait::<GCedWithInlinedArray>::cppgc_Call_GCed_ptr_ref_AllocationHandle_ref_GCed_ptr_ref_288_f9639(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_2040(
    handle: *mut AllocationHandle,
    args: *mut HeapHandle,
    args_3: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray<SimpleGCed<131072>> {
    let object = MakeGarbageCollectedTrait_GCedWithInlinedArray_Large::Call_HeapHandle_ref_7e42(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_5372(
    handle: *mut AllocationHandle,
    args: *mut HeapHandle,
    args_3: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithInlinedArray<SimpleGCed<64>> {
    let object = MakeGarbageCollectedTrait_GCedWithInlinedArray_Small::Call_HeapHandle_ref_4a41(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMembers_c3b6(
    handle: *mut AllocationHandle,
    args: *mut *mut GCedWithMembers,
    args_3: *mut *mut GCedWithMembers,
) -> *mut GCedWithMembers {
    let object = MakeGarbageCollectedTrait::<GCedWithMembers>::Call_d688(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMembers_129e(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
    args_3: *mut *mut GCedWithMembers,
) -> *mut GCedWithMembers {
    let object = MakeGarbageCollectedTrait::<GCedWithMembers>::Call_mutrtcvoid_5494(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMembers(handle: *mut AllocationHandle) -> *mut GCedWithMembers {
    let object = MakeGarbageCollectedTrait::<GCedWithMembers>::cppgc_Call_AllocationHandle_ref_288_1cb8a(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_f9891(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin,
    >::cppgc_Call_AllocationHandle_ref_288_dc4f5(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_d23d8(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin,
    >::cppgc_Call_AllocationHandle_ref_288_c849b(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_c7498(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin,
    >::cppgc_Call_AllocationHandle_ref_288_a3500(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_6e35a(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin,
    >::cppgc_Call_AllocationHandle_ref_288_8dff4(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_fedf9(
    handle: *mut AllocationHandle,
) -> *mut GCedWithMixin {
    let object = MakeGarbageCollectedTrait::<GCedWithMixin>::cppgc_Call_AllocationHandle_ref_288_f02ba(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCedWithMixin_AllocationHandle_ref_336_1323f(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin>::cppgc_Call_AllocationHandle_ref_288_19db2(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f1c1(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_MarkMemberMixinInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithMixinWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait::<GCedWithMixinWithInConstructionCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_bc2b5(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_9c63(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_DontMarkWeakMemberMixinInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithMixinWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait::<GCedWithMixinWithInConstructionCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_6852f(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_90a8(
    handle: *mut AllocationHandle,
    args: *mut MarkingVisitorTest_MarkPersistentMixinInConstruction_Test_TestBody_Lambda,
) -> *mut GCedWithMixinWithInConstructionCallback {
    let object = MakeGarbageCollectedTrait::<GCedWithMixinWithInConstructionCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_dc893(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_c71b(
    handle: *mut AllocationHandle,
) -> *mut GCedWithMixinWithPostConstructionCallback {
    let object = MakeGarbageCollectedTrait::<GCedWithMixinWithPostConstructionCallback>::cppgc_Call_AllocationHandle_ref_288_6019b(handle);
    PostConstructionCallbackTrait_4514::Call(object);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMixins(handle: *mut AllocationHandle) -> *mut GCedWithMixins {
    let object = MakeGarbageCollectedTrait::<GCedWithMixins>::cppgc_Call_AllocationHandle_ref_288_61fb6(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithMultipleComposite(
    handle: *mut AllocationHandle,
) -> *mut GCedWithMultipleComposite {
    let object =
        MakeGarbageCollectedTrait::<GCedWithMultipleComposite>::cppgc_Call_AllocationHandle_ref_288_8010a(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_8dcf(
    handle: *mut AllocationHandle,
    args: *mut usize,
) -> *mut GCedWithMultipleCompositeUninitializedVtable {
    let object = MakeGarbageCollectedTrait::<GCedWithMultipleCompositeUninitializedVtable>::Call_usize(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_a270(
    handle: *mut AllocationHandle,
) -> *mut GCedWithMultipleMember<CompressedPointer> {
    let object = MakeGarbageCollectedTrait::<GCedWithMultipleMember<CompressedPointer>>::cppgc_Call_AllocationHandle_ref_288_00713(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ab30(handle: *mut AllocationHandle) -> *mut GCedWithMultipleMember<RawPointer> {
    let object =
        MakeGarbageCollectedTrait::<GCedWithMultipleMember<RawPointer>>::cppgc_Call_AllocationHandle_ref_288_8cba7(
            handle,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithPostConstructionCallback(
    handle: *mut AllocationHandle,
) -> *mut GCedWithPostConstructionCallback {
    let object =
        MakeGarbageCollectedTrait::<GCedWithPostConstructionCallback>::cppgc_Call_AllocationHandle_ref_288_6fab5(
            handle,
        );
    PostConstructionCallbackTrait_GCedWithPostConstructionCallback::Call(object);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_HeapAllocatedArray(handle: *mut AllocationHandle) -> *mut HeapAllocatedArray {
    let object = MakeGarbageCollectedTrait::<HeapAllocatedArray>::cppgc_Call_AllocationHandle_ref_288_afeb2(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Holder_GCedWithCallbackAndChild(
    handle: *mut AllocationHandle,
) -> *mut Holder_GCedWithCallbackAndChild {
    let object =
        MakeGarbageCollectedTrait::<Holder_GCedWithCallbackAndChild>::cppgc_Call_AllocationHandle_ref_288_b3d1a(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_cb21a(
    handle: *mut AllocationHandle,
) -> *mut Holder {
    let object = MakeGarbageCollectedTrait::<Holder>::cppgc_Call_AllocationHandle_ref_288_67e1d(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Holder_AllocationHandle_ref_336_ff47f(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc::sweeper_unittest::Holder>::cppgc_Call_AllocationHandle_ref_288_87f8e(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_KeyWithCallback_Lambda(
    handle: *mut AllocationHandle,
    args: *mut EphemeronPairTest_EphemeronPairWithKeyInConstruction_Test_TestBody_Lambda,
) -> *mut KeyWithCallback {
    let object =
        MakeGarbageCollectedTrait::<KeyWithCallback>::cppgc_Call_Lambda_AllocationHandle_ref_Lambda_ref_288_6e908(
            handle, args,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeDoubleWordAligned(
    handle: *mut AllocationHandle,
) -> *mut LargeDoubleWordAligned {
    let object = MakeGarbageCollectedTrait::<LargeDoubleWordAligned>::cppgc_Call_AllocationHandle_ref_288_feb2b(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_1c54(handle: *mut AllocationHandle) -> *mut LargeObjectCheckingPayloadForZeroMemory {
    let object =
        MakeGarbageCollectedTrait::<LargeObjectCheckingPayloadForZeroMemory>::cppgc_Call_AllocationHandle_ref_288_a3751(
            handle,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeObjectGCDuringCtor_Heap_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::include::cppgc::heap::Heap,
) -> *mut LargeObjectGCDuringCtor {
    let object = MakeGarbageCollectedTrait::<LargeObjectGCDuringCtor>::Call_Heap_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeSampledObject(handle: *mut AllocationHandle) -> *mut LargeSampledObject {
    let object = MakeGarbageCollectedTrait::<LargeSampledObject>::cppgc_Call_AllocationHandle_ref_288_d1113(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LinkedNode_LinkedNode_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut LinkedNode,
) -> *mut LinkedNode {
    let object = MakeGarbageCollectedTrait::<LinkedNode>::cppgc_Call_LinkedNode_ptr_AllocationHandle_ref_LinkedNode_ptr_ref_288_0621e(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LinkedNode_mutrtcvoid(
    handle: *mut AllocationHandle,
    args: *mut *mut rt::c_void,
) -> *mut LinkedNode {
    let object = MakeGarbageCollectedTrait::<LinkedNode>::Call_mutrtcvoid(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_MixinInstanceWithoutTrace(
    handle: *mut AllocationHandle,
) -> *mut MixinInstanceWithoutTrace {
    let object =
        MakeGarbageCollectedTrait::<MixinInstanceWithoutTrace>::cppgc_Call_AllocationHandle_ref_288_60e70(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f1a5(
    handle: *mut AllocationHandle,
    args: *mut *mut LinkedNode,
) -> *mut MutatingPrefinalizer {
    let object = MakeGarbageCollectedTrait::<MutatingPrefinalizer>::cppgc_Call_LinkedNode_ptr_AllocationHandle_ref_LinkedNode_ptr_ref_288_e86cd(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_545e(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest,
    args_3: *mut usize,
    args_4: *mut usize,
) -> *mut NestedInConstructionWithYoungRef_0 {
    let object = MakeGarbageCollectedTrait::<NestedInConstructionWithYoungRef_0>::Call_MinorGCTest_ref_usize_usize_ref(
        handle, args, args_3, args_4,
    );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_8ca9(
    handle: *mut AllocationHandle,
    args: *mut MinorGCTest_RevisitNestedInConstructionObjects_Test,
    args_3: *mut i32,
) -> *mut NestedInConstructionWithYoungRef_0 {
    let object = MakeGarbageCollectedTrait::<NestedInConstructionWithYoungRef_0>::Call_0232(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NoName(handle: *mut AllocationHandle) -> *mut NoName {
    let object = MakeGarbageCollectedTrait::<NoName>::cppgc_Call_AllocationHandle_ref_288_c5cdb(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_LargeNonFinalizable(handle: *mut AllocationHandle) -> *mut NonFinalizable<131072> {
    let object = MakeGarbageCollectedTrait::<NonFinalizable<131072>>::cppgc_Call_AllocationHandle_ref_288_d548b(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NormalNonFinalizable(handle: *mut AllocationHandle) -> *mut NonFinalizable<32> {
    let object = MakeGarbageCollectedTrait::<NonFinalizable<32>>::cppgc_Call_AllocationHandle_ref_288_3fcba(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NonTraceableGCed(handle: *mut AllocationHandle) -> *mut NonTraceableGCed {
    let object = MakeGarbageCollectedTrait::<NonTraceableGCed>::cppgc_Call_AllocationHandle_ref_288_2e072(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NotCompactableGCed(handle: *mut AllocationHandle) -> *mut NotCompactableGCed {
    let object = MakeGarbageCollectedTrait::<NotCompactableGCed>::cppgc_Call_AllocationHandle_ref_288_49221(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_NotConcurrentlyTraceable(
    handle: *mut AllocationHandle,
) -> *mut NotConcurrentlyTraceable {
    let object =
        MakeGarbageCollectedTrait::<NotConcurrentlyTraceable>::cppgc_Call_AllocationHandle_ref_288_74ae7(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_d757(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut ObjectWithEphemeronPair {
    let object = MakeGarbageCollectedTrait::<ObjectWithEphemeronPair>::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_6c3c8(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_OtherNoName(handle: *mut AllocationHandle) -> *mut OtherNoName {
    let object = MakeGarbageCollectedTrait::<OtherNoName>::cppgc_Call_AllocationHandle_ref_288_5e1d8(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ParentWithMixinPointer(
    handle: *mut AllocationHandle,
) -> *mut ParentWithMixinPointer {
    let object = MakeGarbageCollectedTrait::<ParentWithMixinPointer>::cppgc_Call_AllocationHandle_ref_288_45e4f(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_PointsBack(handle: *mut AllocationHandle) -> *mut PointsBack {
    let object = MakeGarbageCollectedTrait::<PointsBack>::cppgc_Call_AllocationHandle_ref_288_8452d(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_RegularGCed(handle: *mut AllocationHandle) -> *mut RegularGCed {
    let object = MakeGarbageCollectedTrait::<RegularGCed>::cppgc_Call_AllocationHandle_ref_288_bb244(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SampledObject(handle: *mut AllocationHandle) -> *mut SampledObject {
    let object = MakeGarbageCollectedTrait::<SampledObject>::cppgc_Call_AllocationHandle_ref_288_cbe25(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Large(handle: *mut AllocationHandle) -> *mut SimpleGCed<131072> {
    let object = MakeGarbageCollectedTrait::<SimpleGCed<131072>>::cppgc_Call_AllocationHandle_ref_288_b43c5(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SimpleGCed_16(handle: *mut AllocationHandle) -> *mut SimpleGCed<16> {
    let object = MakeGarbageCollectedTrait::<SimpleGCed<16>>::cppgc_Call_AllocationHandle_ref_288_4f5f3(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Small(handle: *mut AllocationHandle) -> *mut SimpleGCed<64> {
    let object = MakeGarbageCollectedTrait::<SimpleGCed<64>>::cppgc_Call_AllocationHandle_ref_288_5b481(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SimpleObject(handle: *mut AllocationHandle) -> *mut SimpleObject {
    let object = MakeGarbageCollectedTrait::<SimpleObject>::cppgc_Call_AllocationHandle_ref_288_eefda(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SubClass_7990(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
    args_3: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
) -> *mut SubClass {
    let object = MakeGarbageCollectedTrait::<SubClass>::Call_0048(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SubData(handle: *mut AllocationHandle) -> *mut SubData {
    let object = MakeGarbageCollectedTrait::<SubData>::cppgc_Call_AllocationHandle_ref_288_d3901(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_SuperClass_50b5(
    handle: *mut AllocationHandle,
    args: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>,
) -> *mut SuperClass {
    let object = MakeGarbageCollectedTrait::<SuperClass>::Call_32dd(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TraceCounter(handle: *mut AllocationHandle) -> *mut TraceCounter {
    let object = MakeGarbageCollectedTrait::<TraceCounter>::cppgc_Call_AllocationHandle_ref_288_b1ffe(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_TraceableGCed(handle: *mut AllocationHandle) -> *mut TraceableGCed {
    let object = MakeGarbageCollectedTrait::<TraceableGCed>::cppgc_Call_AllocationHandle_ref_288_7cfb8(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_WeakTableBacking_GCed_ptr(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
) -> *mut WeakTableBacking {
    let object = MakeGarbageCollectedTrait::<WeakTableBacking>::Call_GCed_ptr(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_WeakTableHolder_8ce2(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut WeakTableHolder {
    let object = MakeGarbageCollectedTrait::<WeakTableHolder>::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_ef32a(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedInherited(handle: *mut AllocationHandle) -> *mut GCedInherited {
    let object = MakeGarbageCollectedTrait::<GCedInherited>::cppgc_Call_AllocationHandle_ref_288_c7047(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ConsoleImpl(handle: *mut AllocationHandle) -> *mut ConsoleImpl {
    let object = MakeGarbageCollectedTrait::<ConsoleImpl>::cppgc_Call_AllocationHandle_ref_288_3025e(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_BaseWithoutName(handle: *mut AllocationHandle) -> *mut BaseWithoutName {
    let object = MakeGarbageCollectedTrait::<BaseWithoutName>::cppgc_Call_AllocationHandle_ref_288_e3503(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ExternalData(handle: *mut AllocationHandle) -> *mut ExternalData {
    let object = MakeGarbageCollectedTrait::<ExternalData>::cppgc_Call_AllocationHandle_ref_288_77409(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_ExternalDataWithJSRef(handle: *mut AllocationHandle) -> *mut ExternalDataWithJSRef {
    let object = MakeGarbageCollectedTrait::<ExternalDataWithJSRef>::cppgc_Call_AllocationHandle_ref_288_403ee(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_eef50(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::cppgc_Call_AllocationHandle_ref_288_b0411(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_969f0(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
    >::cppgc_Call_AllocationHandle_ref_288_b3068(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithCppHeapExternalJSRef(
    handle: *mut AllocationHandle,
) -> *mut GCedWithCppHeapExternalJSRef {
    let object =
        MakeGarbageCollectedTrait::<GCedWithCppHeapExternalJSRef>::cppgc_Call_AllocationHandle_ref_288_af2b9(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithDynamicName(handle: *mut AllocationHandle) -> *mut GCedWithDynamicName {
    let object = MakeGarbageCollectedTrait::<GCedWithDynamicName>::cppgc_Call_AllocationHandle_ref_288_18ea0(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithHeapRef(handle: *mut AllocationHandle) -> *mut GCedWithHeapRef {
    let object = MakeGarbageCollectedTrait::<GCedWithHeapRef>::cppgc_Call_AllocationHandle_ref_288_e17b0(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithJSRef(handle: *mut AllocationHandle) -> *mut GCedWithJSRef {
    let object = MakeGarbageCollectedTrait::<GCedWithJSRef>::cppgc_Call_AllocationHandle_ref_288_a0834(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_GCedWithTracedReference(
    handle: *mut AllocationHandle,
) -> *mut GCedWithTracedReference {
    let object =
        MakeGarbageCollectedTrait::<GCedWithTracedReference>::cppgc_Call_AllocationHandle_ref_288_c6b5b(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_c19f(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::src::heap::heap::Heap,
    args_3: *mut Local<Object>,
) -> *mut InConstructionObjectReferringToGlobalHandle {
    let object = MakeGarbageCollectedTrait::<InConstructionObjectReferringToGlobalHandle>::cppgc_Call_Heap_ptr_Local_Object_ref_AllocationHandle_ref_Heap_ptr_ref_Local_Object__1c824(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_f146(
    handle: *mut AllocationHandle,
    args: *mut *mut crate::src::heap::heap::Heap,
    args_3: *mut Local<Object>,
) -> *mut ResetReferenceInDestructorObject {
    let object = MakeGarbageCollectedTrait::<ResetReferenceInDestructorObject>::cppgc_Call_Heap_ptr_Local_Object_ref_AllocationHandle_ref_Heap_ptr_ref_Local_Object__132e6(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_c17e(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local<Object>,
) -> *mut ResettingPreFinalizer {
    let object =
        MakeGarbageCollectedTrait::<ResettingPreFinalizer>::Call_Isolate_ptr_Local_Object(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrappable_c235(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local<Object>,
) -> *mut Wrappable {
    let object = MakeGarbageCollectedTrait::<Wrappable>::Call_Isolate_ptr_Local_Object_ref(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrappable_Wrappable_ref(
    handle: *mut AllocationHandle,
    args: *mut Wrappable,
) -> *mut Wrappable {
    let object = MakeGarbageCollectedTrait::<Wrappable>::Call_Wrappable_ref(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrappable_Wrappable(
    handle: *mut AllocationHandle,
    args: *mut Wrappable,
) -> *mut Wrappable {
    let object = MakeGarbageCollectedTrait::<Wrappable>::Call_Wrappable(handle, args);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_f124e(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable>::cppgc_Call_AllocationHandle_ref_288_90e9d(handle);
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_Wrappable_AllocationHandle_ref_336_299de(
    handle: *mut AllocationHandle,
) -> *mut Wrappable {
    let object = MakeGarbageCollectedTrait::<Wrappable>::cppgc_Call_AllocationHandle_ref_288_2ad5c(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_WrappedContext_6b32(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local<Object>,
    args_4: *mut Local<Context>,
) -> *mut WrappedContext {
    let object = MakeGarbageCollectedTrait::<WrappedContext>::Call_Isolate_ptr_ref_e0d4(handle, args, args_3, args_4);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_WrappedData_7edf(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local<Private>,
) -> *mut WrappedData {
    let object = MakeGarbageCollectedTrait::<WrappedData>::Call_Isolate_ptr_ref_Local_Private(handle, args, args_3);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_39a8(
    handle: *mut AllocationHandle,
    args: *mut *mut Isolate,
    args_3: *mut Local<Private>,
    args_4: *mut UnifiedHeapTest_WrappedWithConservativeGCInCtor_Test_TestBody_Lambda,
) -> *mut WrappedWithConservativeGCInCtor {
    let object = MakeGarbageCollectedTrait::<WrappedWithConservativeGCInCtor>::Call_Isolate_ptr_ref_84fb(
        handle, args, args_3, args_4,
    );
    object
}

#[inline(always)]
pub unsafe fn cppgc_MakeGarbageCollected_CompactableGCed_AllocationHandle_ref_336_bd0ca(
    handle: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed {
    let object = MakeGarbageCollectedTrait::<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    >::cppgc_Call_AllocationHandle_ref_288_8e1e6(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_edf4(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder {
    let object =
        MakeGarbageCollectedTrait::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
        >::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_f6a8e(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_963d(
    handle: *mut AllocationHandle,
    args: *mut *mut EphemeronContainerBacking,
) -> *mut EphemeronContainer {
    let object = MakeGarbageCollectedTrait::<EphemeronContainer>::Call_04c4(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronContainerBacking(
    handle: *mut AllocationHandle,
) -> *mut EphemeronContainerBacking {
    let object =
        MakeGarbageCollectedTrait::<EphemeronContainerBacking>::cppgc_Call_AllocationHandle_ref_288_03109(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronKey(handle: *mut AllocationHandle) -> *mut EphemeronKey {
    let object = MakeGarbageCollectedTrait::<EphemeronKey>::cppgc_Call_AllocationHandle_ref_288_6fd3b(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_EphemeronValue(handle: *mut AllocationHandle) -> *mut EphemeronValue {
    let object = MakeGarbageCollectedTrait::<EphemeronValue>::cppgc_Call_AllocationHandle_ref_288_0328e(handle);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_46b8(
    handle: *mut AllocationHandle,
    args: *mut AllocationHandle,
) -> *mut GCedWithWeakMember {
    let object = MakeGarbageCollectedTrait::<GCedWithWeakMember>::cppgc_Call_AllocationHandle_ref_AllocationHandle_ref_AllocationHandle_ref_288_1eb0f(handle, args);
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DummyWrappable(handle: *mut AllocationHandle) -> *mut DummyWrappable {
    let object = MakeGarbageCollectedTrait::<DummyWrappable>::cppgc_Call_AllocationHandle_ref_288_b6892(handle);
    object
}

/// *
/// Constructs a managed object of type T where T transitively inherits from
/// GarbageCollected. Created objects will have additional bytes appended to
/// it. Allocated memory would suffice for `sizeof(T) + additional_bytes`.
///
/// \param additional_bytes Denotes how many bytes to append to T.
/// \param args List of arguments with which an instance of T will be
///  constructed.
/// \returns an instance of type T.
#[inline(always)]
pub unsafe fn MakeGarbageCollected_DynamicallySized_AdditionalBytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut DynamicallySized {
    let object =
        MakeGarbageCollectedTrait::<DynamicallySized>::cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_061dd(
            handle,
            additional_bytes,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_DynamicallySizedObject(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut DynamicallySizedObject {
    let object =
        MakeGarbageCollectedTrait::<DynamicallySizedObject>::cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_315f7(
            handle,
            additional_bytes,
        );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Foo_AdditionalBytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut Foo {
    let object = MakeGarbageCollectedTrait::<Foo>::cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_f759e(
        handle,
        additional_bytes,
    );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Small_AdditionalBytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut SimpleGCed<64> {
    let object = MakeGarbageCollectedTrait::<SimpleGCed<64>>::cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_0f6f1(
        handle,
        additional_bytes,
    );
    object
}

#[inline(always)]
pub unsafe fn MakeGarbageCollected_Wrappable_AdditionalBytes(
    handle: *mut AllocationHandle,
    additional_bytes: AdditionalBytes,
) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable {
    let object = MakeGarbageCollectedTrait::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable>::cppgc_Call_AllocationHandle_ref_AdditionalBytes_298_13c7f(handle, additional_bytes);
    object
}
