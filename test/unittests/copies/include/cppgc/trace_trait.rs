// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::garbage_collected::{GarbageCollectedMixin, GarbageCollectedMixin_vtable};
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitFromInnerAddressImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::allocation_unittest::{LargeDoubleWordAligned, MovableSampledHolder};
use crate::test_::unittests::heap::cppgc::compactor_unittest::{
    CompactableGCed, CompactableHolder_1, CompactableHolder_10, CompactableHolder_3,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder_ConcurrentlyTraceable, GCedHolder_GCed, GCedHolder_GCedWithCallback,
    GCedHolder_Mixin, GCedHolder_NotConcurrentlyTraceable, NotConcurrentlyTraceable, WeakTable, WeakTableBacking,
    WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{
    LargeFinalizable, LargeNonFinalizable, NormalFinalizable, NormalNonFinalizable,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins,
};
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckMixinInConstructionBeforeInitializerList,
};
use crate::test_::unittests::heap::cppgc::heap_page_unittest::{GCed_128, GCed_131072, GCed_64, GCed_8};
use crate::test_::unittests::heap::cppgc::heap_unittest::LargeObjectGCDuringCtor;
use crate::test_::unittests::heap::cppgc::marker_unittest::{GCedWithCallback, Holder, ObjectWithEphemeronPair};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithMixin, GCedWithMixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray_Large, GCedWithInlinedArray_Small, InConstructionWithYoungRef_0, InConstructionWithYoungRef_1,
    InlinedObject_Large, InlinedObject_Large_Inner, InlinedObject_Small, InlinedObject_Small_Inner,
    NestedInConstructionWithYoungRef_0, SimpleGCedBase,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{GCed, GCed_vtable, Parent, TraceCounter};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{GCedWithMixins, LinkedNode, MutatingPrefinalizer};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{GCed_1, GCed_240, GCed_256, GCed_32};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, CompositeWithVtable, GCedMixin, GCedMixinApplication, GCedMixin_vtable, GCedWithComposite,
    GCedWithCompositeWithVtable, GCedWithCustomWeakCallback, GCedWithMultipleComposite,
    GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember_Member_GCedWithComposite,
    GCedWithMultipleMember_d124,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubClass, SuperClass, SuperClass_vtable};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{
    Child, GCedWithInlinedArray, InlinedObject, ParentWithMixinPointer,
};
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, BaseWithoutName_vtable, CompactableHolder, EphemeronContainer, EphemeronContainerBacking,
    ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithTracedReference,
    GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, WrappedData,
    WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable;
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

// *
// Trait specifying how the garbage collector processes an object of type T.
//
// Advanced users may override handling by creating a specialization for their
// type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_LargeNormalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_const_GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_const_GCedWithMembers {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_MovableSampledGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_MovableSampledHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_AlignedCustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_AllocatingFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_BaseMixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_BaseWithVirtualDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_BasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CallbackInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_981a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ad02 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Child_9c071 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Child_1a82d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ChildOfBaseWithVirtualDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ClassWithName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Cloner_Persistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Cloner_WeakPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Cloner_CrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Cloner_WeakCrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_CompactableGCed_10322 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_CompactableGCed_030be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CompactableHolder_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CompactableHolder_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CompactableHolder_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Composite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CompositeWithVtable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CustomGCed1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CustomGCed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CustomGCedFinal1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CustomGCedFinal2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_1d7c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_DefaultCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_DerivedGCed_ab124 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_DerivedGCed_999cf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_DestructionCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_DoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_DynamicallySized {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_DynamicallySizedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_EphemeronHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_f3f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_EphemeronHolderWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ExpectAtomicPause {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_LargeFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_NormalFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Foo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCInDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_128_bf677 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_128_35a75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_128_4f96f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_131072_efc93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_131072_034b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_131072_d6ab0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_1_5df5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_1_e7452 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_1_c34aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_1_6b180 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCed_240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCed_256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_32_36fb2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_32_6ca89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_32_56f95 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_64_841c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_64_a10b5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_64_20e80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCed_65536 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_8_1f846 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_8_76064 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_6eae1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_ec9ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_944e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_ab3b1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_8a879 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_421ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_ad03b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_d5067 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_f560d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_99582 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_c362d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_a780a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_7dc0e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_86cb8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_49bdb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_702b3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_9554e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedExpectSweepingOnOwningThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedHolder_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedHolder_GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedHolder_GCedWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedHolder_Mixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_6700 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedMixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedMixinApplication {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithCallback_f704c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithCallback_169d0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithCallback_3f163 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithCompositeWithVtable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithConstWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithCustomWeakCallback_a8c6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithCustomWeakCallback_6ffd1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithInConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_47d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithInlinedArray_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithInlinedArray_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithInlinedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithMembers {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithMixin_b199b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithMixin_a8ff7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithMixin_bebf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithMixin_5ba6a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithMixin_3177b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCedWithMixin_d224d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_0a99 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ba4d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithMultipleComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_2744 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_e5b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_afee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithPostConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_HeapAllocatedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Holder_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Holder_64822 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Holder_ffba5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_InConstructionWithYoungRef_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_InConstructionWithYoungRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_InheritingMixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Inner_c3c83 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_InlinedObject_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Inner_a0f52 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_InlinedObject_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_InlinedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_KeyWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_LargeDoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_e20a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_LargeObjectGCDuringCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_LargeSampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_LinkedNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Mixin_6d475 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Mixin_00262 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Mixin_b8396 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Mixin_393b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Mixin_cca97 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Mixin_2671c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_MixinInstanceWithoutTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_MixinWithInConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_MutatingPrefinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_979d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_NoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_LargeNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_NormalNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_NonTraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_NotCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_NotConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ObjectWithEphemeronPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_OtherBasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_OtherNoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Parent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ParentWithMixinPointer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_PointsBack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_RegularGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_SampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_SimpleGCed_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_SimpleGCedBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_SimpleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_SubClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_SubData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_SuperClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_TraceCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_TraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_WeakTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_WeakTableBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_WeakTableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedInherited {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ConsoleImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_BaseWithoutName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ExternalData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ExternalDataWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_69dcd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_GCed_ef84c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithDynamicName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithHeapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithTracedReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_9998 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ResetReferenceInDestructorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_ResettingPreFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Wrappable_09aaf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_Wrappable_d334f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_WrappedContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_WrappedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_WrappedWithConservativeGCInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitBase_CompactableGCed_cafbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_CompactableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_EphemeronContainer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_EphemeronContainerBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_EphemeronKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_EphemeronValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_GCedWithWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitBase_DummyWrappable {
    pub _empty: u8,
}

impl TraceTraitBase_const_GCed {
    // *
    // Accessor for retrieving a TraceDescriptor to process an object of type T.
    //
    // \param self The object to be processed.
    // \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_const_GCed_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_const_GCedWithMembers {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_const_GCedWithMembers_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_MovableSampledGCed {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_MovableSampledGCed_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_MovableSampledHolder {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_MovableSampledHolder_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_BaseMixin {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_BaseMixin_1::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Child_1a82d {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Child_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Cloner_Persistent {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Cloner_Persistent_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Cloner_WeakPersistent {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Cloner_WeakPersistent_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Cloner_CrossThreadPersistent {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Cloner_CrossThreadPersistent_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Cloner_WeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_76d3::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_CompactableGCed_10322 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_CompactableGCed_0_5aad3::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_CompactableHolder_10 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_CompactableHolder_10_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_CompactableHolder_1 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_CompactableHolder_1_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_CompactableHolder_3 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_CompactableHolder_3_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_ConcurrentlyTraceable_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_DerivedGCed_999cf {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_DerivedGCed_0_08c6f::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_DerivedGCed_ab124 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_DerivedGCed_0_a435c::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_DestructionCounter {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_DestructionCounter_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_DynamicallySizedObject {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_DynamicallySizedObject_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_EphemeronHolder {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_EphemeronHolder_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_f3f3 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_41bc::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_EphemeronHolderWithMixins {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_EphemeronHolderWithMixins_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_ExpectAtomicPause {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_ExpectAtomicPause_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Foo {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Foo_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_131072_034b5 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCed_131072_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_1_c34aa {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_1_0_98418::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_1_e7452 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_1_0_c2a40::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCed_240 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCed_240_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCed_256 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCed_256_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_8_76064 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCed_8_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_702b3 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_4e81f::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_7dc0e {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_e14c6::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_944e3 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_0c8fd::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_c362d {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_66058::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_ad03b {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_ed5a7::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_ec9ce {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_fa3b0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_a780a {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_7840e::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_99582 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_e8b44::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_d5067 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_e3553::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_49bdb {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_b33ce::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_9554e {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_e2d3a::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_8a879 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_5b340::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_86cb8 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_54eed::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedHolder_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_1180::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedHolder_GCed {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedHolder_GCed_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedHolder_GCedWithCallback {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedHolder_GCedWithCallback_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedHolder_Mixin {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedHolder_Mixin_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_6700 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_12b8::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedMixin {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedMixin_1::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCedWithCallback_f704c {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCedWithCallback_0_4787f::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCedWithCallback_3f163 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCedWithCallback_0_bec0f::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithCallbackAndChild_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithComposite {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithComposite_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithCompositeWithVtable_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithConstWeakMember {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithConstWeakMember_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCedWithCustomWeakCallback_6ffd1 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithCustomWeakCallback_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithFinalizer {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithFinalizer_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithInConstructionCallback {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithInConstructionCallback_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithInlinedArray_Large_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithInlinedArray_Small_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithMembers {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithMembers_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCedWithMixin_bebf8 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithMixin_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithMixins {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithMixins_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithMultipleComposite_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_2744 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_8804::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_e5b6 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_353f::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_afee {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_42e6::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Holder_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_4801::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Holder_ffba5 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Holder_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_InConstructionWithYoungRef_1 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_InConstructionWithYoungRef_1_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_InConstructionWithYoungRef_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_InConstructionWithYoungRef_0_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_InheritingMixin {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_InheritingMixin_1::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_KeyWithCallback {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_KeyWithCallback_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_LargeSampledObject {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_LargeSampledObject_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_LinkedNode {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_LinkedNode_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Mixin_2671c {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_Mixin_1_926ad::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Mixin_b8396 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_Mixin_1_f628f::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Mixin_6d475 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_Mixin_1_3fc73::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Mixin_cca97 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_Mixin_1_f1af3::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Mixin_393b7 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_Mixin_1_4c480::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Mixin_00262 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_Mixin_1_7f5f2::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_MixinInstanceWithoutTrace {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_MixinInstanceWithoutTrace_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_MixinWithInConstructionCallback {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_202d::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_MutatingPrefinalizer {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_MutatingPrefinalizer_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_979d {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_57b8::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_NonTraceableGCed {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_NonTraceableGCed_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_NotConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_NotConcurrentlyTraceable_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_ObjectWithEphemeronPair {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_ObjectWithEphemeronPair_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Parent {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Parent_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_PointsBack {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_PointsBack_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Large {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Large_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_SimpleGCed_16 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_SimpleGCed_16_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_Small {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_Small_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_SimpleGCedBase {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_SimpleGCedBase_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_SimpleObject {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_SimpleObject_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_SubClass {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_SubClass_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_SubData {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_SubData_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_SuperClass {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_SuperClass_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_TraceCounter {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_TraceCounter_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_TraceableGCed {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_TraceableGCed_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_WeakTableBacking {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_WeakTableBacking_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_WeakTableHolder {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_WeakTableHolder_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedBase {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedBase_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_BaseWithoutName {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_BaseWithoutName_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_ExternalDataWithJSRef_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_69dcd {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_3a4b8::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_GCed_ef84c {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_GCed_0_c5fc9::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithCppHeapExternalJSRef_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithDynamicName {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithDynamicName_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithHeapRef {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithHeapRef_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithJSRef {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithJSRef_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_ResettingPreFinalizer {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_ResettingPreFinalizer_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Wrappable_d334f {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_Wrappable_0_f0653::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_Wrappable_09aaf {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_Wrappable_0_78ee9::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_WrappedContext {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_WrappedContext_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_WrappedData {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_WrappedData_0::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitBase_CompactableGCed_cafbe {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_CompactableGCed_0_999c0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_CompactableHolder {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_CompactableHolder_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_EphemeronContainer {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_EphemeronContainer_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_EphemeronKey {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_EphemeronKey_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_EphemeronValue {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_EphemeronValue_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_GCedWithWeakMember {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitImpl_GCedWithWeakMember_0::GetTraceDescriptor(self_)
    }
}

impl TraceTraitBase_LargeNormalObject {
    // *
    // Function invoking the tracing for an object of type T.
    //
    // \param visitor The visitor to dispatch to.
    // \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_const_GCed {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCed_vtable)).Trace)(self_ as *const GCed, visitor);
    }
}

impl TraceTraitBase_const_GCedWithMembers {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMembers::Trace(self_ as *const GCedWithMembers, visitor);
    }
}

impl TraceTraitBase_MovableSampledGCed {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_MovableSampledHolder {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        MovableSampledHolder::Trace(self_ as *const MovableSampledHolder, visitor);
    }
}

impl TraceTraitBase_AlignedCustomPadding_16 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_AllocatingFinalizer {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_BaseWithVirtualDestructor {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_BasicType {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_CallbackInCtor {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_981a {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        CheckMixinInConstructionBeforeInitializerList::Trace(
            &raw const (*(self_ as *const CheckGCedWithMixinInConstructionBeforeInitializerList))
                .base_CheckMixinInConstructionBeforeInitializerList,
            visitor,
        );
    }
}

impl TraceTraitBase_ad02 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_Child_1a82d {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        Parent::Trace(self_ as *const Parent, visitor);
    }
}

impl internal_TraceTraitBase_Child_9c071 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        Child::Trace(self_ as *const Child, visitor);
    }
}

impl TraceTraitBase_ChildOfBaseWithVirtualDestructor {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_ClassWithName {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_Cloner_Persistent {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_Cloner_WeakPersistent {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_Cloner_CrossThreadPersistent {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_Cloner_WeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_CompactableGCed_10322 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableGCed::Trace(self_ as *const CompactableGCed, visitor);
    }
}

impl internal_TraceTraitBase_CompactableGCed_030be {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_CompactableHolder_10 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder_10::Trace(self_ as *const CompactableHolder_10, visitor);
    }
}

impl TraceTraitBase_CompactableHolder_1 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder_1::Trace(self_ as *const CompactableHolder_1, visitor);
    }
}

impl TraceTraitBase_CompactableHolder_3 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder_3::Trace(self_ as *const CompactableHolder_3, visitor);
    }
}

impl TraceTraitBase_Composite {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        (*(self_ as *const Composite)).Trace(visitor);
    }
}

impl TraceTraitBase_CompositeWithVtable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompositeWithVtable::Trace(self_ as *const CompositeWithVtable, visitor);
    }
}

impl TraceTraitBase_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        (*(self_ as *const ConcurrentlyTraceable)).Trace(visitor);
    }
}

impl TraceTraitBase_CustomGCed1 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_CustomGCed2 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_CustomGCedFinal1 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_CustomGCedFinal2 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_1d7c {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_CustomPadding_16 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_DefaultCompactableGCed {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_DerivedGCed_999cf {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        DerivedGCed::Trace(self_ as *const DerivedGCed, visitor);
    }
}

impl internal_TraceTraitBase_DerivedGCed_ab124 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
            visitor,
        );
    }
}

impl TraceTraitBase_DestructionCounter {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_DoubleWordAligned {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_DynamicallySized {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_DynamicallySizedObject {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_EphemeronHolder {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolder::Trace(self_ as *const EphemeronHolder, visitor);
    }
}

impl TraceTraitBase_f3f3 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolderForKeyWithCallback::Trace(self_ as *const EphemeronHolderForKeyWithCallback, visitor);
    }
}

impl TraceTraitBase_EphemeronHolderWithMixins {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronHolderWithMixins::Trace(self_ as *const EphemeronHolderWithMixins, visitor);
    }
}

impl TraceTraitBase_ExpectAtomicPause {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_LargeFinalizable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        LargeFinalizable::Trace(self_ as *const LargeFinalizable, visitor);
    }
}

impl TraceTraitBase_NormalFinalizable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        NormalFinalizable::Trace(self_ as *const NormalFinalizable, visitor);
    }
}

impl TraceTraitBase_Foo {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCInDestructor {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_128_35a75 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCed_128::Trace(self_ as *const GCed_128, visitor);
    }
}

impl internal_TraceTraitBase_GCed_128_bf677 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_128,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_128_4f96f {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_131072_034b5 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCed_131072::Trace(self_ as *const GCed_131072, visitor);
    }
}

impl internal_TraceTraitBase_GCed_131072_efc93 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_131072,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_131072_d6ab0 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_1_e7452 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCed_1::Trace(self_ as *const GCed_1, visitor);
    }
}

impl internal_TraceTraitBase_GCed_1_6b180 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_1::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_1,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_1_5df5c {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_1_c34aa {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCed_240 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCed_240::Trace(self_ as *const GCed_240, visitor);
    }
}

impl TraceTraitBase_GCed_256 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCed_256::Trace(self_ as *const GCed_256, visitor);
    }
}

impl internal_TraceTraitBase_GCed_32_36fb2 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCed_32::Trace(self_ as *const GCed_32, visitor);
    }
}

impl internal_TraceTraitBase_GCed_32_6ca89 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_32::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed_32,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_32_56f95 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_64_a10b5 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCed_64::Trace(self_ as *const GCed_64, visitor);
    }
}

impl internal_TraceTraitBase_GCed_64_20e80 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_64::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_64,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_64_841c3 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCed_65536 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_8_76064 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCed_8::Trace(self_ as *const GCed_8, visitor);
    }
}

impl internal_TraceTraitBase_GCed_8_1f846 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_8::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_8,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_ad03b {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_702b3 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::marker_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_ec9ce {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_86cb8 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_a780a {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCed_vtable)).Trace)(
            self_ as *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_944e3 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCed_vtable)).Trace)(self_ as *const GCed, visitor);
    }
}

impl internal_TraceTraitBase_GCed_f560d {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_8a879 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const crate::test_::unittests::heap::cppgc::member_unittest::GCed_vtable)).Trace)(
            self_ as *const crate::test_::unittests::heap::cppgc::member_unittest::GCed,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_49bdb {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_99582 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_6eae1 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_ab3b1 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_7dc0e {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_c362d {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_421ec {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_9554e {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitBase_GCed_d5067 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCedExpectSweepingOnOwningThread {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCedHolder_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder_ConcurrentlyTraceable::Trace(self_ as *const GCedHolder_ConcurrentlyTraceable, visitor);
    }
}

impl TraceTraitBase_GCedHolder_GCed {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder_GCed::Trace(self_ as *const GCedHolder_GCed, visitor);
    }
}

impl TraceTraitBase_GCedHolder_GCedWithCallback {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder_GCedWithCallback::Trace(self_ as *const GCedHolder_GCedWithCallback, visitor);
    }
}

impl TraceTraitBase_GCedHolder_Mixin {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder_Mixin::Trace(self_ as *const GCedHolder_Mixin, visitor);
    }
}

impl TraceTraitBase_6700 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedHolder_NotConcurrentlyTraceable::Trace(self_ as *const GCedHolder_NotConcurrentlyTraceable, visitor);
    }
}

impl TraceTraitBase_GCedMixin {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const GCedMixin_vtable)).Trace)(self_ as *const GCedMixin, visitor);
    }
}

impl TraceTraitBase_GCedMixinApplication {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedMixinApplication::Trace(self_ as *const GCedMixinApplication, visitor);
    }
}

impl internal_TraceTraitBase_GCedWithCallback_f704c {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCallback::Trace(self_ as *const GCedWithCallback, visitor);
    }
}

impl internal_TraceTraitBase_GCedWithCallback_3f163 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCedWithCallback_169d0 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCallbackAndChild::Trace(self_ as *const GCedWithCallbackAndChild, visitor);
    }
}

impl TraceTraitBase_GCedWithComposite {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithComposite::Trace(self_ as *const GCedWithComposite, visitor);
    }
}

impl TraceTraitBase_GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCompositeWithVtable::Trace(self_ as *const GCedWithCompositeWithVtable, visitor);
    }
}

impl TraceTraitBase_GCedWithConstWeakMember {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithConstWeakMember::Trace(self_ as *const GCedWithConstWeakMember, visitor);
    }
}

impl internal_TraceTraitBase_GCedWithCustomWeakCallback_a8c6b {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCustomWeakCallback::Trace(self_ as *const GCedWithCustomWeakCallback, visitor);
    }
}

impl internal_TraceTraitBase_GCedWithCustomWeakCallback_6ffd1 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
            visitor,
        );
    }
}

impl TraceTraitBase_GCedWithDestructor {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithDestructor::Trace(self_ as *const GCedWithDestructor, visitor);
    }
}

impl TraceTraitBase_GCedWithFinalizer {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCedWithInConstructionCallback {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_47d1 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithDestructor::Trace(self_ as *const GCedWithDestructor, visitor);
    }
}

impl TraceTraitBase_GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithInlinedArray_Large::Trace(self_ as *const GCedWithInlinedArray_Large, visitor);
    }
}

impl TraceTraitBase_GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithInlinedArray_Small::Trace(self_ as *const GCedWithInlinedArray_Small, visitor);
    }
}

impl TraceTraitBase_GCedWithInlinedArray {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithInlinedArray::Trace(self_ as *const GCedWithInlinedArray, visitor);
    }
}

impl TraceTraitBase_GCedWithMembers {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMembers::Trace(self_ as *const GCedWithMembers, visitor);
    }
}

impl internal_TraceTraitBase_GCedWithMixin_d224d {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMixin::Trace(self_ as *const GCedWithMixin, visitor);
    }
}

impl internal_TraceTraitBase_GCedWithMixin_a8ff7 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCedWithMixin_b199b {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::Trace(
            &raw const (*(self_
                as *const crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin))
                .base
                .base,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCedWithMixin_3177b {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCedWithMixin::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCedWithMixin,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCedWithMixin_bebf8 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::Trace(
            &raw const (*(self_ as *const crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin))
                .base
                .base,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCedWithMixin_5ba6a {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(&raw const (*(self_
            as *const crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin))
            .base_Mixin
            .base as *const *const GarbageCollectedMixin_vtable))
            .Trace)(
            &raw const (*(self_
                as *const crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin))
                .base_Mixin
                .base,
            visitor,
        );
    }
}

impl TraceTraitBase_0a99 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMixinWithInConstructionCallback::Trace(
            self_ as *const GCedWithMixinWithInConstructionCallback,
            visitor,
        );
    }
}

impl TraceTraitBase_ba4d {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase_GCedWithMixins {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GarbageCollectedMixin::Trace(&raw const (*(self_ as *const GCedWithMixins)).base.base.base, visitor);
    }
}

impl TraceTraitBase_GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleComposite::Trace(self_ as *const GCedWithMultipleComposite, visitor);
    }
}

impl TraceTraitBase_2744 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleCompositeUninitializedVtable::Trace(
            self_ as *const GCedWithMultipleCompositeUninitializedVtable,
            visitor,
        );
    }
}

impl TraceTraitBase_e5b6 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleMember_Member_GCedWithComposite::Trace(
            self_ as *const GCedWithMultipleMember_Member_GCedWithComposite,
            visitor,
        );
    }
}

impl TraceTraitBase_afee {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithMultipleMember_d124::Trace(self_ as *const GCedWithMultipleMember_d124, visitor);
    }
}

impl TraceTraitBase_GCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed,
            visitor,
        );
    }
}

impl TraceTraitBase_HeapAllocatedArray {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_Holder_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        Holder_GCedWithCallbackAndChild::Trace(self_ as *const Holder_GCedWithCallbackAndChild, visitor);
    }
}

impl internal_TraceTraitBase_Holder_ffba5 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        Holder::Trace(self_ as *const Holder, visitor);
    }
}

impl internal_TraceTraitBase_Holder_64822 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_InConstructionWithYoungRef_1 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        InConstructionWithYoungRef_1::Trace(self_ as *const InConstructionWithYoungRef_1, visitor);
    }
}

impl TraceTraitBase_InConstructionWithYoungRef_0 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        InConstructionWithYoungRef_0::Trace(self_ as *const InConstructionWithYoungRef_0, visitor);
    }
}

impl internal_TraceTraitBase_Inner_c3c83 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject_Large_Inner::Trace(self_ as *const InlinedObject_Large_Inner, visitor);
    }
}

impl TraceTraitBase_InlinedObject_Large {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject_Large::Trace(self_ as *const InlinedObject_Large, visitor);
    }
}

impl internal_TraceTraitBase_Inner_a0f52 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject_Small_Inner::Trace(self_ as *const InlinedObject_Small_Inner, visitor);
    }
}

impl TraceTraitBase_InlinedObject_Small {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject_Small::Trace(self_ as *const InlinedObject_Small, visitor);
    }
}

impl TraceTraitBase_InlinedObject {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        InlinedObject::Trace(self_ as *const InlinedObject, visitor);
    }
}

impl TraceTraitBase_KeyWithCallback {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_LargeDoubleWordAligned {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        LargeDoubleWordAligned::Trace(self_ as *const LargeDoubleWordAligned, visitor);
    }
}

impl TraceTraitBase_e20a {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_LargeObjectGCDuringCtor {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        LargeObjectGCDuringCtor::Trace(self_ as *const LargeObjectGCDuringCtor, visitor);
    }
}

impl TraceTraitBase_LargeSampledObject {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_LinkedNode {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        LinkedNode::Trace(self_ as *const LinkedNode, visitor);
    }
}

impl TraceTraitBase_MixinInstanceWithoutTrace {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedMixin::Trace(self_ as *const GCedMixin, visitor);
    }
}

impl TraceTraitBase_MutatingPrefinalizer {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        MutatingPrefinalizer::Trace(self_ as *const MutatingPrefinalizer, visitor);
    }
}

impl TraceTraitBase_979d {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        NestedInConstructionWithYoungRef_0::Trace(self_ as *const NestedInConstructionWithYoungRef_0, visitor);
    }
}

impl TraceTraitBase_NoName {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        NoName::Trace(self_ as *const NoName, visitor);
    }
}

impl TraceTraitBase_LargeNonFinalizable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        LargeNonFinalizable::Trace(self_ as *const LargeNonFinalizable, visitor);
    }
}

impl TraceTraitBase_NormalNonFinalizable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        NormalNonFinalizable::Trace(self_ as *const NormalNonFinalizable, visitor);
    }
}

impl TraceTraitBase_NonTraceableGCed {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        NonTraceableGCed::Trace(self_ as *const NonTraceableGCed, visitor);
    }
}

impl TraceTraitBase_NotCompactableGCed {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_NotConcurrentlyTraceable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        NotConcurrentlyTraceable::Trace(self_ as *const NotConcurrentlyTraceable, visitor);
    }
}

impl TraceTraitBase_ObjectWithEphemeronPair {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ObjectWithEphemeronPair::Trace(self_ as *const ObjectWithEphemeronPair, visitor);
    }
}

impl TraceTraitBase_OtherBasicType {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_OtherNoName {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        OtherNoName::Trace(self_ as *const OtherNoName, visitor);
    }
}

impl TraceTraitBase_Parent {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        Parent::Trace(self_ as *const Parent, visitor);
    }
}

impl TraceTraitBase_ParentWithMixinPointer {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ParentWithMixinPointer::Trace(self_ as *const ParentWithMixinPointer, visitor);
    }
}

impl TraceTraitBase_PointsBack {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        PointsBack::Trace(self_ as *const PointsBack, visitor);
    }
}

impl TraceTraitBase_RegularGCed {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_SampledObject {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_Large {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::Trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase_SimpleGCed_16 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::Trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase_Small {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::Trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase_SimpleGCedBase {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        SimpleGCedBase::Trace(self_ as *const SimpleGCedBase, visitor);
    }
}

impl TraceTraitBase_SimpleObject {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_SubClass {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        SubClass::Trace(self_ as *const SubClass, visitor);
    }
}

impl TraceTraitBase_SubData {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_SuperClass {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const SuperClass_vtable)).Trace)(self_ as *const SuperClass, visitor);
    }
}

impl TraceTraitBase_TraceCounter {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        TraceCounter::Trace(self_ as *const TraceCounter, visitor);
    }
}

impl TraceTraitBase_TraceableGCed {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        TraceableGCed::Trace(self_ as *const TraceableGCed, visitor);
    }
}

impl TraceTraitBase_WeakTable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        WeakTable::Trace(self_ as *const WeakTable, visitor);
    }
}

impl TraceTraitBase_WeakTableBacking {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        WeakTableBacking::Trace(self_ as *const WeakTableBacking, visitor);
    }
}

impl TraceTraitBase_WeakTableHolder {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        WeakTableHolder::Trace(self_ as *const WeakTableHolder, visitor);
    }
}

impl TraceTraitBase_GCedBase {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCedInherited {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_ConsoleImpl {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ConsoleImpl::Trace(self_ as *const ConsoleImpl, visitor);
    }
}

impl TraceTraitBase_BaseWithoutName {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ((**(self_ as *const *const BaseWithoutName_vtable)).Trace)(self_ as *const BaseWithoutName, visitor);
    }
}

impl TraceTraitBase_ExternalData {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ExternalDataWithJSRef::Trace(self_ as *const ExternalDataWithJSRef, visitor);
    }
}

impl internal_TraceTraitBase_GCed_ef84c {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            visitor,
        );
    }
}

impl internal_TraceTraitBase_GCed_69dcd {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithCppHeapExternalJSRef::Trace(self_ as *const GCedWithCppHeapExternalJSRef, visitor);
    }
}

impl TraceTraitBase_GCedWithDynamicName {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithDynamicName::Trace(self_ as *const GCedWithDynamicName, visitor);
    }
}

impl TraceTraitBase_GCedWithHeapRef {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithHeapRef::Trace(self_ as *const GCedWithHeapRef, visitor);
    }
}

impl TraceTraitBase_GCedWithJSRef {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithJSRef::Trace(self_ as *const GCedWithJSRef, visitor);
    }
}

impl TraceTraitBase_GCedWithTracedReference {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithTracedReference::Trace(self_ as *const GCedWithTracedReference, visitor);
    }
}

impl TraceTraitBase_9998 {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        InConstructionObjectReferringToGlobalHandle::Trace(
            self_ as *const InConstructionObjectReferringToGlobalHandle,
            visitor,
        );
    }
}

impl TraceTraitBase_ResetReferenceInDestructorObject {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ResetReferenceInDestructorObject::Trace(self_ as *const ResetReferenceInDestructorObject, visitor);
    }
}

impl TraceTraitBase_ResettingPreFinalizer {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        ResettingPreFinalizer::Trace(self_ as *const ResettingPreFinalizer, visitor);
    }
}

impl internal_TraceTraitBase_Wrappable_09aaf {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        Wrappable::Trace(self_ as *const Wrappable, visitor);
    }
}

impl internal_TraceTraitBase_Wrappable_d334f {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable::Trace(
            self_ as *const crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable,
            visitor,
        );
    }
}

impl TraceTraitBase_WrappedContext {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedContext::Trace(self_ as *const WrappedContext, visitor);
    }
}

impl TraceTraitBase_WrappedData {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedData::Trace(self_ as *const WrappedData, visitor);
    }
}

impl TraceTraitBase_WrappedWithConservativeGCInCtor {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        WrappedWithConservativeGCInCtor::Trace(self_ as *const WrappedWithConservativeGCInCtor, visitor);
    }
}

impl internal_TraceTraitBase_CompactableGCed_cafbe {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_CompactableHolder {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        CompactableHolder::Trace(self_ as *const CompactableHolder, visitor);
    }
}

impl TraceTraitBase_EphemeronContainer {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronContainer::Trace(self_ as *const EphemeronContainer, visitor);
    }
}

impl TraceTraitBase_EphemeronContainerBacking {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        EphemeronContainerBacking::Trace(self_ as *const EphemeronContainerBacking, visitor);
    }
}

impl TraceTraitBase_EphemeronKey {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_EphemeronValue {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase_GCedWithWeakMember {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        GCedWithWeakMember::Trace(self_ as *const GCedWithWeakMember, visitor);
    }
}

impl TraceTraitBase_DummyWrappable {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        DummyWrappable::Trace(self_ as *const DummyWrappable, visitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_const_GCed_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_const_GCedWithMembers_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_MovableSampledGCed_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_MovableSampledHolder_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Child_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Cloner_Persistent_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Cloner_WeakPersistent_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Cloner_CrossThreadPersistent_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_76d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_CompactableGCed_0_5aad3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_CompactableHolder_10_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_CompactableHolder_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_CompactableHolder_3_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_ConcurrentlyTraceable_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_DerivedGCed_0_a435c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_DerivedGCed_0_08c6f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_DestructionCounter_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_DynamicallySizedObject_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_EphemeronHolder_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_41bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_EphemeronHolderWithMixins_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_ExpectAtomicPause_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Foo_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_7840e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_54eed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_e8b44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_5b340 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_fa3b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_4e81f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_b33ce {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_66058 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_ed5a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_e14c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_e3553 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_e2d3a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_0c8fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCed_131072_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_1_0_98418 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_1_0_c2a40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCed_240_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCed_256_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCed_8_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_1180 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedHolder_GCed_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedHolder_GCedWithCallback_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedHolder_Mixin_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_12b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCedWithCallback_0_bec0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCedWithCallback_0_4787f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithCallbackAndChild_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithComposite_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithCompositeWithVtable_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithConstWeakMember_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithCustomWeakCallback_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithFinalizer_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithInConstructionCallback_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithInlinedArray_Large_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithInlinedArray_Small_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithMembers_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithMixin_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithMixins_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithMultipleComposite_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_8804 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_353f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_42e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Holder_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_4801 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_InConstructionWithYoungRef_1_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_InConstructionWithYoungRef_0_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_KeyWithCallback_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_LargeSampledObject_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_LinkedNode_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_MixinInstanceWithoutTrace_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_MutatingPrefinalizer_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_57b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_NonTraceableGCed_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_NotConcurrentlyTraceable_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_ObjectWithEphemeronPair_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Parent_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_PointsBack_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Large_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_SimpleGCed_16_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_Small_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_SimpleGCedBase_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_SimpleObject_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_SubClass_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_SubData_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_SuperClass_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_TraceCounter_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_TraceableGCed_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_WeakTableBacking_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_WeakTableHolder_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedBase_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_BaseWithoutName_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_ExternalDataWithJSRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_3a4b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_GCed_0_c5fc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithCppHeapExternalJSRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithDynamicName_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithHeapRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithJSRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_ResettingPreFinalizer_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_Wrappable_0_78ee9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_Wrappable_0_f0653 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_WrappedContext_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_WrappedData_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_CompactableGCed_0_999c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_CompactableHolder_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_EphemeronContainer_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_EphemeronKey_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_EphemeronValue_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedWithWeakMember_0 {
    pub _empty: u8,
}

impl TraceTraitImpl_const_GCed_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_const_GCed::Trace) }
    }
}

impl TraceTraitImpl_const_GCedWithMembers_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_const_GCedWithMembers::Trace) }
    }
}

impl TraceTraitImpl_MovableSampledGCed_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_MovableSampledGCed::Trace) }
    }
}

impl TraceTraitImpl_MovableSampledHolder_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_MovableSampledHolder::Trace) }
    }
}

impl TraceTraitImpl_Child_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_Child_1a82d::Trace) }
    }
}

impl TraceTraitImpl_Cloner_Persistent_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_Cloner_Persistent::Trace) }
    }
}

impl TraceTraitImpl_Cloner_WeakPersistent_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_Cloner_WeakPersistent::Trace) }
    }
}

impl TraceTraitImpl_Cloner_CrossThreadPersistent_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_Cloner_CrossThreadPersistent::Trace),
        }
    }
}

impl TraceTraitImpl_76d3 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_Cloner_WeakCrossThreadPersistent::Trace),
        }
    }
}

impl internal_TraceTraitImpl_CompactableGCed_0_5aad3 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(internal_TraceTraitBase_CompactableGCed_10322::Trace),
        }
    }
}

impl TraceTraitImpl_CompactableHolder_10_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_CompactableHolder_10::Trace) }
    }
}

impl TraceTraitImpl_CompactableHolder_1_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_CompactableHolder_1::Trace) }
    }
}

impl TraceTraitImpl_CompactableHolder_3_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_CompactableHolder_3::Trace) }
    }
}

impl TraceTraitImpl_ConcurrentlyTraceable_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_ConcurrentlyTraceable::Trace) }
    }
}

impl internal_TraceTraitImpl_DerivedGCed_0_a435c {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_DerivedGCed_ab124::Trace) }
    }
}

impl internal_TraceTraitImpl_DerivedGCed_0_08c6f {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_DerivedGCed_999cf::Trace) }
    }
}

impl TraceTraitImpl_DestructionCounter_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_DestructionCounter::Trace) }
    }
}

impl TraceTraitImpl_DynamicallySizedObject_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_DynamicallySizedObject::Trace) }
    }
}

impl TraceTraitImpl_EphemeronHolder_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_EphemeronHolder::Trace) }
    }
}

impl TraceTraitImpl_41bc {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_f3f3::Trace) }
    }
}

impl TraceTraitImpl_EphemeronHolderWithMixins_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_EphemeronHolderWithMixins::Trace) }
    }
}

impl TraceTraitImpl_ExpectAtomicPause_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_ExpectAtomicPause::Trace) }
    }
}

impl TraceTraitImpl_Foo_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_Foo::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_b33ce {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_49bdb::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_e8b44 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_99582::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_4e81f {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_702b3::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_5b340 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_8a879::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_0c8fd {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_944e3::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_fa3b0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_ec9ce::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_e14c6 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_7dc0e::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_66058 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_c362d::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_ed5a7 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_ad03b::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_e2d3a {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_9554e::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_7840e {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_a780a::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_e3553 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_d5067::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_54eed {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_86cb8::Trace) }
    }
}

impl TraceTraitImpl_GCed_131072_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_131072_034b5::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_1_0_98418 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_1_c34aa::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_1_0_c2a40 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_1_e7452::Trace) }
    }
}

impl TraceTraitImpl_GCed_240_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCed_240::Trace) }
    }
}

impl TraceTraitImpl_GCed_256_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCed_256::Trace) }
    }
}

impl TraceTraitImpl_GCed_8_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_8_76064::Trace) }
    }
}

impl TraceTraitImpl_1180 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_GCedHolder_ConcurrentlyTraceable::Trace),
        }
    }
}

impl TraceTraitImpl_GCedHolder_GCed_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedHolder_GCed::Trace) }
    }
}

impl TraceTraitImpl_GCedHolder_GCedWithCallback_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_GCedHolder_GCedWithCallback::Trace),
        }
    }
}

impl TraceTraitImpl_GCedHolder_Mixin_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedHolder_Mixin::Trace) }
    }
}

impl TraceTraitImpl_12b8 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_6700::Trace) }
    }
}

impl internal_TraceTraitImpl_GCedWithCallback_0_4787f {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(internal_TraceTraitBase_GCedWithCallback_f704c::Trace),
        }
    }
}

impl internal_TraceTraitImpl_GCedWithCallback_0_bec0f {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(internal_TraceTraitBase_GCedWithCallback_3f163::Trace),
        }
    }
}

impl TraceTraitImpl_GCedWithCallbackAndChild_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithCallbackAndChild::Trace) }
    }
}

impl TraceTraitImpl_GCedWithComposite_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithComposite::Trace) }
    }
}

impl TraceTraitImpl_GCedWithCompositeWithVtable_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_GCedWithCompositeWithVtable::Trace),
        }
    }
}

impl TraceTraitImpl_GCedWithConstWeakMember_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithConstWeakMember::Trace) }
    }
}

impl TraceTraitImpl_GCedWithCustomWeakCallback_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(internal_TraceTraitBase_GCedWithCustomWeakCallback_6ffd1::Trace),
        }
    }
}

impl TraceTraitImpl_GCedWithFinalizer_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithFinalizer::Trace) }
    }
}

impl TraceTraitImpl_GCedWithInConstructionCallback_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_GCedWithInConstructionCallback::Trace),
        }
    }
}

impl TraceTraitImpl_GCedWithInlinedArray_Large_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithInlinedArray_Large::Trace) }
    }
}

impl TraceTraitImpl_GCedWithInlinedArray_Small_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithInlinedArray_Small::Trace) }
    }
}

impl TraceTraitImpl_GCedWithMembers_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithMembers::Trace) }
    }
}

impl TraceTraitImpl_GCedWithMixin_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(internal_TraceTraitBase_GCedWithMixin_bebf8::Trace),
        }
    }
}

impl TraceTraitImpl_GCedWithMixins_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithMixins::Trace) }
    }
}

impl TraceTraitImpl_GCedWithMultipleComposite_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithMultipleComposite::Trace) }
    }
}

impl TraceTraitImpl_8804 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_2744::Trace) }
    }
}

impl TraceTraitImpl_353f {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_e5b6::Trace) }
    }
}

impl TraceTraitImpl_42e6 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_afee::Trace) }
    }
}

impl TraceTraitImpl_Holder_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_Holder_ffba5::Trace) }
    }
}

impl TraceTraitImpl_4801 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_Holder_GCedWithCallbackAndChild::Trace),
        }
    }
}

impl TraceTraitImpl_InConstructionWithYoungRef_1_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_InConstructionWithYoungRef_1::Trace),
        }
    }
}

impl TraceTraitImpl_InConstructionWithYoungRef_0_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_InConstructionWithYoungRef_0::Trace),
        }
    }
}

impl TraceTraitImpl_KeyWithCallback_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_KeyWithCallback::Trace) }
    }
}

impl TraceTraitImpl_LargeSampledObject_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_LargeSampledObject::Trace) }
    }
}

impl TraceTraitImpl_LinkedNode_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_LinkedNode::Trace) }
    }
}

impl TraceTraitImpl_MixinInstanceWithoutTrace_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_MixinInstanceWithoutTrace::Trace) }
    }
}

impl TraceTraitImpl_MutatingPrefinalizer_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_MutatingPrefinalizer::Trace) }
    }
}

impl TraceTraitImpl_57b8 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_979d::Trace) }
    }
}

impl TraceTraitImpl_NonTraceableGCed_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_NonTraceableGCed::Trace) }
    }
}

impl TraceTraitImpl_NotConcurrentlyTraceable_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_NotConcurrentlyTraceable::Trace) }
    }
}

impl TraceTraitImpl_ObjectWithEphemeronPair_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_ObjectWithEphemeronPair::Trace) }
    }
}

impl TraceTraitImpl_Parent_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_Parent::Trace) }
    }
}

impl TraceTraitImpl_PointsBack_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_PointsBack::Trace) }
    }
}

impl TraceTraitImpl_Large_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_Large::Trace) }
    }
}

impl TraceTraitImpl_SimpleGCed_16_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_SimpleGCed_16::Trace) }
    }
}

impl TraceTraitImpl_Small_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_Small::Trace) }
    }
}

impl TraceTraitImpl_SimpleGCedBase_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_SimpleGCedBase::Trace) }
    }
}

impl TraceTraitImpl_SimpleObject_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_SimpleObject::Trace) }
    }
}

impl TraceTraitImpl_SubClass_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_SubClass::Trace) }
    }
}

impl TraceTraitImpl_SubData_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_SubData::Trace) }
    }
}

impl TraceTraitImpl_SuperClass_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_SuperClass::Trace) }
    }
}

impl TraceTraitImpl_TraceCounter_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_TraceCounter::Trace) }
    }
}

impl TraceTraitImpl_TraceableGCed_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_TraceableGCed::Trace) }
    }
}

impl TraceTraitImpl_WeakTableBacking_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_WeakTableBacking::Trace) }
    }
}

impl TraceTraitImpl_WeakTableHolder_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_WeakTableHolder::Trace) }
    }
}

impl TraceTraitImpl_GCedBase_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedBase::Trace) }
    }
}

impl TraceTraitImpl_BaseWithoutName_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_BaseWithoutName::Trace) }
    }
}

impl TraceTraitImpl_ExternalDataWithJSRef_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_ExternalDataWithJSRef::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_c5fc9 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_ef84c::Trace) }
    }
}

impl internal_TraceTraitImpl_GCed_0_3a4b8 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_GCed_69dcd::Trace) }
    }
}

impl TraceTraitImpl_GCedWithCppHeapExternalJSRef_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase_GCedWithCppHeapExternalJSRef::Trace),
        }
    }
}

impl TraceTraitImpl_GCedWithDynamicName_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithDynamicName::Trace) }
    }
}

impl TraceTraitImpl_GCedWithHeapRef_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithHeapRef::Trace) }
    }
}

impl TraceTraitImpl_GCedWithJSRef_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithJSRef::Trace) }
    }
}

impl TraceTraitImpl_ResettingPreFinalizer_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_ResettingPreFinalizer::Trace) }
    }
}

impl internal_TraceTraitImpl_Wrappable_0_f0653 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_Wrappable_d334f::Trace) }
    }
}

impl internal_TraceTraitImpl_Wrappable_0_78ee9 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(internal_TraceTraitBase_Wrappable_09aaf::Trace) }
    }
}

impl TraceTraitImpl_WrappedContext_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_WrappedContext::Trace) }
    }
}

impl TraceTraitImpl_WrappedData_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_WrappedData::Trace) }
    }
}

impl internal_TraceTraitImpl_CompactableGCed_0_999c0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(internal_TraceTraitBase_CompactableGCed_cafbe::Trace),
        }
    }
}

impl TraceTraitImpl_CompactableHolder_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_CompactableHolder::Trace) }
    }
}

impl TraceTraitImpl_EphemeronContainer_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_EphemeronContainer::Trace) }
    }
}

impl TraceTraitImpl_EphemeronKey_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_EphemeronKey::Trace) }
    }
}

impl TraceTraitImpl_EphemeronValue_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_EphemeronValue::Trace) }
    }
}

impl TraceTraitImpl_GCedWithWeakMember_0 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase_GCedWithWeakMember::Trace) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_BaseMixin_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_GCedMixin_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_InheritingMixin_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_Mixin_1_f628f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_Mixin_1_926ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_Mixin_1_f1af3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_Mixin_1_7f5f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_Mixin_1_4c480 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TraceTraitImpl_Mixin_1_3fc73 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitImpl_202d {
    pub _empty: u8,
}

impl TraceTraitImpl_BaseMixin_1 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl TraceTraitImpl_GCedMixin_1 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl TraceTraitImpl_InheritingMixin_1 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitImpl_Mixin_1_926ad {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitImpl_Mixin_1_f628f {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitImpl_Mixin_1_3fc73 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitImpl_Mixin_1_f1af3 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitImpl_Mixin_1_4c480 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl internal_TraceTraitImpl_Mixin_1_7f5f2 {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}

impl TraceTraitImpl_202d {
    #[inline]
    pub unsafe fn GetTraceDescriptor(self_: *const rt::c_void) -> TraceDescriptor {
        TraceTraitFromInnerAddressImpl::GetTraceDescriptor(self_)
    }
}
