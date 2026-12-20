// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer, NameTrait, NameTrait_CompactableHolder_10,
    NameTrait_CompactableHolder_3, NameTrait_GCedWithInlinedArray_Large, NameTrait_GCedWithInlinedArray_Small,
    heap_object_name_for_unnamed_object,
};
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName};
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
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, KeyWithCallback,
};
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
    GCedWithMixin, GCedWithMixinWithPostConstructionCallback, GCedWithPostConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BasicType, ChildOfBaseWithVirtualDestructor, OtherBasicType,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCed, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::{ObjectWithEphemeronPair, SimpleObject};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember,
    GCedWithMixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithCustomWeakCallback, InConstructionWithYoungRef, NestedInConstructionWithYoungRef_0, SimpleGCed,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DestructionCounter, TraceCounter};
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
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{Child, GCedWithInlinedArray, ParentWithMixinPointer};
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainer, EphemeronContainerBacking, EphemeronKey, EphemeronValue, ExternalData,
    ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithTracedReference,
    GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, WrappedData,
    WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

pub unsafe fn GetTypename_LargeNormalObject() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_LargeNormalObject_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_MovableSampledGCed() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_MovableSampledGCed_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_MovableSampledHolder() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_MovableSampledHolder_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_AlignedCustomPadding_16() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_AlignedCustomPadding_16_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_AllocatingFinalizer() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_AllocatingFinalizer_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_BaseWithVirtualDestructor() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_BaseWithVirtualDestructor_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_BasicType() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_BasicType_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CallbackInCtor() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CallbackInCtor_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_6ba5() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_6ba5_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_988d() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_988d_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ChildOfBaseWithVirtualDestructor() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ChildOfBaseWithVirtualDestructor_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Cloner_Persistent() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Cloner_Persistent_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Cloner_WeakPersistent() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Cloner_WeakPersistent_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Cloner_CrossThreadPersistent() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Cloner_CrossThreadPersistent_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Cloner_WeakCrossThreadPersistent() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Cloner_WeakCrossThreadPersistent_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CompactableHolder_10() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CompactableHolder_10_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CompactableHolder_1() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CompactableHolder_1_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CompactableHolder_3() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CompactableHolder_3_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ConcurrentlyTraceable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ConcurrentlyTraceable_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CustomGCed1() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CustomGCed1_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CustomGCed2() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CustomGCed2_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CustomGCedFinal1() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CustomGCedFinal1_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CustomGCedFinal2() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CustomGCedFinal2_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_8cf8() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_8cf8_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CustomPadding_16() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CustomPadding_16_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_DefaultCompactableGCed() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_DefaultCompactableGCed_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_DestructionCounter() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_DestructionCounter_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_DoubleWordAligned() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_DoubleWordAligned_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_DynamicallySized() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_DynamicallySized_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_DynamicallySizedObject() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_DynamicallySizedObject_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_EphemeronHolder() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_EphemeronHolder_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_95e1() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_95e1_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_EphemeronHolderWithMixins() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_EphemeronHolderWithMixins_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ExpectAtomicPause() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ExpectAtomicPause_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_LargeFinalizable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_LargeFinalizable_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_NormalFinalizable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_NormalFinalizable_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Foo() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Foo_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCInDestructor() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCInDestructor_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCed_240() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCed_240_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCed_256() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCed_256_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCed_65536() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCed_65536_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedExpectSweepingOnOwningThread() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedExpectSweepingOnOwningThread_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedHolder_ConcurrentlyTraceable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedHolder_ConcurrentlyTraceable_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedHolder_GCed() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedHolder_GCed_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedHolder_GCedWithCallback() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedHolder_GCedWithCallback_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedHolder_Mixin() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedHolder_Mixin_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_1389() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_1389_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedMixinApplication() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedMixinApplication_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithCallbackAndChild() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithCallbackAndChild_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithComposite() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithComposite_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithCompositeWithVtable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithCompositeWithVtable_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithConstWeakMember() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithConstWeakMember_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithDestructor() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithDestructor_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithFinalizer() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithFinalizer_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithInConstructionCallback() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithInConstructionCallback_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_2757() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_2757_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithInlinedArray_Large() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithInlinedArray_Large_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithInlinedArray_Small() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithInlinedArray_Small_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithInlinedArray() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithInlinedArray_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithMembers() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithMembers_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_2a10() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_2a10_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_832a() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_832a_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithMixins() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithMixins_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithMultipleComposite() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithMultipleComposite_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_cb4f() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_cb4f_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_3c32() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_3c32_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_33b2() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_33b2_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithPostConstructionCallback() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithPostConstructionCallback_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_HeapAllocatedArray() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_HeapAllocatedArray_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Holder_GCedWithCallbackAndChild() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Holder_GCedWithCallbackAndChild_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_InConstructionWithYoungRef_1() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_InConstructionWithYoungRef_1_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_InConstructionWithYoungRef_0() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_InConstructionWithYoungRef_0_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_KeyWithCallback() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_KeyWithCallback_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_LargeDoubleWordAligned() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_LargeDoubleWordAligned_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_0665() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_0665_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_LargeObjectGCDuringCtor() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_LargeObjectGCDuringCtor_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_LargeSampledObject() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_LargeSampledObject_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_LinkedNode() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_LinkedNode_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_MixinInstanceWithoutTrace() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_MixinInstanceWithoutTrace_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_MutatingPrefinalizer() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_MutatingPrefinalizer_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_4eb6() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_4eb6_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_NoName() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_NoName_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_LargeNonFinalizable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_LargeNonFinalizable_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_NormalNonFinalizable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_NormalNonFinalizable_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_NonTraceableGCed() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_NonTraceableGCed_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_NotCompactableGCed() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_NotCompactableGCed_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_NotConcurrentlyTraceable() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_NotConcurrentlyTraceable_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ObjectWithEphemeronPair() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ObjectWithEphemeronPair_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_OtherBasicType() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_OtherBasicType_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_OtherNoName() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_OtherNoName_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ParentWithMixinPointer() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ParentWithMixinPointer_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_PointsBack() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_PointsBack_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_RegularGCed() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_RegularGCed_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_SampledObject() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_SampledObject_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Large() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Large_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_SimpleGCed_16() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_SimpleGCed_16_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Small() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Small_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_SimpleObject() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_SimpleObject_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_SubClass() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_SubClass_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_SubData() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_SubData_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_SuperClass() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_SuperClass_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_TraceCounter() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_TraceCounter_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_TraceableGCed() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_TraceableGCed_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_WeakTableBacking() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_WeakTableBacking_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_WeakTableHolder() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_WeakTableHolder_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedInherited() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedInherited_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ConsoleImpl() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ConsoleImpl_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_BaseWithoutName() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_BaseWithoutName_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ExternalData() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ExternalData_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ExternalDataWithJSRef() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ExternalDataWithJSRef_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCed() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCed_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithCppHeapExternalJSRef() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithCppHeapExternalJSRef_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithHeapRef() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithHeapRef_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithJSRef() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithJSRef_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithTracedReference() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithTracedReference_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_f67a() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_f67a_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ResetReferenceInDestructorObject() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ResetReferenceInDestructorObject_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ResettingPreFinalizer() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ResettingPreFinalizer_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_WrappedData() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_WrappedData_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_WrappedWithConservativeGCInCtor() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_WrappedWithConservativeGCInCtor_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CompactableHolder() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CompactableHolder_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_EphemeronContainer() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_EphemeronContainer_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_EphemeronContainerBacking() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_EphemeronContainerBacking_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_EphemeronKey() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_EphemeronKey_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_EphemeronValue() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_EphemeronValue_buffer.p()).name as *const i8
}

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_EphemeronContainerBacking_buffer: rt::Const<NameBuffer<39, 40>> =
    rt::Const::new(NameBuffer::<39, 40> { name: rt::chars(b"v8::internal::EphemeronContainerBacking") });

pub static internal_GetTypename_buffer_48_62537: rt::Const<NameBuffer<47, 48>> =
    rt::Const::new(NameBuffer::<47, 48> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<1>") });

pub static internal_GetTypename_buffer_48_08ce6: rt::Const<NameBuffer<47, 48>> =
    rt::Const::new(NameBuffer::<47, 48> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<8>") });

pub static GetTypename_SubData_buffer: rt::Const<NameBuffer<47, 48>> =
    rt::Const::new(NameBuffer::<47, 48> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SubData") });

pub static GetTypename_LargeNormalObject_buffer: rt::Const<NameBuffer<17, 18>> =
    rt::Const::new(NameBuffer::<17, 18> { name: rt::chars(b"LargeNormalObject") });

pub static GetTypename_BaseWithVirtualDestructor_buffer: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::BaseWithVirtualDestructor"),
    });

pub static GetTypename_Cloner_Persistent_buffer: rt::Const<NameBuffer<65, 66>> = rt::Const::new(NameBuffer::<65, 66> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::Persistent>"),
});

pub static GetTypename_EphemeronHolderWithMixins_buffer: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolderWithMixins"),
    });

pub static GetTypename_GCedWithMultipleComposite_buffer: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleComposite"),
    });

pub static GetTypename_MixinInstanceWithoutTrace_buffer: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::MixinInstanceWithoutTrace"),
    });

pub static GetTypename_GCedWithCppHeapExternalJSRef_buffer: rt::Const<NameBuffer<65, 66>> =
    rt::Const::new(NameBuffer::<65, 66> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithCppHeapExternalJSRef"),
    });

pub static GetTypename_CompactableHolder_1_buffer: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<1>"),
    });

pub static GetTypename_CompactableHolder_3_buffer: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<3>"),
    });

pub static GetTypename_GCedMixinApplication_buffer: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedMixinApplication"),
    });

pub static GetTypename_GCedWithInlinedArray_buffer: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray"),
    });

pub static GetTypename_MutatingPrefinalizer_buffer: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::MutatingPrefinalizer"),
    });

pub static GetTypename_GCedWithTracedReference_buffer: rt::Const<NameBuffer<60, 61>> =
    rt::Const::new(NameBuffer::<60, 61> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithTracedReference"),
    });

pub static internal_GetTypename_buffer_48_0d4be: rt::Const<NameBuffer<66, 67>> = rt::Const::new(NameBuffer::<66, 67> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCustomWeakCallback"),
});

pub static GetTypename_CustomGCedFinal1_buffer: rt::Const<NameBuffer<56, 57>> = rt::Const::new(NameBuffer::<56, 57> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedFinal1"),
});

pub static GetTypename_CustomGCedFinal2_buffer: rt::Const<NameBuffer<56, 57>> = rt::Const::new(NameBuffer::<56, 57> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedFinal2"),
});

pub static GetTypename_DynamicallySized_buffer: rt::Const<NameBuffer<56, 57>> = rt::Const::new(NameBuffer::<56, 57> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::DynamicallySized"),
});

pub static internal_GetTypename_buffer_48_520e8: rt::Const<NameBuffer<56, 57>> = rt::Const::new(NameBuffer::<56, 57> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCallback"),
});

pub static GetTypename_NonTraceableGCed_buffer: rt::Const<NameBuffer<56, 57>> = rt::Const::new(NameBuffer::<56, 57> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonTraceableGCed"),
});

pub static GetTypename_WeakTableBacking_buffer: rt::Const<NameBuffer<56, 57>> = rt::Const::new(NameBuffer::<56, 57> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::WeakTableBacking"),
});

pub static GetTypename_CompactableHolder_buffer: rt::Const<NameBuffer<31, 32>> =
    rt::Const::new(NameBuffer::<31, 32> { name: rt::chars(b"v8::internal::CompactableHolder") });

pub static GetTypename_GCedHolder_ConcurrentlyTraceable_buffer: rt::Const<NameBuffer<113, 114>> = rt::Const::new(NameBuffer::<113, 114> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::ConcurrentlyTraceable>") });

pub static GetTypename_GCedWithConstWeakMember_buffer: rt::Const<NameBuffer<63, 64>> =
    rt::Const::new(NameBuffer::<63, 64> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithConstWeakMember"),
    });

pub static GetTypename_LargeObjectGCDuringCtor_buffer: rt::Const<NameBuffer<63, 64>> =
    rt::Const::new(NameBuffer::<63, 64> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObjectGCDuringCtor"),
    });

pub static GetTypename_ObjectWithEphemeronPair_buffer: rt::Const<NameBuffer<63, 64>> =
    rt::Const::new(NameBuffer::<63, 64> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ObjectWithEphemeronPair"),
    });

pub static GetTypename_MovableSampledGCed_buffer: rt::Const<NameBuffer<25, 26>> =
    rt::Const::new(NameBuffer::<25, 26> { name: rt::chars(b"cppgc::MovableSampledGCed") });

pub static GetTypename_DefaultCompactableGCed_buffer: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::DefaultCompactableGCed"),
    });

pub static GetTypename_DynamicallySizedObject_buffer: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::DynamicallySizedObject"),
    });

pub static GetTypename_LargeDoubleWordAligned_buffer: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeDoubleWordAligned"),
    });

pub static GetTypename_LargeNonFinalizable_buffer: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonFinalizable<131072>"),
    });

pub static GetTypename_ParentWithMixinPointer_buffer: rt::Const<NameBuffer<62, 63>> =
    rt::Const::new(NameBuffer::<62, 63> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ParentWithMixinPointer"),
    });

pub static GetTypename_832a_buffer: rt::Const<NameBuffer<81, 82>> = rt::Const::new(NameBuffer::<81, 82> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixinWithPostConstructionCallback"),
});

pub static GetTypename_LinkedNode_buffer: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::LinkedNode") });

pub static GetTypename_PointsBack_buffer: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::PointsBack") });

pub static GetTypename_SuperClass_buffer: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SuperClass") });

pub static GetTypename_GCedWithJSRef_buffer: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithJSRef") });

pub static GetTypename_Cloner_CrossThreadPersistent_buffer: rt::Const<NameBuffer<84, 85>> =
    rt::Const::new(NameBuffer::<84, 85> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::subtle::CrossThreadPersistent>"),
    });

pub static GetTypename_cb4f_buffer: rt::Const<NameBuffer<84, 85>> = rt::Const::new(NameBuffer::<84, 85> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleCompositeUninitializedVtable"),
});

pub static GetTypename_2757_buffer: rt::Const<NameBuffer<80, 81>> = rt::Const::new(NameBuffer::<80, 81> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInConstructionCallbackWithMember"),
});

pub static GetTypename_f67a_buffer: rt::Const<NameBuffer<80, 81>> = rt::Const::new(NameBuffer::<80, 81> {
    name: rt::chars(b"v8::internal::(anonymous namespace)::InConstructionObjectReferringToGlobalHandle"),
});

pub static GetTypename_CallbackInCtor_buffer: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CallbackInCtor") });

pub static GetTypename_GCInDestructor_buffer: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCInDestructor") });

pub static GetTypename_GCedWithMixins_buffer: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixins") });

pub static GetTypename_OtherBasicType_buffer: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::OtherBasicType") });

pub static GetTypename_SimpleGCed_16_buffer: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<16>") });

pub static GetTypename_Small_buffer: rt::Const<NameBuffer<54, 55>> =
    rt::Const::new(NameBuffer::<54, 55> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<64>") });

pub static GetTypename_GCedHolder_GCedWithCallback_buffer: rt::Const<NameBuffer<108, 109>> = rt::Const::new(NameBuffer::<108, 109> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::GCedWithCallback>") });

pub static GetTypename_988d_buffer: rt::Const<NameBuffer<86, 87>> = rt::Const::new(NameBuffer::<86, 87> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CheckObjectInConstructionBeforeInitializerList"),
});

pub static GetTypename_EphemeronContainer_buffer: rt::Const<NameBuffer<32, 33>> =
    rt::Const::new(NameBuffer::<32, 33> { name: rt::chars(b"v8::internal::EphemeronContainer") });

pub static GetTypename_GCedHolder_GCed_buffer: rt::Const<NameBuffer<96, 97>> = rt::Const::new(NameBuffer::<96, 97> {
    name: rt::chars(
        b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::GCed>",
    ),
});

pub static GetTypename_InConstructionWithYoungRef_1_buffer: rt::Const<NameBuffer<122, 123>> = rt::Const::new(NameBuffer::<122, 123> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::InConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMajor>") });

pub static GetTypename_InConstructionWithYoungRef_0_buffer: rt::Const<NameBuffer<122, 123>> = rt::Const::new(NameBuffer::<122, 123> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::InConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMinor>") });

pub static internal_GetTypename_buffer_48_021ad: rt::Const<NameBuffer<44, 45>> =
    rt::Const::new(NameBuffer::<44, 45> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static GetTypename_SampledObject_buffer: rt::Const<NameBuffer<53, 54>> =
    rt::Const::new(NameBuffer::<53, 54> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SampledObject") });

pub static GetTypename_TraceableGCed_buffer: rt::Const<NameBuffer<53, 54>> =
    rt::Const::new(NameBuffer::<53, 54> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TraceableGCed") });

pub static GetTypename_DestructionCounter_buffer: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::DestructionCounter"),
    });

pub static GetTypename_GCedWithDestructor_buffer: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithDestructor"),
    });

pub static GetTypename_HeapAllocatedArray_buffer: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::HeapAllocatedArray"),
    });

pub static GetTypename_LargeSampledObject_buffer: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeSampledObject"),
    });

pub static GetTypename_NormalNonFinalizable_buffer: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonFinalizable<32>"),
    });

pub static GetTypename_NotCompactableGCed_buffer: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NotCompactableGCed"),
    });

pub static GetTypename_Large_buffer: rt::Const<NameBuffer<58, 59>> = rt::Const::new(NameBuffer::<58, 59> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<131072>"),
});

pub static GetTypename_ExternalDataWithJSRef_buffer: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::ExternalDataWithJSRef"),
    });

pub static GetTypename_ResettingPreFinalizer_buffer: rt::Const<NameBuffer<58, 59>> =
    rt::Const::new(NameBuffer::<58, 59> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::ResettingPreFinalizer"),
    });

pub static GetTypename_6ba5_buffer: rt::Const<NameBuffer<93, 94>> = rt::Const::new(NameBuffer::<93, 94> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CheckGCedWithMixinInConstructionBeforeInitializerList"),
});

pub static GetTypename_4eb6_buffer: rt::Const<NameBuffer<128, 129>> = rt::Const::new(NameBuffer::<128, 129> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NestedInConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMinor>") });

pub static internal_GetTypename_buffer_48_be027: rt::Const<NameBuffer<55, 56>> = rt::Const::new(NameBuffer::<55, 56> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableGCed"),
});

pub static GetTypename_EphemeronHolder_buffer: rt::Const<NameBuffer<55, 56>> = rt::Const::new(NameBuffer::<55, 56> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolder"),
});

pub static GetTypename_NormalFinalizable_buffer: rt::Const<NameBuffer<55, 56>> = rt::Const::new(NameBuffer::<55, 56> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Finalizable<32>"),
});

pub static GetTypename_GCedWithMembers_buffer: rt::Const<NameBuffer<55, 56>> = rt::Const::new(NameBuffer::<55, 56> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMembers"),
});

pub static GetTypename_KeyWithCallback_buffer: rt::Const<NameBuffer<55, 56>> = rt::Const::new(NameBuffer::<55, 56> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::KeyWithCallback"),
});

pub static GetTypename_WeakTableHolder_buffer: rt::Const<NameBuffer<55, 56>> = rt::Const::new(NameBuffer::<55, 56> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::WeakTableHolder"),
});

pub static GetTypename_MovableSampledHolder_buffer: rt::Const<NameBuffer<27, 28>> =
    rt::Const::new(NameBuffer::<27, 28> { name: rt::chars(b"cppgc::MovableSampledHolder") });

pub static GetTypename_EphemeronKey_buffer: rt::Const<NameBuffer<26, 27>> =
    rt::Const::new(NameBuffer::<26, 27> { name: rt::chars(b"v8::internal::EphemeronKey") });

pub static GetTypename_3c32_buffer: rt::Const<NameBuffer<136, 137>> = rt::Const::new(NameBuffer::<136, 137> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleMember<cppgc::Member, cppgc::internal::(anonymous namespace)::GCedWithComposite>") });

pub static GetTypename_2a10_buffer: rt::Const<NameBuffer<79, 80>> = rt::Const::new(NameBuffer::<79, 80> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixinWithInConstructionCallback"),
});

pub static GetTypename_0665_buffer: rt::Const<NameBuffer<79, 80>> = rt::Const::new(NameBuffer::<79, 80> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObjectCheckingPayloadForZeroMemory"),
});

pub static internal_GetTypename_buffer_48_91475: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<131072>") });

pub static GetTypename_SimpleObject_buffer: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleObject") });

pub static GetTypename_TraceCounter_buffer: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TraceCounter") });

pub static GetTypename_BaseWithoutName_buffer: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"v8::internal::(anonymous namespace)::BaseWithoutName") });

pub static GetTypename_GCedWithHeapRef_buffer: rt::Const<NameBuffer<52, 53>> =
    rt::Const::new(NameBuffer::<52, 53> { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithHeapRef") });

pub static GetTypename_8cf8_buffer: rt::Const<NameBuffer<73, 74>> = rt::Const::new(NameBuffer::<73, 74> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedWithDoubleWordAlignment"),
});

pub static GetTypename_95e1_buffer: rt::Const<NameBuffer<73, 74>> = rt::Const::new(NameBuffer::<73, 74> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolderForKeyWithCallback"),
});

pub static GetTypename_Foo_buffer: rt::Const<NameBuffer<43, 44>> =
    rt::Const::new(NameBuffer::<43, 44> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Foo") });

pub static GetTypename_1389_buffer: rt::Const<NameBuffer<116, 117>> = rt::Const::new(NameBuffer::<116, 117> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::NotConcurrentlyTraceable>") });

pub static GetTypename_GCedWithInlinedArray_Small_buffer: rt::Const<NameBuffer<116, 117>> = rt::Const::new(NameBuffer::<116, 117> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray<cppgc::internal::(anonymous namespace)::SimpleGCed<64>>") });

pub static GetTypename_GCedWithInlinedArray_Large_buffer: rt::Const<NameBuffer<120, 121>> = rt::Const::new(NameBuffer::<120, 121> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray<cppgc::internal::(anonymous namespace)::SimpleGCed<131072>>") });

pub static GetTypename_BasicType_buffer: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::BasicType") });

pub static internal_GetTypename_buffer_48_cf1cf: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<128>") });

pub static GetTypename_GCed_240_buffer: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<240>") });

pub static GetTypename_GCed_256_buffer: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<256>") });

pub static GetTypename_ExternalData_buffer: rt::Const<NameBuffer<49, 50>> =
    rt::Const::new(NameBuffer::<49, 50> { name: rt::chars(b"v8::internal::(anonymous namespace)::ExternalData") });

pub static GetTypename_ConsoleImpl_buffer: rt::Const<NameBuffer<15, 16>> =
    rt::Const::new(NameBuffer::<15, 16> { name: rt::chars(b"v8::ConsoleImpl") });

pub static GetTypename_ChildOfBaseWithVirtualDestructor_buffer: rt::Const<NameBuffer<72, 73>> =
    rt::Const::new(NameBuffer::<72, 73> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ChildOfBaseWithVirtualDestructor"),
    });

pub static GetTypename_GCedExpectSweepingOnOwningThread_buffer: rt::Const<NameBuffer<72, 73>> =
    rt::Const::new(NameBuffer::<72, 73> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedExpectSweepingOnOwningThread"),
    });

pub static GetTypename_GCedWithPostConstructionCallback_buffer: rt::Const<NameBuffer<72, 73>> =
    rt::Const::new(NameBuffer::<72, 73> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithPostConstructionCallback"),
    });

pub static GetTypename_Holder_GCedWithCallbackAndChild_buffer: rt::Const<NameBuffer<112, 113>> = rt::Const::new(NameBuffer::<112, 113> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Holder<cppgc::internal::(anonymous namespace)::GCedWithCallbackAndChild>") });

pub static GetTypename_GCedWithCompositeWithVtable_buffer: rt::Const<NameBuffer<67, 68>> =
    rt::Const::new(NameBuffer::<67, 68> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCompositeWithVtable"),
    });

pub static internal_GetTypename_buffer_48_3cd57: rt::Const<NameBuffer<45, 46>> =
    rt::Const::new(NameBuffer::<45, 46> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Child") });

pub static GetTypename_CompactableHolder_10_buffer: rt::Const<NameBuffer<61, 62>> =
    rt::Const::new(NameBuffer::<61, 62> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<10>"),
    });

pub static GetTypename_ConcurrentlyTraceable_buffer: rt::Const<NameBuffer<61, 62>> =
    rt::Const::new(NameBuffer::<61, 62> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ConcurrentlyTraceable"),
    });

pub static internal_GetTypename_buffer_48_fe4e4: rt::Const<NameBuffer<48, 49>> =
    rt::Const::new(NameBuffer::<48, 49> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<32>") });

pub static internal_GetTypename_buffer_48_14861: rt::Const<NameBuffer<48, 49>> =
    rt::Const::new(NameBuffer::<48, 49> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<64>") });

pub static GetTypename_SubClass_buffer: rt::Const<NameBuffer<48, 49>> =
    rt::Const::new(NameBuffer::<48, 49> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SubClass") });

pub static GetTypename_WrappedData_buffer: rt::Const<NameBuffer<48, 49>> =
    rt::Const::new(NameBuffer::<48, 49> { name: rt::chars(b"v8::internal::(anonymous namespace)::WrappedData") });

pub static GetTypename_CustomPadding_16_buffer: rt::Const<NameBuffer<57, 58>> = rt::Const::new(NameBuffer::<57, 58> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomPadding<16>"),
});

pub static GetTypename_DoubleWordAligned_buffer: rt::Const<NameBuffer<57, 58>> = rt::Const::new(NameBuffer::<57, 58> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::DoubleWordAligned"),
});

pub static GetTypename_ExpectAtomicPause_buffer: rt::Const<NameBuffer<57, 58>> = rt::Const::new(NameBuffer::<57, 58> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::ExpectAtomicPause"),
});

pub static GetTypename_GCedWithComposite_buffer: rt::Const<NameBuffer<57, 58>> = rt::Const::new(NameBuffer::<57, 58> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithComposite"),
});

pub static GetTypename_GCedWithFinalizer_buffer: rt::Const<NameBuffer<57, 58>> = rt::Const::new(NameBuffer::<57, 58> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithFinalizer"),
});

pub static GetTypename_EphemeronValue_buffer: rt::Const<NameBuffer<28, 29>> =
    rt::Const::new(NameBuffer::<28, 29> { name: rt::chars(b"v8::internal::EphemeronValue") });

pub static GetTypename_CustomGCed1_buffer: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCed1") });

pub static GetTypename_CustomGCed2_buffer: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCed2") });

pub static internal_GetTypename_buffer_48_a8aee: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::DerivedGCed") });

pub static GetTypename_GCed_65536_buffer: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<65536>") });

pub static GetTypename_OtherNoName_buffer: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::OtherNoName") });

pub static GetTypename_RegularGCed_buffer: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::RegularGCed") });

pub static GetTypename_Cloner_WeakPersistent_buffer: rt::Const<NameBuffer<69, 70>> =
    rt::Const::new(NameBuffer::<69, 70> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::WeakPersistent>"),
    });

pub static GetTypename_ResetReferenceInDestructorObject_buffer: rt::Const<NameBuffer<69, 70>> =
    rt::Const::new(NameBuffer::<69, 70> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::ResetReferenceInDestructorObject"),
    });

pub static GetTypename_NoName_buffer: rt::Const<NameBuffer<46, 47>> =
    rt::Const::new(NameBuffer::<46, 47> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NoName") });

pub static internal_GetTypename_buffer_48_d872a: rt::Const<NameBuffer<46, 47>> =
    rt::Const::new(NameBuffer::<46, 47> { name: rt::chars(b"v8::internal::(anonymous namespace)::Wrappable") });

pub static GetTypename_WrappedWithConservativeGCInCtor_buffer: rt::Const<NameBuffer<68, 69>> =
    rt::Const::new(NameBuffer::<68, 69> {
        name: rt::chars(b"v8::internal::(anonymous namespace)::WrappedWithConservativeGCInCtor"),
    });

pub static GetTypename_Cloner_WeakCrossThreadPersistent_buffer: rt::Const<NameBuffer<88, 89>> =
    rt::Const::new(NameBuffer::<88, 89> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::subtle::WeakCrossThreadPersistent>"),
    });

pub static GetTypename_GCedInherited_buffer: rt::Const<NameBuffer<30, 31>> =
    rt::Const::new(NameBuffer::<30, 31> { name: rt::chars(b"cppgc::internal::GCedInherited") });

pub static GetTypename_GCedWithInConstructionCallback_buffer: rt::Const<NameBuffer<70, 71>> =
    rt::Const::new(NameBuffer::<70, 71> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInConstructionCallback"),
    });

pub static GetTypename_AlignedCustomPadding_16_buffer: rt::Const<NameBuffer<64, 65>> =
    rt::Const::new(NameBuffer::<64, 65> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::AlignedCustomPadding<16>"),
    });

pub static GetTypename_GCedWithCallbackAndChild_buffer: rt::Const<NameBuffer<64, 65>> =
    rt::Const::new(NameBuffer::<64, 65> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCallbackAndChild"),
    });

pub static GetTypename_NotConcurrentlyTraceable_buffer: rt::Const<NameBuffer<64, 65>> =
    rt::Const::new(NameBuffer::<64, 65> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::NotConcurrentlyTraceable"),
    });

pub static GetTypename_GCedHolder_Mixin_buffer: rt::Const<NameBuffer<97, 98>> = rt::Const::new(NameBuffer::<97, 98> {
    name: rt::chars(
        b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::Mixin>",
    ),
});

pub static GetTypename_GCed_buffer: rt::Const<NameBuffer<41, 42>> =
    rt::Const::new(NameBuffer::<41, 42> { name: rt::chars(b"v8::internal::(anonymous namespace)::GCed") });

pub static GetTypename_33b2_buffer: rt::Const<NameBuffer<156, 157>> = rt::Const::new(NameBuffer::<156, 157> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleMember<cppgc::subtle::UncompressedMember, cppgc::internal::(anonymous namespace)::GCedWithComposite>") });

pub static GetTypename_AllocatingFinalizer_buffer: rt::Const<NameBuffer<59, 60>> =
    rt::Const::new(NameBuffer::<59, 60> {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::AllocatingFinalizer"),
    });

pub static GetTypename_LargeFinalizable_buffer: rt::Const<NameBuffer<59, 60>> = rt::Const::new(NameBuffer::<59, 60> {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Finalizable<131072>"),
});

impl NameTrait<CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4cf7e(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_680cd(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_680cd(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeNormalObject(), name_was_hidden: false }
    }
}

impl NameTrait<MovableSampledGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d4d08(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_114b5(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_114b5(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_MovableSampledGCed(), name_was_hidden: false }
    }
}

impl NameTrait<MovableSampledHolder> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8dc69(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0f7fe(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0f7fe(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_MovableSampledHolder(), name_was_hidden: false }
    }
}

impl NameTrait<AlignedCustomPadding_16> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_20f31(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0b985(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0b985(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_AlignedCustomPadding_16(), name_was_hidden: false }
    }
}

impl NameTrait<AllocatingFinalizer> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_927d9(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_246a9(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_246a9(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_AllocatingFinalizer(), name_was_hidden: false }
    }
}

impl NameTrait<BaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_000d7(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_010d7(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_010d7(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_BaseWithVirtualDestructor(), name_was_hidden: false }
    }
}

impl NameTrait<BasicType> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ae3f0(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2db15(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2db15(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_BasicType(), name_was_hidden: false }
    }
}

impl NameTrait<CallbackInCtor> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_48ce2(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_81b61(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_81b61(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CallbackInCtor(), name_was_hidden: false }
    }
}

impl NameTrait<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_9060d(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d8402(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d8402(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_6ba5(), name_was_hidden: false }
    }
}

impl NameTrait<CheckObjectInConstructionBeforeInitializerList> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_24c28(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3971e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3971e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_988d(), name_was_hidden: false }
    }
}

impl NameTrait<Child> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bcfe6(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6a183(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::persistent_family_unittest::Child> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e9c79(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6a183(obj, name_retrieval_mode)
    }
}

impl NameTrait<ChildOfBaseWithVirtualDestructor> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c4336(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_aaaf3(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_aaaf3(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ChildOfBaseWithVirtualDestructor(), name_was_hidden: false }
    }
}

impl NameTrait<ClassWithName> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_cb615(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<Cloner> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ace25(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_65c09(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_605b1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_c0e51(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_61e2b(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1f1b1(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5d755(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_112c6(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_65c09(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Cloner_Persistent(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_c0e51(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Cloner_WeakPersistent(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1f1b1(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Cloner_CrossThreadPersistent(), name_was_hidden: false }
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_112c6(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Cloner_WeakCrossThreadPersistent(), name_was_hidden: false }
    }
}

impl NameTrait<CompactableGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_665e1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0c993(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_355cb(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0c993(obj, name_retrieval_mode)
    }
}

impl NameTrait_CompactableHolder_10 {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_083f4(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8cf9b(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8cf9b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CompactableHolder_10(), name_was_hidden: false }
    }
}

impl NameTrait<CompactableHolder<1>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2e744(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bdf9b(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bdf9b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CompactableHolder_1(), name_was_hidden: false }
    }
}

impl NameTrait_CompactableHolder_3 {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4e3bc(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_cd0c9(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_cd0c9(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CompactableHolder_3(), name_was_hidden: false }
    }
}

impl NameTrait<ConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_45967(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_684b0(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_684b0(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ConcurrentlyTraceable(), name_was_hidden: false }
    }
}

impl NameTrait<CustomGCed1> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_1eed0(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_55f89(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_55f89(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomGCed1(), name_was_hidden: false }
    }
}

impl NameTrait<CustomGCed2> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7d3e0(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_86aa9(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_86aa9(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomGCed2(), name_was_hidden: false }
    }
}

impl NameTrait<CustomGCedFinal1> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_90b87(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2474f(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2474f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomGCedFinal1(), name_was_hidden: false }
    }
}

impl NameTrait<CustomGCedFinal2> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0eb00(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e762a(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e762a(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomGCedFinal2(), name_was_hidden: false }
    }
}

impl NameTrait<CustomGCedWithDoubleWordAlignment> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c8a40(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9f443(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9f443(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_8cf8(), name_was_hidden: false }
    }
}

impl NameTrait<CustomPadding_16> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_dedb0(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_53201(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_53201(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomPadding_16(), name_was_hidden: false }
    }
}

impl NameTrait<DefaultCompactableGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d2c22(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_beb3e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_beb3e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DefaultCompactableGCed(), name_was_hidden: false }
    }
}

impl NameTrait<DerivedGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b44fb(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_081e3(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7459f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_081e3(obj, name_retrieval_mode)
    }
}

impl NameTrait<DestructionCounter> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bcaad(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ce2b6(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ce2b6(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DestructionCounter(), name_was_hidden: false }
    }
}

impl NameTrait<DoubleWordAligned> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_de861(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_61f14(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_61f14(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DoubleWordAligned(), name_was_hidden: false }
    }
}

impl NameTrait<DynamicallySized> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_61e36(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ab291(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ab291(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DynamicallySized(), name_was_hidden: false }
    }
}

impl NameTrait<DynamicallySizedObject> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8a5ca(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8000f(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8000f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DynamicallySizedObject(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronHolder> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_636fc(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_c092b(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_c092b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronHolder(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronHolderForKeyWithCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d2203(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9d2d6(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9d2d6(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_95e1(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronHolderWithMixins> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_069ff(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6532b(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6532b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronHolderWithMixins(), name_was_hidden: false }
    }
}

impl NameTrait<ExpectAtomicPause> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_636ae(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_177a2(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_177a2(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ExpectAtomicPause(), name_was_hidden: false }
    }
}

impl NameTrait<Finalizable<131072>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f0c08(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_dc93c(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_dc93c(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeFinalizable(), name_was_hidden: false }
    }
}

impl NameTrait<Finalizable<32>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4000b(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_cfd33(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_cfd33(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NormalFinalizable(), name_was_hidden: false }
    }
}

impl NameTrait<Foo> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_665b9(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6cb15(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6cb15(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Foo(), name_was_hidden: false }
    }
}

impl NameTrait<GCInDestructor> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c00f7(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6247f(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6247f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCInDestructor(), name_was_hidden: false }
    }
}

impl NameTrait<GCed<128>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d6e32(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e4671(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f1414(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e4671(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<128>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ad170(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e4671(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCed<131072>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_dc0a2(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_89a61(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d095b(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_89a61(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_33172(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_89a61(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_45346(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bf8c5(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_87a25(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bf8c5(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_55ec3(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bf8c5(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCed<1>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e41e1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bf8c5(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_aaf58(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_44fb8(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_44fb8(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCed_240(), name_was_hidden: false }
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f7a12(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_587f6(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_587f6(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCed_256(), name_was_hidden: false }
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4152e(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8a637(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_66594(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8a637(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCed<32>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0234c(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8a637(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d5861(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_a3701(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<64>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_97f65(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_a3701(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCed<64>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d9859(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_a3701(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_cc68d(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1da0d(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1da0d(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCed_65536(), name_was_hidden: false }
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b762a(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4a85b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2608f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4a85b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e239d(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_001b9(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_1b7ec(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_82f53(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_84dc1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::testing_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2a048(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_64de4(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_49284(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a9fa1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c8be3(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_85790(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_baa10(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::member_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_51cab(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_17e64(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5989c(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8dda3(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::marker_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ada4d(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCedExpectSweepingOnOwningThread> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0ea0d(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e2cb1(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e2cb1(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedExpectSweepingOnOwningThread(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<ConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_31e5e(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ffa8f(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ffa8f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedHolder_ConcurrentlyTraceable(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2bc29(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3ca47(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3ca47(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedHolder_GCed(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<GCedWithCallback>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_1850b(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b1936(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b1936(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedHolder_GCedWithCallback(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<Mixin>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e270f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b5eec(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b5eec(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedHolder_Mixin(), name_was_hidden: false }
    }
}

impl NameTrait<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_98ee0(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_37d9e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_37d9e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_1389(), name_was_hidden: false }
    }
}

impl NameTrait<GCedMixinApplication> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_77b77(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_75d8b(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_75d8b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedMixinApplication(), name_was_hidden: false }
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6239f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_14559(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCedWithCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ed0bb(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_14559(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_31994(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_14559(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0423b(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b6a44(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b6a44(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithCallbackAndChild(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithComposite> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ca172(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_186bd(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_186bd(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithComposite(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithCompositeWithVtable> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d0895(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_12a0a(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_12a0a(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithCompositeWithVtable(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithConstWeakMember> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fe3f3(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_38ee5(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_38ee5(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithConstWeakMember(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ad014(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d513d(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithCustomWeakCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_455b1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d513d(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCedWithDestructor> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b771d(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3b391(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3b391(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithDestructor(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithFinalizer> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a0a74(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_83b8d(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_83b8d(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithFinalizer(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithInConstructionCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_dd974(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_be05f(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_be05f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithInConstructionCallback(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithInConstructionCallbackWithMember> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ef59e(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4e9d7(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4e9d7(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_2757(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ac6bc(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6beab(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6beab(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithInlinedArray_Large(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e60a3(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9175e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9175e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithInlinedArray_Small(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithInlinedArray> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5bcb6(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_c374a(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_c374a(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithInlinedArray(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMembers> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_96d12(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9f684(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9f684(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithMembers(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ef2cc(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2dd7f(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e0ebf(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2dd7f(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d9a07(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2dd7f(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_579e4(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2dd7f(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4d904(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2dd7f(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e3729(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2dd7f(obj, name_retrieval_mode)
    }
}

impl NameTrait<GCedWithMixinWithInConstructionCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_15e1f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_80681(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_80681(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_2a10(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMixinWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bc208(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_dd2db(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_dd2db(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_832a(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMixins> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_325bc(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b1086(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b1086(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithMixins(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMultipleComposite> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a5685(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_189d0(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_189d0(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithMultipleComposite(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7cb86(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_7fe63(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_7fe63(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_cb4f(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMultipleMember<CompressedPointer>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_45cce(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1cd11(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1cd11(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_3c32(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMultipleMember<RawPointer>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bf3f1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_f8cc9(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_f8cc9(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_33b2(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithPostConstructionCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_421f1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_33918(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_33918(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithPostConstructionCallback(), name_was_hidden: false }
    }
}

impl NameTrait<HeapAllocatedArray> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e9f7e(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2800d(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2800d(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_HeapAllocatedArray(), name_was_hidden: false }
    }
}

impl NameTrait<Holder_GCedWithCallbackAndChild> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2619f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4bde7(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4bde7(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Holder_GCedWithCallbackAndChild(), name_was_hidden: false }
    }
}

impl NameTrait<Holder> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_16865(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_40717(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc::marker_unittest::Holder> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a056a(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_40717(obj, name_retrieval_mode)
    }
}

impl NameTrait<InConstructionWithYoungRef<1>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b6baa(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_37a92(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_37a92(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_InConstructionWithYoungRef_1(), name_was_hidden: false }
    }
}

impl NameTrait<InConstructionWithYoungRef<0>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7b7a6(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_33dbb(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_33dbb(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_InConstructionWithYoungRef_0(), name_was_hidden: false }
    }
}

impl NameTrait<KeyWithCallback> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fee8f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b8ba9(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b8ba9(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_KeyWithCallback(), name_was_hidden: false }
    }
}

impl NameTrait<LargeDoubleWordAligned> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_506b8(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_fec33(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_fec33(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeDoubleWordAligned(), name_was_hidden: false }
    }
}

impl NameTrait<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6b1cd(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2caab(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2caab(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_0665(), name_was_hidden: false }
    }
}

impl NameTrait<LargeObjectGCDuringCtor> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_57e63(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_f8271(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_f8271(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeObjectGCDuringCtor(), name_was_hidden: false }
    }
}

impl NameTrait<LargeSampledObject> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7e4ad(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_70f02(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_70f02(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeSampledObject(), name_was_hidden: false }
    }
}

impl NameTrait<LinkedNode> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_10822(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2d842(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2d842(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LinkedNode(), name_was_hidden: false }
    }
}

impl NameTrait<MixinInstanceWithoutTrace> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_772e5(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2ddf8(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2ddf8(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_MixinInstanceWithoutTrace(), name_was_hidden: false }
    }
}

impl NameTrait<MutatingPrefinalizer> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_66167(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1bdc8(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1bdc8(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_MutatingPrefinalizer(), name_was_hidden: false }
    }
}

impl NameTrait<NestedInConstructionWithYoungRef_0> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b5a79(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_42057(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_42057(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_4eb6(), name_was_hidden: false }
    }
}

impl NameTrait<NoName> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_66028(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9b1f5(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9b1f5(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NoName(), name_was_hidden: false }
    }
}

impl NameTrait<NonFinalizable<131072>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8e398(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6e94e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6e94e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeNonFinalizable(), name_was_hidden: false }
    }
}

impl NameTrait<NonFinalizable<32>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8bd18(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b6f11(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_b6f11(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NormalNonFinalizable(), name_was_hidden: false }
    }
}

impl NameTrait<NonTraceableGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5679d(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_dd6e9(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_dd6e9(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NonTraceableGCed(), name_was_hidden: false }
    }
}

impl NameTrait<NotCompactableGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_50ff5(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d7e4f(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d7e4f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NotCompactableGCed(), name_was_hidden: false }
    }
}

impl NameTrait<NotConcurrentlyTraceable> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_abde6(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0217f(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0217f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NotConcurrentlyTraceable(), name_was_hidden: false }
    }
}

impl NameTrait<ObjectWithEphemeronPair> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_60162(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_fd8e6(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_fd8e6(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ObjectWithEphemeronPair(), name_was_hidden: false }
    }
}

impl NameTrait<OtherBasicType> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8f115(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9c411(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9c411(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_OtherBasicType(), name_was_hidden: false }
    }
}

impl NameTrait<OtherNoName> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_04dbd(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_a81cf(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_a81cf(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_OtherNoName(), name_was_hidden: false }
    }
}

impl NameTrait<ParentWithMixinPointer> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_3e265(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_79695(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_79695(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ParentWithMixinPointer(), name_was_hidden: false }
    }
}

impl NameTrait<PointsBack> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4fbac(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_df87c(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_df87c(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_PointsBack(), name_was_hidden: false }
    }
}

impl NameTrait<RegularGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_2da7c(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_60088(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_60088(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_RegularGCed(), name_was_hidden: false }
    }
}

impl NameTrait<SampledObject> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_37e00(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_28f30(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_28f30(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SampledObject(), name_was_hidden: false }
    }
}

impl NameTrait<SimpleGCed<131072>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a9d28(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e9ae7(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e9ae7(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Large(), name_was_hidden: false }
    }
}

impl NameTrait<SimpleGCed<16>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_890fd(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_f086c(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_f086c(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SimpleGCed_16(), name_was_hidden: false }
    }
}

impl NameTrait<SimpleGCed<64>> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8c502(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6450e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6450e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Small(), name_was_hidden: false }
    }
}

impl NameTrait<SimpleObject> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7eca0(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_edd93(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_edd93(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SimpleObject(), name_was_hidden: false }
    }
}

impl NameTrait<SubClass> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4804a(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bcffe(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bcffe(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SubClass(), name_was_hidden: false }
    }
}

impl NameTrait<SubData> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_444c6(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1d458(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1d458(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SubData(), name_was_hidden: false }
    }
}

impl NameTrait<SuperClass> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_bbeb2(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d4cd7(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d4cd7(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SuperClass(), name_was_hidden: false }
    }
}

impl NameTrait<TraceCounter> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fafd8(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d12be(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d12be(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TraceCounter(), name_was_hidden: false }
    }
}

impl NameTrait<TraceableGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_12ab1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_16311(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_16311(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TraceableGCed(), name_was_hidden: false }
    }
}

impl NameTrait<WeakTableBacking> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_9c06f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9cd9a(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9cd9a(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_WeakTableBacking(), name_was_hidden: false }
    }
}

impl NameTrait<WeakTableHolder> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8f6c5(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4a750(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4a750(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_WeakTableHolder(), name_was_hidden: false }
    }
}

impl NameTrait<GCedInherited> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4551a(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ddf10(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ddf10(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedInherited(), name_was_hidden: false }
    }
}

impl NameTrait<ConsoleImpl> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_d013b(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_16113(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_16113(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ConsoleImpl(), name_was_hidden: false }
    }
}

impl NameTrait<BaseWithoutName> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a1cb8(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9fd2e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9fd2e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_BaseWithoutName(), name_was_hidden: false }
    }
}

impl NameTrait<ExternalData> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c354c(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_fce4c(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_fce4c(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ExternalData(), name_was_hidden: false }
    }
}

impl NameTrait<ExternalDataWithJSRef> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_19dcb(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_17408(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_17408(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ExternalDataWithJSRef(), name_was_hidden: false }
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c26aa(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(
            if (obj as *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed).is_null() {
                std::ptr::null::<NameProvider>()
            } else {
                &raw const (*(obj
                    as *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed))
                    .base_NameProvider
            },
            name_retrieval_mode,
        )
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_fad04(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3e7e9(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3e7e9(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCed(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4e067(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_05aef(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_05aef(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithCppHeapExternalJSRef(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithDynamicName> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_04bf5(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<GCedWithHeapRef> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_362f3(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9133b(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9133b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithHeapRef(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithJSRef> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5ba36(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_30cbe(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_30cbe(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithJSRef(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithTracedReference> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7c83a(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_19c7e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_19c7e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithTracedReference(), name_was_hidden: false }
    }
}

impl NameTrait<InConstructionObjectReferringToGlobalHandle> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_07911(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_482ef(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_482ef(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_f67a(), name_was_hidden: false }
    }
}

impl NameTrait<ResetReferenceInDestructorObject> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_8f293(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_80917(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_80917(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ResetReferenceInDestructorObject(), name_was_hidden: false }
    }
}

impl NameTrait<ResettingPreFinalizer> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_621f3(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_79e08(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_79e08(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ResettingPreFinalizer(), name_was_hidden: false }
    }
}

impl NameTrait<Wrappable> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_1b976(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e0ffb(obj, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_18467(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e0ffb(obj, name_retrieval_mode)
    }
}

impl NameTrait<WrappedContext> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_edaf5(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<WrappedData> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_11f42(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d5c36(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d5c36(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_WrappedData(), name_was_hidden: false }
    }
}

impl NameTrait<WrappedWithConservativeGCInCtor> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b91f7(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_49234(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_49234(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_WrappedWithConservativeGCInCtor(), name_was_hidden: false }
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_50ebc(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_78975(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_86a6d(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_86a6d(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CompactableHolder(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronContainer> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_3cffa(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_515b7(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_515b7(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronContainer(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronContainerBacking> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_a6d68(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9172a(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9172a(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronContainerBacking(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronKey> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_282e9(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3df9f(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_3df9f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronKey(), name_was_hidden: false }
    }
}

impl NameTrait<EphemeronValue> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_e967f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_45d3e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_45d3e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronValue(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithWeakMember> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6909f(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<DummyWrappable> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5d46a(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}
