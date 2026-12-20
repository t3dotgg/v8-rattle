// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::finalizer_trait::{
    FinalizerTrait_ChannelWrapper, FinalizerTrait_CppGCManagedWrapper, FinalizerTrait_ExternalStringResourceWrapper,
    FinalizerTrait_MicrotaskQueue, FinalizerTrait_TaskInfo, FinalizerTrait_V8Console,
    FinalizerTrait_WasmMemoryMapDescriptor,
};
use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, NameTrait_ChannelWrapper, NameTrait_CommandLineAPIData,
    NameTrait_CppGCManagedWrapper, NameTrait_Data, NameTrait_EmbedderDataSlotWrapper,
    NameTrait_ExternalStringResourceWrapper, NameTrait_GCedBuffer, NameTrait_MicrotaskQueue, NameTrait_TaskInfo,
    NameTrait_V8Console, NameTrait_WasmMemoryMapDescriptor,
};
use crate::include::cppgc::trace_trait::{
    TraceTraitBase_ChannelWrapper, TraceTraitBase_CommandLineAPIData, TraceTraitBase_CppGCManagedWrapper,
    TraceTraitBase_Data, TraceTraitBase_EmbedderDataSlotWrapper, TraceTraitBase_ExternalStringResourceWrapper,
    TraceTraitBase_GCedBuffer, TraceTraitBase_TaskInfo, TraceTraitBase_V8Console,
    TraceTraitBase_WasmMemoryMapDescriptor, internal_TraceTraitBase_MicrotaskQueue_5e31c,
};
use crate::include::cppgc::visitor::Visitor;
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::include::cppgc::internal::finalizer_trait::{
    FinalizerTrait_ManagedGlobalWrappable, FinalizerTrait_ManagedWrappableValue,
};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::include::cppgc::internal::name_trait::{
    NameTrait_ManagedGlobalWrappable, NameTrait_ManagedWrappableValue,
};
#[cfg(feature = "benchmarks")]
use crate::test_::benchmarks::cpp::copies::include::cppgc::trace_trait::{
    TraceTraitBase_ManagedGlobalWrappable, TraceTraitBase_ManagedWrappableValue,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::include::cppgc::internal::finalizer_trait::FinalizerTrait_Wrapper;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::include::cppgc::internal::name_trait::{
    NameTrait_GCedWithCppHeapExternalJSRef, NameTrait_TestGarbagedCollectedData, NameTrait_Wrapper,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::include::cppgc::trace_trait::{
    TraceTraitBase_GCedWithCppHeapExternalJSRef, TraceTraitBase_TestGarbagedCollectedData, TraceTraitBase_Wrapper,
};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::internal::name_trait::{
    NameTrait_GCedWithMixin, NameTrait_Holder, NameTrait_LargeObject, NameTrait_TinyObject, NameTrait_TreeNode,
};
#[cfg(feature = "cppgc_benchmarks")]
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::trace_trait::{
    TraceTraitBase_GCedWithMixin, TraceTraitBase_Holder, TraceTraitBase_LargeObject, TraceTraitBase_TinyObject,
    TraceTraitBase_TreeNode,
};
#[cfg(feature = "samples")]
use crate::samples::copies::include::cppgc::internal::finalizer_trait::FinalizerTrait_Rope;
#[cfg(feature = "samples")]
use crate::samples::copies::include::cppgc::internal::name_trait::NameTrait_Rope;
#[cfg(feature = "samples")]
use crate::samples::copies::include::cppgc::trace_trait::TraceTraitBase_Rope;
#[cfg(feature = "shell")]
use crate::src::d8::copies::include::cppgc::internal::finalizer_trait::FinalizerTrait_D8Console;
#[cfg(feature = "shell")]
use crate::src::d8::copies::include::cppgc::internal::name_trait::NameTrait_D8Console;
#[cfg(feature = "shell")]
use crate::src::d8::copies::include::cppgc::trace_trait::TraceTraitBase_D8Console;
#[cfg(feature = "testing")]
use crate::test_::common::copies::include::cppgc::internal::finalizer_trait::FinalizerTrait_DevToolsSession;
#[cfg(feature = "testing")]
use crate::test_::common::copies::include::cppgc::internal::name_trait::NameTrait_DevToolsSession;
#[cfg(feature = "testing")]
use crate::test_::common::copies::include::cppgc::trace_trait::TraceTraitBase_DevToolsSession;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::internal::finalizer_trait::{
    FinalizerTrait_20e1, FinalizerTrait_AllocatingFinalizer, FinalizerTrait_BaseWithVirtualDestructor,
    FinalizerTrait_ChildOfBaseWithVirtualDestructor, FinalizerTrait_ClassWithName,
    FinalizerTrait_Cloner_CrossThreadPersistent, FinalizerTrait_Cloner_Persistent,
    FinalizerTrait_Cloner_WeakCrossThreadPersistent, FinalizerTrait_Cloner_WeakPersistent, FinalizerTrait_ConsoleImpl,
    FinalizerTrait_CustomGCed1, FinalizerTrait_CustomGCed2, FinalizerTrait_CustomGCedFinal1,
    FinalizerTrait_CustomGCedFinal2, FinalizerTrait_DestructionCounter, FinalizerTrait_DummyWrappable,
    FinalizerTrait_ExpectAtomicPause, FinalizerTrait_Foo, FinalizerTrait_GCInDestructor,
    FinalizerTrait_GCedExpectSweepingOnOwningThread, FinalizerTrait_GCedWithCompositeWithVtable,
    FinalizerTrait_GCedWithDestructor, FinalizerTrait_GCedWithDynamicName, FinalizerTrait_GCedWithFinalizer,
    FinalizerTrait_GCedWithMembers, FinalizerTrait_GCedWithWeakMember, FinalizerTrait_GCed_1, FinalizerTrait_GCed_128,
    FinalizerTrait_GCed_131072, FinalizerTrait_GCed_240, FinalizerTrait_GCed_256, FinalizerTrait_GCed_32,
    FinalizerTrait_GCed_64, FinalizerTrait_GCed_8, FinalizerTrait_Holder, FinalizerTrait_Large,
    FinalizerTrait_LargeFinalizable, FinalizerTrait_NormalFinalizable, FinalizerTrait_PointsBack,
    FinalizerTrait_ResetReferenceInDestructorObject, FinalizerTrait_SimpleGCed_16, FinalizerTrait_Small,
    FinalizerTrait_SubClass, FinalizerTrait_SubData, FinalizerTrait_SuperClass, FinalizerTrait_WrappedContext,
    FinalizerTrait_b730, FinalizerTrait_f55c, internal_FinalizerTrait_CompactableGCed_d5c16,
    internal_FinalizerTrait_CompactableGCed_fdc7e, internal_FinalizerTrait_GCed_4f3e6,
    internal_FinalizerTrait_GCed_b4e28, internal_FinalizerTrait_GCed_d9d42, internal_FinalizerTrait_Wrappable_05c9a,
    internal_FinalizerTrait_Wrappable_358b7,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::internal::name_trait::{
    NameTrait_016e, NameTrait_04ec, NameTrait_11be, NameTrait_2ec2, NameTrait_411b, NameTrait_4606, NameTrait_5a8b,
    NameTrait_733d, NameTrait_8e90, NameTrait_9b28, NameTrait_9d88, NameTrait_AlignedCustomPadding_16,
    NameTrait_AllocatingFinalizer, NameTrait_BaseWithVirtualDestructor, NameTrait_BaseWithoutName, NameTrait_BasicType,
    NameTrait_CallbackInCtor, NameTrait_ChildOfBaseWithVirtualDestructor, NameTrait_ClassWithName,
    NameTrait_Cloner_CrossThreadPersistent, NameTrait_Cloner_Persistent, NameTrait_Cloner_WeakCrossThreadPersistent,
    NameTrait_Cloner_WeakPersistent, NameTrait_CompactableHolder, NameTrait_CompactableHolder_1,
    NameTrait_CompactableHolder_10, NameTrait_CompactableHolder_3, NameTrait_ConcurrentlyTraceable,
    NameTrait_ConsoleImpl, NameTrait_CustomGCed1, NameTrait_CustomGCed2, NameTrait_CustomGCedFinal1,
    NameTrait_CustomGCedFinal2, NameTrait_CustomPadding_16, NameTrait_DefaultCompactableGCed,
    NameTrait_DestructionCounter, NameTrait_DoubleWordAligned, NameTrait_DummyWrappable, NameTrait_DynamicallySized,
    NameTrait_DynamicallySizedObject, NameTrait_EphemeronContainer, NameTrait_EphemeronContainerBacking,
    NameTrait_EphemeronHolder, NameTrait_EphemeronHolderWithMixins, NameTrait_EphemeronKey, NameTrait_EphemeronValue,
    NameTrait_ExpectAtomicPause, NameTrait_ExternalData, NameTrait_ExternalDataWithJSRef, NameTrait_Foo,
    NameTrait_GCInDestructor, NameTrait_GCedExpectSweepingOnOwningThread, NameTrait_GCedHolder_ConcurrentlyTraceable,
    NameTrait_GCedHolder_GCed, NameTrait_GCedHolder_GCedWithCallback, NameTrait_GCedHolder_Mixin,
    NameTrait_GCedInherited, NameTrait_GCedMixinApplication, NameTrait_GCedWithCallbackAndChild,
    NameTrait_GCedWithComposite, NameTrait_GCedWithCompositeWithVtable, NameTrait_GCedWithConstWeakMember,
    NameTrait_GCedWithDestructor, NameTrait_GCedWithDynamicName, NameTrait_GCedWithFinalizer,
    NameTrait_GCedWithHeapRef, NameTrait_GCedWithInConstructionCallback, NameTrait_GCedWithInlinedArray,
    NameTrait_GCedWithInlinedArray_Large, NameTrait_GCedWithInlinedArray_Small, NameTrait_GCedWithJSRef,
    NameTrait_GCedWithMembers, NameTrait_GCedWithMixins, NameTrait_GCedWithMultipleComposite,
    NameTrait_GCedWithPostConstructionCallback, NameTrait_GCedWithTracedReference, NameTrait_GCedWithWeakMember,
    NameTrait_GCed_240, NameTrait_GCed_256, NameTrait_GCed_65536, NameTrait_HeapAllocatedArray,
    NameTrait_Holder_GCedWithCallbackAndChild, NameTrait_InConstructionWithYoungRef_0,
    NameTrait_InConstructionWithYoungRef_1, NameTrait_KeyWithCallback, NameTrait_Large,
    NameTrait_LargeDoubleWordAligned, NameTrait_LargeFinalizable, NameTrait_LargeNonFinalizable,
    NameTrait_LargeNormalObject, NameTrait_LargeObjectGCDuringCtor, NameTrait_LargeSampledObject, NameTrait_LinkedNode,
    NameTrait_MixinInstanceWithoutTrace, NameTrait_MovableSampledGCed, NameTrait_MovableSampledHolder,
    NameTrait_MutatingPrefinalizer, NameTrait_NoName, NameTrait_NonTraceableGCed, NameTrait_NormalFinalizable,
    NameTrait_NormalNonFinalizable, NameTrait_NotCompactableGCed, NameTrait_NotConcurrentlyTraceable,
    NameTrait_ObjectWithEphemeronPair, NameTrait_OtherBasicType, NameTrait_OtherNoName,
    NameTrait_ParentWithMixinPointer, NameTrait_PointsBack, NameTrait_RegularGCed,
    NameTrait_ResetReferenceInDestructorObject, NameTrait_ResettingPreFinalizer, NameTrait_SampledObject,
    NameTrait_SimpleGCed_16, NameTrait_SimpleObject, NameTrait_Small, NameTrait_SubClass, NameTrait_SubData,
    NameTrait_SuperClass, NameTrait_TraceCounter, NameTrait_TraceableGCed, NameTrait_WeakTableBacking,
    NameTrait_WeakTableHolder, NameTrait_WrappedContext, NameTrait_WrappedData,
    NameTrait_WrappedWithConservativeGCInCtor, NameTrait_bdfb, NameTrait_c2ff, NameTrait_c7df,
    internal_NameTrait_Child_149f7, internal_NameTrait_Child_483af, internal_NameTrait_CompactableGCed_c28c3,
    internal_NameTrait_CompactableGCed_def29, internal_NameTrait_CompactableGCed_f634e,
    internal_NameTrait_DerivedGCed_044cd, internal_NameTrait_DerivedGCed_d6816,
    internal_NameTrait_GCedWithCallback_4f908, internal_NameTrait_GCedWithCallback_57542,
    internal_NameTrait_GCedWithCallback_e447e, internal_NameTrait_GCedWithCustomWeakCallback_87850,
    internal_NameTrait_GCedWithCustomWeakCallback_f1564, internal_NameTrait_GCedWithMixin_029b9,
    internal_NameTrait_GCedWithMixin_17fa3, internal_NameTrait_GCedWithMixin_4b973,
    internal_NameTrait_GCedWithMixin_86c8d, internal_NameTrait_GCedWithMixin_993c4,
    internal_NameTrait_GCedWithMixin_f2cd0, internal_NameTrait_GCed_094be, internal_NameTrait_GCed_128_76b31,
    internal_NameTrait_GCed_128_8799e, internal_NameTrait_GCed_128_be521, internal_NameTrait_GCed_131072_3dac0,
    internal_NameTrait_GCed_131072_97e4e, internal_NameTrait_GCed_131072_bb7f1, internal_NameTrait_GCed_15a40,
    internal_NameTrait_GCed_1_1440e, internal_NameTrait_GCed_1_5c7ff, internal_NameTrait_GCed_1_7bb41,
    internal_NameTrait_GCed_1_8d5ad, internal_NameTrait_GCed_20c10, internal_NameTrait_GCed_313ec,
    internal_NameTrait_GCed_32_24d77, internal_NameTrait_GCed_32_430b9, internal_NameTrait_GCed_32_f8d6c,
    internal_NameTrait_GCed_54a3f, internal_NameTrait_GCed_571f5, internal_NameTrait_GCed_645e8,
    internal_NameTrait_GCed_64_bc3c5, internal_NameTrait_GCed_64_e8181, internal_NameTrait_GCed_64_fb428,
    internal_NameTrait_GCed_77f3c, internal_NameTrait_GCed_7dc20, internal_NameTrait_GCed_815fc,
    internal_NameTrait_GCed_8_5319d, internal_NameTrait_GCed_8_5ebf5, internal_NameTrait_GCed_9a3e5,
    internal_NameTrait_GCed_9c81c, internal_NameTrait_GCed_a1bbc, internal_NameTrait_GCed_baaf8,
    internal_NameTrait_GCed_e1a11, internal_NameTrait_GCed_e7be3, internal_NameTrait_GCed_eddb9,
    internal_NameTrait_GCed_fb6ad, internal_NameTrait_GCed_fbcf5, internal_NameTrait_Holder_5403e,
    internal_NameTrait_Holder_91046, internal_NameTrait_Wrappable_a8a31, internal_NameTrait_Wrappable_b4df7,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::trace_trait::{
    TraceTraitBase_0a99, TraceTraitBase_1d7c, TraceTraitBase_2744, TraceTraitBase_47d1, TraceTraitBase_6700,
    TraceTraitBase_979d, TraceTraitBase_981a, TraceTraitBase_9998, TraceTraitBase_AlignedCustomPadding_16,
    TraceTraitBase_AllocatingFinalizer, TraceTraitBase_BaseWithVirtualDestructor, TraceTraitBase_BaseWithoutName,
    TraceTraitBase_BasicType, TraceTraitBase_CallbackInCtor, TraceTraitBase_ChildOfBaseWithVirtualDestructor,
    TraceTraitBase_ClassWithName, TraceTraitBase_Cloner_CrossThreadPersistent, TraceTraitBase_Cloner_Persistent,
    TraceTraitBase_Cloner_WeakCrossThreadPersistent, TraceTraitBase_Cloner_WeakPersistent,
    TraceTraitBase_CompactableHolder, TraceTraitBase_CompactableHolder_1, TraceTraitBase_CompactableHolder_10,
    TraceTraitBase_CompactableHolder_3, TraceTraitBase_ConcurrentlyTraceable, TraceTraitBase_ConsoleImpl,
    TraceTraitBase_CustomGCed1, TraceTraitBase_CustomGCed2, TraceTraitBase_CustomGCedFinal1,
    TraceTraitBase_CustomGCedFinal2, TraceTraitBase_CustomPadding_16, TraceTraitBase_DefaultCompactableGCed,
    TraceTraitBase_DestructionCounter, TraceTraitBase_DoubleWordAligned, TraceTraitBase_DummyWrappable,
    TraceTraitBase_DynamicallySized, TraceTraitBase_DynamicallySizedObject, TraceTraitBase_EphemeronContainer,
    TraceTraitBase_EphemeronContainerBacking, TraceTraitBase_EphemeronHolder, TraceTraitBase_EphemeronHolderWithMixins,
    TraceTraitBase_EphemeronKey, TraceTraitBase_EphemeronValue, TraceTraitBase_ExpectAtomicPause,
    TraceTraitBase_ExternalData, TraceTraitBase_ExternalDataWithJSRef, TraceTraitBase_Foo,
    TraceTraitBase_GCInDestructor, TraceTraitBase_GCedExpectSweepingOnOwningThread,
    TraceTraitBase_GCedHolder_ConcurrentlyTraceable, TraceTraitBase_GCedHolder_GCed,
    TraceTraitBase_GCedHolder_GCedWithCallback, TraceTraitBase_GCedHolder_Mixin, TraceTraitBase_GCedInherited,
    TraceTraitBase_GCedMixinApplication, TraceTraitBase_GCedWithCallbackAndChild, TraceTraitBase_GCedWithComposite,
    TraceTraitBase_GCedWithCompositeWithVtable, TraceTraitBase_GCedWithConstWeakMember,
    TraceTraitBase_GCedWithDestructor, TraceTraitBase_GCedWithDynamicName, TraceTraitBase_GCedWithFinalizer,
    TraceTraitBase_GCedWithHeapRef, TraceTraitBase_GCedWithInConstructionCallback, TraceTraitBase_GCedWithInlinedArray,
    TraceTraitBase_GCedWithInlinedArray_Large, TraceTraitBase_GCedWithInlinedArray_Small, TraceTraitBase_GCedWithJSRef,
    TraceTraitBase_GCedWithMembers, TraceTraitBase_GCedWithMixins, TraceTraitBase_GCedWithMultipleComposite,
    TraceTraitBase_GCedWithPostConstructionCallback, TraceTraitBase_GCedWithTracedReference,
    TraceTraitBase_GCedWithWeakMember, TraceTraitBase_GCed_240, TraceTraitBase_GCed_256, TraceTraitBase_GCed_65536,
    TraceTraitBase_HeapAllocatedArray, TraceTraitBase_Holder_GCedWithCallbackAndChild,
    TraceTraitBase_InConstructionWithYoungRef_0, TraceTraitBase_InConstructionWithYoungRef_1,
    TraceTraitBase_KeyWithCallback, TraceTraitBase_Large, TraceTraitBase_LargeDoubleWordAligned,
    TraceTraitBase_LargeFinalizable, TraceTraitBase_LargeNonFinalizable, TraceTraitBase_LargeNormalObject,
    TraceTraitBase_LargeObjectGCDuringCtor, TraceTraitBase_LargeSampledObject, TraceTraitBase_LinkedNode,
    TraceTraitBase_MixinInstanceWithoutTrace, TraceTraitBase_MovableSampledGCed, TraceTraitBase_MovableSampledHolder,
    TraceTraitBase_MutatingPrefinalizer, TraceTraitBase_NoName, TraceTraitBase_NonTraceableGCed,
    TraceTraitBase_NormalFinalizable, TraceTraitBase_NormalNonFinalizable, TraceTraitBase_NotCompactableGCed,
    TraceTraitBase_NotConcurrentlyTraceable, TraceTraitBase_ObjectWithEphemeronPair, TraceTraitBase_OtherBasicType,
    TraceTraitBase_OtherNoName, TraceTraitBase_ParentWithMixinPointer, TraceTraitBase_PointsBack,
    TraceTraitBase_RegularGCed, TraceTraitBase_ResetReferenceInDestructorObject, TraceTraitBase_ResettingPreFinalizer,
    TraceTraitBase_SampledObject, TraceTraitBase_SimpleGCed_16, TraceTraitBase_SimpleObject, TraceTraitBase_Small,
    TraceTraitBase_SubClass, TraceTraitBase_SubData, TraceTraitBase_SuperClass, TraceTraitBase_TraceCounter,
    TraceTraitBase_TraceableGCed, TraceTraitBase_WeakTableBacking, TraceTraitBase_WeakTableHolder,
    TraceTraitBase_WrappedContext, TraceTraitBase_WrappedData, TraceTraitBase_WrappedWithConservativeGCInCtor,
    TraceTraitBase_ad02, TraceTraitBase_afee, TraceTraitBase_ba4d, TraceTraitBase_e20a, TraceTraitBase_e5b6,
    TraceTraitBase_f3f3, internal_TraceTraitBase_Child_1a82d, internal_TraceTraitBase_Child_9c071,
    internal_TraceTraitBase_CompactableGCed_030be, internal_TraceTraitBase_CompactableGCed_10322,
    internal_TraceTraitBase_CompactableGCed_cafbe, internal_TraceTraitBase_DerivedGCed_999cf,
    internal_TraceTraitBase_DerivedGCed_ab124, internal_TraceTraitBase_GCedWithCallback_169d0,
    internal_TraceTraitBase_GCedWithCallback_3f163, internal_TraceTraitBase_GCedWithCallback_f704c,
    internal_TraceTraitBase_GCedWithCustomWeakCallback_6ffd1, internal_TraceTraitBase_GCedWithCustomWeakCallback_a8c6b,
    internal_TraceTraitBase_GCedWithMixin_3177b, internal_TraceTraitBase_GCedWithMixin_5ba6a,
    internal_TraceTraitBase_GCedWithMixin_a8ff7, internal_TraceTraitBase_GCedWithMixin_b199b,
    internal_TraceTraitBase_GCedWithMixin_bebf8, internal_TraceTraitBase_GCedWithMixin_d224d,
    internal_TraceTraitBase_GCed_128_35a75, internal_TraceTraitBase_GCed_128_4f96f,
    internal_TraceTraitBase_GCed_128_bf677, internal_TraceTraitBase_GCed_131072_034b5,
    internal_TraceTraitBase_GCed_131072_d6ab0, internal_TraceTraitBase_GCed_131072_efc93,
    internal_TraceTraitBase_GCed_1_5df5c, internal_TraceTraitBase_GCed_1_6b180, internal_TraceTraitBase_GCed_1_c34aa,
    internal_TraceTraitBase_GCed_1_e7452, internal_TraceTraitBase_GCed_32_36fb2, internal_TraceTraitBase_GCed_32_56f95,
    internal_TraceTraitBase_GCed_32_6ca89, internal_TraceTraitBase_GCed_421ec, internal_TraceTraitBase_GCed_49bdb,
    internal_TraceTraitBase_GCed_64_20e80, internal_TraceTraitBase_GCed_64_841c3,
    internal_TraceTraitBase_GCed_64_a10b5, internal_TraceTraitBase_GCed_69dcd, internal_TraceTraitBase_GCed_6eae1,
    internal_TraceTraitBase_GCed_702b3, internal_TraceTraitBase_GCed_7dc0e, internal_TraceTraitBase_GCed_86cb8,
    internal_TraceTraitBase_GCed_8_1f846, internal_TraceTraitBase_GCed_8_76064, internal_TraceTraitBase_GCed_8a879,
    internal_TraceTraitBase_GCed_944e3, internal_TraceTraitBase_GCed_9554e, internal_TraceTraitBase_GCed_99582,
    internal_TraceTraitBase_GCed_a780a, internal_TraceTraitBase_GCed_ab3b1, internal_TraceTraitBase_GCed_ad03b,
    internal_TraceTraitBase_GCed_c362d, internal_TraceTraitBase_GCed_d5067, internal_TraceTraitBase_GCed_ec9ce,
    internal_TraceTraitBase_GCed_ef84c, internal_TraceTraitBase_GCed_f560d, internal_TraceTraitBase_Holder_64822,
    internal_TraceTraitBase_Holder_ffba5, internal_TraceTraitBase_Wrappable_09aaf,
    internal_TraceTraitBase_Wrappable_d334f,
};

pub const kMaxGCInfoIndex: u16 = 1 << 14;

pub static kMaxGCInfoIndex_: rt::Const<u16> = rt::Const::new(kMaxGCInfoIndex);

pub const kMinGCInfoIndex: u16 = 1;

pub static kMinGCInfoIndex_: rt::Const<u16> = rt::Const::new(kMinGCInfoIndex);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfo {
    pub finalize: Option<unsafe fn(*mut rt::c_void)>,
    pub trace: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    pub name: Option<unsafe fn(*const rt::c_void, HeapObjectNameForUnnamedObject) -> HeapObjectName>,
    pub padding: usize,
}

pub static __start_gc_info_section: rt::InSection<[GCInfo; 0]> = rt::InSection::new(gc_info_section.p(), 0);

pub static __stop_gc_info_section: rt::InSection<[GCInfo; 0]> = rt::InSection::new(gc_info_section.p(), 212);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTableSection {
    pub _empty: u8,
}

impl GCInfoTableSection {
    #[inline(always)]
    pub unsafe fn Index(info: *const GCInfo) -> u16 {
        rt::ptr_diff(info, __start_gc_info_section.p() as *const GCInfo).wrapping_add(1) as u16
    }

    #[inline(always)]
    pub unsafe fn GCInfoFromIndex(index: u16) -> *const GCInfo {
        (__start_gc_info_section.p() as *const GCInfo).offset((index as i32).wrapping_sub(1) as isize)
    }
}

// Trait determines how the garbage collector treats objects wrt. to traversing,
// finalization, and naming.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CppGCManagedWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_EmbedderDataSlotWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ExternalStringResourceWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_MicrotaskQueue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_WasmMemoryMapDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ChannelWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_TaskInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CommandLineAPIData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Data {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_V8Console {
    pub _empty: u8,
}

impl GCInfoTrait_GCedBuffer {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedBuffer_gc_info.p()) }
}

impl GCInfoTrait_CppGCManagedWrapper {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CppGCManagedWrapper_gc_info.p()) }
}

impl GCInfoTrait_EmbedderDataSlotWrapper {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EmbedderDataSlotWrapper_gc_info.p()) }
}

impl GCInfoTrait_ExternalStringResourceWrapper {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ExternalStringResourceWrapper_gc_info.p()) }
}

impl GCInfoTrait_MicrotaskQueue {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_MicrotaskQueue_gc_info.p()) }
}

impl GCInfoTrait_WasmMemoryMapDescriptor {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WasmMemoryMapDescriptor_gc_info.p()) }
}

impl GCInfoTrait_ChannelWrapper {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ChannelWrapper_gc_info.p()) }
}

impl GCInfoTrait_TaskInfo {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TaskInfo_gc_info.p()) }
}

impl GCInfoTrait_CommandLineAPIData {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CommandLineAPIData_gc_info.p()) }
}

impl GCInfoTrait_Data {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Data_gc_info.p()) }
}

impl GCInfoTrait_V8Console {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_V8Console_gc_info.p()) }
}

// All of the section `gc_info_section`.
pub static gc_info_section: rt::Const<[GCInfo; 212]> = rt::Const::new([
    #[cfg(feature = "benchmarks")] GCInfo { finalize: Some(FinalizerTrait_ManagedGlobalWrappable::Finalize), trace: Some(TraceTraitBase_ManagedGlobalWrappable::Trace), name: Some(NameTrait_ManagedGlobalWrappable::GetName), padding: 0 }, #[cfg(not(feature = "benchmarks"))] rt::zeroed(),
    #[cfg(feature = "benchmarks")] GCInfo { finalize: Some(FinalizerTrait_ManagedWrappableValue::Finalize), trace: Some(TraceTraitBase_ManagedWrappableValue::Trace), name: Some(NameTrait_ManagedWrappableValue::GetName), padding: 0 }, #[cfg(not(feature = "benchmarks"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase_TreeNode::Trace), name: Some(NameTrait_TreeNode::GetName), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithCppHeapExternalJSRef::Trace), name: Some(NameTrait_GCedWithCppHeapExternalJSRef::GetName), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_LargeNormalObject::Trace), name: Some(NameTrait_LargeNormalObject::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "samples")] GCInfo { finalize: Some(FinalizerTrait_Rope::Finalize), trace: Some(TraceTraitBase_Rope::Trace), name: Some(NameTrait_Rope::GetName), padding: 0 }, #[cfg(not(feature = "samples"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: None, trace: Some(TraceTraitBase_TestGarbagedCollectedData::Trace), name: Some(NameTrait_TestGarbagedCollectedData::GetName), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "cctest")] GCInfo { finalize: Some(FinalizerTrait_Wrapper::Finalize), trace: Some(TraceTraitBase_Wrapper::Trace), name: Some(NameTrait_Wrapper::GetName), padding: 0 }, #[cfg(not(feature = "cctest"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_MovableSampledGCed::Trace), name: Some(NameTrait_MovableSampledGCed::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_MovableSampledHolder::Trace), name: Some(NameTrait_MovableSampledHolder::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_AlignedCustomPadding_16::Trace), name: Some(NameTrait_AlignedCustomPadding_16::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_AllocatingFinalizer::Finalize), trace: Some(TraceTraitBase_AllocatingFinalizer::Trace), name: Some(NameTrait_AllocatingFinalizer::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_BaseWithVirtualDestructor::Finalize), trace: Some(TraceTraitBase_BaseWithVirtualDestructor::Trace), name: Some(NameTrait_BaseWithVirtualDestructor::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_BasicType::Trace), name: Some(NameTrait_BasicType::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CallbackInCtor::Trace), name: Some(NameTrait_CallbackInCtor::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_981a::Trace), name: Some(NameTrait_9d88::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_ad02::Trace), name: Some(NameTrait_bdfb::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_Child_1a82d::Trace), name: Some(internal_NameTrait_Child_483af::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_Child_9c071::Trace), name: Some(internal_NameTrait_Child_149f7::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_ChildOfBaseWithVirtualDestructor::Finalize), trace: Some(TraceTraitBase_ChildOfBaseWithVirtualDestructor::Trace), name: Some(NameTrait_ChildOfBaseWithVirtualDestructor::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_ClassWithName::Finalize), trace: Some(TraceTraitBase_ClassWithName::Trace), name: Some(NameTrait_ClassWithName::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_Cloner_Persistent::Finalize), trace: Some(TraceTraitBase_Cloner_Persistent::Trace), name: Some(NameTrait_Cloner_Persistent::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_Cloner_WeakPersistent::Finalize), trace: Some(TraceTraitBase_Cloner_WeakPersistent::Trace), name: Some(NameTrait_Cloner_WeakPersistent::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_Cloner_CrossThreadPersistent::Finalize), trace: Some(TraceTraitBase_Cloner_CrossThreadPersistent::Trace), name: Some(NameTrait_Cloner_CrossThreadPersistent::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_Cloner_WeakCrossThreadPersistent::Finalize), trace: Some(TraceTraitBase_Cloner_WeakCrossThreadPersistent::Trace), name: Some(NameTrait_Cloner_WeakCrossThreadPersistent::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_CompactableGCed_030be::Trace), name: Some(internal_NameTrait_CompactableGCed_c28c3::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(internal_FinalizerTrait_CompactableGCed_fdc7e::Finalize), trace: Some(internal_TraceTraitBase_CompactableGCed_10322::Trace), name: Some(internal_NameTrait_CompactableGCed_def29::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CompactableHolder_10::Trace), name: Some(NameTrait_CompactableHolder_10::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CompactableHolder_1::Trace), name: Some(NameTrait_CompactableHolder_1::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CompactableHolder_3::Trace), name: Some(NameTrait_CompactableHolder_3::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_ConcurrentlyTraceable::Trace), name: Some(NameTrait_ConcurrentlyTraceable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_CustomGCed1::Finalize), trace: Some(TraceTraitBase_CustomGCed1::Trace), name: Some(NameTrait_CustomGCed1::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_CustomGCed2::Finalize), trace: Some(TraceTraitBase_CustomGCed2::Trace), name: Some(NameTrait_CustomGCed2::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_CustomGCedFinal1::Finalize), trace: Some(TraceTraitBase_CustomGCedFinal1::Trace), name: Some(NameTrait_CustomGCedFinal1::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_CustomGCedFinal2::Finalize), trace: Some(TraceTraitBase_CustomGCedFinal2::Trace), name: Some(NameTrait_CustomGCedFinal2::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_1d7c::Trace), name: Some(NameTrait_04ec::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CustomPadding_16::Trace), name: Some(NameTrait_CustomPadding_16::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_DefaultCompactableGCed::Trace), name: Some(NameTrait_DefaultCompactableGCed::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_DerivedGCed_ab124::Trace), name: Some(internal_NameTrait_DerivedGCed_d6816::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_DerivedGCed_999cf::Trace), name: Some(internal_NameTrait_DerivedGCed_044cd::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_DestructionCounter::Finalize), trace: Some(TraceTraitBase_DestructionCounter::Trace), name: Some(NameTrait_DestructionCounter::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_DoubleWordAligned::Trace), name: Some(NameTrait_DoubleWordAligned::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_DynamicallySized::Trace), name: Some(NameTrait_DynamicallySized::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_DynamicallySizedObject::Trace), name: Some(NameTrait_DynamicallySizedObject::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_EphemeronHolder::Trace), name: Some(NameTrait_EphemeronHolder::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_f3f3::Trace), name: Some(NameTrait_c2ff::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_EphemeronHolderWithMixins::Trace), name: Some(NameTrait_EphemeronHolderWithMixins::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_ExpectAtomicPause::Finalize), trace: Some(TraceTraitBase_ExpectAtomicPause::Trace), name: Some(NameTrait_ExpectAtomicPause::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_LargeFinalizable::Finalize), trace: Some(TraceTraitBase_LargeFinalizable::Trace), name: Some(NameTrait_LargeFinalizable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_NormalFinalizable::Finalize), trace: Some(TraceTraitBase_NormalFinalizable::Trace), name: Some(NameTrait_NormalFinalizable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_Foo::Finalize), trace: Some(TraceTraitBase_Foo::Trace), name: Some(NameTrait_Foo::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCInDestructor::Finalize), trace: Some(TraceTraitBase_GCInDestructor::Trace), name: Some(NameTrait_GCInDestructor::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_128_4f96f::Trace), name: Some(internal_NameTrait_GCed_128_8799e::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_128_35a75::Trace), name: Some(internal_NameTrait_GCed_128_be521::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCed_128::Finalize), trace: Some(internal_TraceTraitBase_GCed_128_bf677::Trace), name: Some(internal_NameTrait_GCed_128_76b31::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_131072_d6ab0::Trace), name: Some(internal_NameTrait_GCed_131072_97e4e::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_131072_034b5::Trace), name: Some(internal_NameTrait_GCed_131072_bb7f1::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCed_131072::Finalize), trace: Some(internal_TraceTraitBase_GCed_131072_efc93::Trace), name: Some(internal_NameTrait_GCed_131072_3dac0::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_1_5df5c::Trace), name: Some(internal_NameTrait_GCed_1_5c7ff::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_1_c34aa::Trace), name: Some(internal_NameTrait_GCed_1_1440e::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_1_6b180::Trace), name: Some(internal_NameTrait_GCed_1_7bb41::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCed_1::Finalize), trace: Some(internal_TraceTraitBase_GCed_1_e7452::Trace), name: Some(internal_NameTrait_GCed_1_8d5ad::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCed_240::Finalize), trace: Some(TraceTraitBase_GCed_240::Trace), name: Some(NameTrait_GCed_240::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCed_256::Finalize), trace: Some(TraceTraitBase_GCed_256::Trace), name: Some(NameTrait_GCed_256::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_32_56f95::Trace), name: Some(internal_NameTrait_GCed_32_430b9::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_32_6ca89::Trace), name: Some(internal_NameTrait_GCed_32_f8d6c::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCed_32::Finalize), trace: Some(internal_TraceTraitBase_GCed_32_36fb2::Trace), name: Some(internal_NameTrait_GCed_32_24d77::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_64_a10b5::Trace), name: Some(internal_NameTrait_GCed_64_bc3c5::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_64_841c3::Trace), name: Some(internal_NameTrait_GCed_64_e8181::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCed_64::Finalize), trace: Some(internal_TraceTraitBase_GCed_64_20e80::Trace), name: Some(internal_NameTrait_GCed_64_fb428::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCed_65536::Trace), name: Some(NameTrait_GCed_65536::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_8_76064::Trace), name: Some(internal_NameTrait_GCed_8_5319d::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCed_8::Finalize), trace: Some(internal_TraceTraitBase_GCed_8_1f846::Trace), name: Some(internal_NameTrait_GCed_8_5ebf5::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_49bdb::Trace), name: Some(internal_NameTrait_GCed_e7be3::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_99582::Trace), name: Some(internal_NameTrait_GCed_571f5::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_6eae1::Trace), name: Some(internal_NameTrait_GCed_645e8::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_702b3::Trace), name: Some(internal_NameTrait_GCed_77f3c::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_8a879::Trace), name: Some(internal_NameTrait_GCed_eddb9::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_944e3::Trace), name: Some(internal_NameTrait_GCed_15a40::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_ab3b1::Trace), name: Some(internal_NameTrait_GCed_094be::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_f560d::Trace), name: Some(internal_NameTrait_GCed_a1bbc::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_ec9ce::Trace), name: Some(internal_NameTrait_GCed_7dc20::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_7dc0e::Trace), name: Some(internal_NameTrait_GCed_fb6ad::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_c362d::Trace), name: Some(internal_NameTrait_GCed_baaf8::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_421ec::Trace), name: Some(internal_NameTrait_GCed_313ec::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_ad03b::Trace), name: Some(internal_NameTrait_GCed_20c10::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_9554e::Trace), name: Some(internal_NameTrait_GCed_9c81c::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_a780a::Trace), name: Some(internal_NameTrait_GCed_e1a11::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCed_86cb8::Trace), name: Some(internal_NameTrait_GCed_54a3f::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(internal_FinalizerTrait_GCed_b4e28::Finalize), trace: Some(internal_TraceTraitBase_GCed_d5067::Trace), name: Some(internal_NameTrait_GCed_fbcf5::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCedExpectSweepingOnOwningThread::Finalize), trace: Some(TraceTraitBase_GCedExpectSweepingOnOwningThread::Trace), name: Some(NameTrait_GCedExpectSweepingOnOwningThread::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedHolder_ConcurrentlyTraceable::Trace), name: Some(NameTrait_GCedHolder_ConcurrentlyTraceable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedHolder_GCed::Trace), name: Some(NameTrait_GCedHolder_GCed::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedHolder_GCedWithCallback::Trace), name: Some(NameTrait_GCedHolder_GCedWithCallback::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedHolder_Mixin::Trace), name: Some(NameTrait_GCedHolder_Mixin::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_6700::Trace), name: Some(NameTrait_4606::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedMixinApplication::Trace), name: Some(NameTrait_GCedMixinApplication::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithCallback_f704c::Trace), name: Some(internal_NameTrait_GCedWithCallback_e447e::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithCallback_3f163::Trace), name: Some(internal_NameTrait_GCedWithCallback_57542::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithCallback_169d0::Trace), name: Some(internal_NameTrait_GCedWithCallback_4f908::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithCallbackAndChild::Trace), name: Some(NameTrait_GCedWithCallbackAndChild::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithComposite::Trace), name: Some(NameTrait_GCedWithComposite::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCedWithCompositeWithVtable::Finalize), trace: Some(TraceTraitBase_GCedWithCompositeWithVtable::Trace), name: Some(NameTrait_GCedWithCompositeWithVtable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithConstWeakMember::Trace), name: Some(NameTrait_GCedWithConstWeakMember::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithCustomWeakCallback_6ffd1::Trace), name: Some(internal_NameTrait_GCedWithCustomWeakCallback_f1564::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithCustomWeakCallback_a8c6b::Trace), name: Some(internal_NameTrait_GCedWithCustomWeakCallback_87850::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCedWithDestructor::Finalize), trace: Some(TraceTraitBase_GCedWithDestructor::Trace), name: Some(NameTrait_GCedWithDestructor::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCedWithFinalizer::Finalize), trace: Some(TraceTraitBase_GCedWithFinalizer::Trace), name: Some(NameTrait_GCedWithFinalizer::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithInConstructionCallback::Trace), name: Some(NameTrait_GCedWithInConstructionCallback::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_b730::Finalize), trace: Some(TraceTraitBase_47d1::Trace), name: Some(NameTrait_c7df::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithInlinedArray_Large::Trace), name: Some(NameTrait_GCedWithInlinedArray_Large::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithInlinedArray_Small::Trace), name: Some(NameTrait_GCedWithInlinedArray_Small::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithInlinedArray::Trace), name: Some(NameTrait_GCedWithInlinedArray::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCedWithMembers::Finalize), trace: Some(TraceTraitBase_GCedWithMembers::Trace), name: Some(NameTrait_GCedWithMembers::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithMixin_3177b::Trace), name: Some(internal_NameTrait_GCedWithMixin_f2cd0::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithMixin_bebf8::Trace), name: Some(internal_NameTrait_GCedWithMixin_86c8d::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithMixin_a8ff7::Trace), name: Some(internal_NameTrait_GCedWithMixin_029b9::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithMixin_d224d::Trace), name: Some(internal_NameTrait_GCedWithMixin_4b973::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithMixin_5ba6a::Trace), name: Some(internal_NameTrait_GCedWithMixin_17fa3::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_GCedWithMixin_b199b::Trace), name: Some(internal_NameTrait_GCedWithMixin_993c4::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithMixin::Trace), name: Some(NameTrait_GCedWithMixin::GetName), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_0a99::Trace), name: Some(NameTrait_411b::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_ba4d::Trace), name: Some(NameTrait_9b28::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithMixins::Trace), name: Some(NameTrait_GCedWithMixins::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithMultipleComposite::Trace), name: Some(NameTrait_GCedWithMultipleComposite::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_f55c::Finalize), trace: Some(TraceTraitBase_2744::Trace), name: Some(NameTrait_5a8b::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_e5b6::Trace), name: Some(NameTrait_11be::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_afee::Trace), name: Some(NameTrait_8e90::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithPostConstructionCallback::Trace), name: Some(NameTrait_GCedWithPostConstructionCallback::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_HeapAllocatedArray::Trace), name: Some(NameTrait_HeapAllocatedArray::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_Holder_GCedWithCallbackAndChild::Trace), name: Some(NameTrait_Holder_GCedWithCallbackAndChild::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(internal_TraceTraitBase_Holder_ffba5::Trace), name: Some(internal_NameTrait_Holder_91046::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase_Holder::Trace), name: Some(NameTrait_Holder::GetName), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_Holder::Finalize), trace: Some(internal_TraceTraitBase_Holder_64822::Trace), name: Some(internal_NameTrait_Holder_5403e::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_InConstructionWithYoungRef_1::Trace), name: Some(NameTrait_InConstructionWithYoungRef_1::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_InConstructionWithYoungRef_0::Trace), name: Some(NameTrait_InConstructionWithYoungRef_0::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_KeyWithCallback::Trace), name: Some(NameTrait_KeyWithCallback::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_LargeDoubleWordAligned::Trace), name: Some(NameTrait_LargeDoubleWordAligned::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase_LargeObject::Trace), name: Some(NameTrait_LargeObject::GetName), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_20e1::Finalize), trace: Some(TraceTraitBase_e20a::Trace), name: Some(NameTrait_016e::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_LargeObjectGCDuringCtor::Trace), name: Some(NameTrait_LargeObjectGCDuringCtor::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_LargeSampledObject::Trace), name: Some(NameTrait_LargeSampledObject::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_LinkedNode::Trace), name: Some(NameTrait_LinkedNode::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_MixinInstanceWithoutTrace::Trace), name: Some(NameTrait_MixinInstanceWithoutTrace::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_MutatingPrefinalizer::Trace), name: Some(NameTrait_MutatingPrefinalizer::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_979d::Trace), name: Some(NameTrait_733d::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_NoName::Trace), name: Some(NameTrait_NoName::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_LargeNonFinalizable::Trace), name: Some(NameTrait_LargeNonFinalizable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_NormalNonFinalizable::Trace), name: Some(NameTrait_NormalNonFinalizable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_NonTraceableGCed::Trace), name: Some(NameTrait_NonTraceableGCed::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_NotCompactableGCed::Trace), name: Some(NameTrait_NotCompactableGCed::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_NotConcurrentlyTraceable::Trace), name: Some(NameTrait_NotConcurrentlyTraceable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_ObjectWithEphemeronPair::Trace), name: Some(NameTrait_ObjectWithEphemeronPair::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_OtherBasicType::Trace), name: Some(NameTrait_OtherBasicType::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_OtherNoName::Trace), name: Some(NameTrait_OtherNoName::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_ParentWithMixinPointer::Trace), name: Some(NameTrait_ParentWithMixinPointer::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_PointsBack::Finalize), trace: Some(TraceTraitBase_PointsBack::Trace), name: Some(NameTrait_PointsBack::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_RegularGCed::Trace), name: Some(NameTrait_RegularGCed::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_SampledObject::Trace), name: Some(NameTrait_SampledObject::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_Large::Finalize), trace: Some(TraceTraitBase_Large::Trace), name: Some(NameTrait_Large::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_SimpleGCed_16::Finalize), trace: Some(TraceTraitBase_SimpleGCed_16::Trace), name: Some(NameTrait_SimpleGCed_16::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_Small::Finalize), trace: Some(TraceTraitBase_Small::Trace), name: Some(NameTrait_Small::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_SimpleObject::Trace), name: Some(NameTrait_SimpleObject::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_SubClass::Finalize), trace: Some(TraceTraitBase_SubClass::Trace), name: Some(NameTrait_SubClass::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_SubData::Finalize), trace: Some(TraceTraitBase_SubData::Trace), name: Some(NameTrait_SubData::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_SuperClass::Finalize), trace: Some(TraceTraitBase_SuperClass::Trace), name: Some(NameTrait_SuperClass::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "cppgc_benchmarks")] GCInfo { finalize: None, trace: Some(TraceTraitBase_TinyObject::Trace), name: Some(NameTrait_TinyObject::GetName), padding: 0 }, #[cfg(not(feature = "cppgc_benchmarks"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_TraceCounter::Trace), name: Some(NameTrait_TraceCounter::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_TraceableGCed::Trace), name: Some(NameTrait_TraceableGCed::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_WeakTableBacking::Trace), name: Some(NameTrait_WeakTableBacking::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_WeakTableHolder::Trace), name: Some(NameTrait_WeakTableHolder::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedInherited::Trace), name: Some(NameTrait_GCedInherited::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_ConsoleImpl::Finalize), trace: Some(TraceTraitBase_ConsoleImpl::Trace), name: Some(NameTrait_ConsoleImpl::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "shell")] GCInfo { finalize: Some(FinalizerTrait_D8Console::Finalize), trace: Some(TraceTraitBase_D8Console::Trace), name: Some(NameTrait_D8Console::GetName), padding: 0 }, #[cfg(not(feature = "shell"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_BaseWithoutName::Trace), name: Some(NameTrait_BaseWithoutName::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_ExternalData::Trace), name: Some(NameTrait_ExternalData::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_ExternalDataWithJSRef::Trace), name: Some(NameTrait_ExternalDataWithJSRef::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(internal_FinalizerTrait_GCed_d9d42::Finalize), trace: Some(internal_TraceTraitBase_GCed_ef84c::Trace), name: Some(internal_NameTrait_GCed_9a3e5::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(internal_FinalizerTrait_GCed_4f3e6::Finalize), trace: Some(internal_TraceTraitBase_GCed_69dcd::Trace), name: Some(internal_NameTrait_GCed_815fc::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedBuffer::Trace), name: Some(NameTrait_GCedBuffer::GetName), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(crate::test_::unittests::copies::include::cppgc::trace_trait::TraceTraitBase_GCedWithCppHeapExternalJSRef::Trace), name: Some(crate::test_::unittests::copies::include::cppgc::internal::name_trait::NameTrait_GCedWithCppHeapExternalJSRef::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCedWithDynamicName::Finalize), trace: Some(TraceTraitBase_GCedWithDynamicName::Trace), name: Some(NameTrait_GCedWithDynamicName::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithHeapRef::Trace), name: Some(NameTrait_GCedWithHeapRef::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithJSRef::Trace), name: Some(NameTrait_GCedWithJSRef::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_GCedWithTracedReference::Trace), name: Some(NameTrait_GCedWithTracedReference::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_9998::Trace), name: Some(NameTrait_2ec2::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_ResetReferenceInDestructorObject::Finalize), trace: Some(TraceTraitBase_ResetReferenceInDestructorObject::Trace), name: Some(NameTrait_ResetReferenceInDestructorObject::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_ResettingPreFinalizer::Trace), name: Some(NameTrait_ResettingPreFinalizer::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(internal_FinalizerTrait_Wrappable_358b7::Finalize), trace: Some(internal_TraceTraitBase_Wrappable_d334f::Trace), name: Some(internal_NameTrait_Wrappable_b4df7::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(internal_FinalizerTrait_Wrappable_05c9a::Finalize), trace: Some(internal_TraceTraitBase_Wrappable_09aaf::Trace), name: Some(internal_NameTrait_Wrappable_a8a31::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_WrappedContext::Finalize), trace: Some(TraceTraitBase_WrappedContext::Trace), name: Some(NameTrait_WrappedContext::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_WrappedData::Trace), name: Some(NameTrait_WrappedData::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_WrappedWithConservativeGCInCtor::Trace), name: Some(NameTrait_WrappedWithConservativeGCInCtor::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(internal_FinalizerTrait_CompactableGCed_d5c16::Finalize), trace: Some(internal_TraceTraitBase_CompactableGCed_cafbe::Trace), name: Some(internal_NameTrait_CompactableGCed_f634e::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_CompactableHolder::Trace), name: Some(NameTrait_CompactableHolder::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait_CppGCManagedWrapper::Finalize), trace: Some(TraceTraitBase_CppGCManagedWrapper::Trace), name: Some(NameTrait_CppGCManagedWrapper::GetName), padding: 0 },
    #[cfg(feature = "testing")] GCInfo { finalize: Some(FinalizerTrait_DevToolsSession::Finalize), trace: Some(TraceTraitBase_DevToolsSession::Trace), name: Some(NameTrait_DevToolsSession::GetName), padding: 0 }, #[cfg(not(feature = "testing"))] rt::zeroed(),
    GCInfo { finalize: None, trace: Some(TraceTraitBase_EmbedderDataSlotWrapper::Trace), name: Some(NameTrait_EmbedderDataSlotWrapper::GetName), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_EphemeronContainer::Trace), name: Some(NameTrait_EphemeronContainer::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_EphemeronContainerBacking::Trace), name: Some(NameTrait_EphemeronContainerBacking::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_EphemeronKey::Trace), name: Some(NameTrait_EphemeronKey::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    #[cfg(feature = "unittests")] GCInfo { finalize: None, trace: Some(TraceTraitBase_EphemeronValue::Trace), name: Some(NameTrait_EphemeronValue::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait_ExternalStringResourceWrapper::Finalize), trace: Some(TraceTraitBase_ExternalStringResourceWrapper::Trace), name: Some(NameTrait_ExternalStringResourceWrapper::GetName), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_GCedWithWeakMember::Finalize), trace: Some(TraceTraitBase_GCedWithWeakMember::Trace), name: Some(NameTrait_GCedWithWeakMember::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait_MicrotaskQueue::Finalize), trace: Some(internal_TraceTraitBase_MicrotaskQueue_5e31c::Trace), name: Some(NameTrait_MicrotaskQueue::GetName), padding: 0 },
    #[cfg(feature = "unittests")] GCInfo { finalize: Some(FinalizerTrait_DummyWrappable::Finalize), trace: Some(TraceTraitBase_DummyWrappable::Trace), name: Some(NameTrait_DummyWrappable::GetName), padding: 0 }, #[cfg(not(feature = "unittests"))] rt::zeroed(),
    GCInfo { finalize: Some(FinalizerTrait_WasmMemoryMapDescriptor::Finalize), trace: Some(TraceTraitBase_WasmMemoryMapDescriptor::Trace), name: Some(NameTrait_WasmMemoryMapDescriptor::GetName), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait_ChannelWrapper::Finalize), trace: Some(TraceTraitBase_ChannelWrapper::Trace), name: Some(NameTrait_ChannelWrapper::GetName), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait_TaskInfo::Finalize), trace: Some(TraceTraitBase_TaskInfo::Trace), name: Some(NameTrait_TaskInfo::GetName), padding: 0 },
    GCInfo { finalize: None, trace: Some(TraceTraitBase_CommandLineAPIData::Trace), name: Some(NameTrait_CommandLineAPIData::GetName), padding: 0 },
    GCInfo { finalize: None, trace: Some(TraceTraitBase_Data::Trace), name: Some(NameTrait_Data::GetName), padding: 0 },
    GCInfo { finalize: Some(FinalizerTrait_V8Console::Finalize), trace: Some(TraceTraitBase_V8Console::Trace), name: Some(NameTrait_V8Console::GetName), padding: 0 },
]);

pub static GCInfoTrait_GCedBuffer_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 179);

pub static GCInfoTrait_CppGCManagedWrapper_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 195);

pub static GCInfoTrait_EmbedderDataSlotWrapper_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 197);

pub static GCInfoTrait_ExternalStringResourceWrapper_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 202);

pub static GCInfoTrait_MicrotaskQueue_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 204);

pub static GCInfoTrait_WasmMemoryMapDescriptor_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 206);

pub static GCInfoTrait_ChannelWrapper_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 207);

pub static GCInfoTrait_TaskInfo_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 208);

pub static GCInfoTrait_CommandLineAPIData_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 209);

pub static GCInfoTrait_Data_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 210);

pub static GCInfoTrait_V8Console_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 211);
