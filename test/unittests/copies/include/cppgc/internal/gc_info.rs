// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{GCInfo, GCInfoTableSection, gc_info_section};

// Trait determines how the garbage collector treats objects wrt. to traversing,
// finalization, and naming.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_LargeNormalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_MovableSampledGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_MovableSampledHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_AlignedCustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_AllocatingFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_BaseWithVirtualDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_BasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CallbackInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_88e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_023f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_Child_274cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_Child_8a190 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ChildOfBaseWithVirtualDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ClassWithName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Cloner_Persistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Cloner_WeakPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Cloner_CrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Cloner_WeakCrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_CompactableGCed_7af3a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_CompactableGCed_f0fe0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CompactableHolder_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CompactableHolder_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CompactableHolder_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CustomGCed1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CustomGCed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CustomGCedFinal1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CustomGCedFinal2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_f626 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_DefaultCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_DerivedGCed_4249a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_DerivedGCed_4b740 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_DestructionCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_DoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_DynamicallySized {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_DynamicallySizedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_EphemeronHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_e78c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_EphemeronHolderWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ExpectAtomicPause {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_LargeFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_NormalFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Foo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCInDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_128_8ee88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_128_55d89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_128_4fb92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_131072_c0e48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_131072_0a1d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_131072_420ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_1_482ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_1_3c650 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_1_b52b8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_1_1f132 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCed_240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCed_256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_32_b1c8c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_32_afcba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_32_85729 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_64_b7952 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_64_81e5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_64_8a1ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCed_65536 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_8_9322b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_8_be4bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_3c8b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_35f66 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_e3284 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_5792a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_ddef3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_5f2e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_147de {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_ade24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_2643c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_87fe5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_8a6c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_3ec31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_e39b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_fcd45 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_44022 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_62c41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_14f1d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedExpectSweepingOnOwningThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedHolder_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedHolder_GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedHolder_GCedWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedHolder_Mixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_bdf1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedMixinApplication {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithCallback_4041e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithCallback_2783e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithCallback_753e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithCompositeWithVtable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithConstWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithCustomWeakCallback_29956 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithCustomWeakCallback_ecd42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithInConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_235a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithInlinedArray_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithInlinedArray_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithInlinedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithMembers {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithMixin_c1cd0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithMixin_93347 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithMixin_5566f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithMixin_1ed14 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithMixin_ac212 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCedWithMixin_c9c5b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_e6c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ca54 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithMultipleComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_723b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_77e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_0415 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithPostConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_HeapAllocatedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Holder_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_Holder_c5eb4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_Holder_0389d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_InConstructionWithYoungRef_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_InConstructionWithYoungRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_KeyWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_LargeDoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_a54a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_LargeObjectGCDuringCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_LargeSampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_LinkedNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_MixinInstanceWithoutTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_MutatingPrefinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_43bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_NoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_LargeNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_NormalNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_NonTraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_NotCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_NotConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ObjectWithEphemeronPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_OtherBasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_OtherNoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ParentWithMixinPointer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_PointsBack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_RegularGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_SampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_SimpleGCed_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_SimpleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_SubClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_SubData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_SuperClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_TraceCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_TraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_WeakTableBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_WeakTableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedInherited {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ConsoleImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_BaseWithoutName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ExternalData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ExternalDataWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_ec213 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_GCed_57741 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithDynamicName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithHeapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithTracedReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_950c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ResetReferenceInDestructorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_ResettingPreFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_Wrappable_a220b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_Wrappable_c7aff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_WrappedContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_WrappedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_WrappedWithConservativeGCInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GCInfoTrait_CompactableGCed_44718 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_CompactableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_EphemeronContainer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_EphemeronContainerBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_EphemeronKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_EphemeronValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_GCedWithWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInfoTrait_DummyWrappable {
    pub _empty: u8,
}

impl GCInfoTrait_LargeNormalObject {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeNormalObject_gc_info.p()) }
}

impl GCInfoTrait_MovableSampledGCed {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_MovableSampledGCed_gc_info.p()) }
}

impl GCInfoTrait_MovableSampledHolder {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_MovableSampledHolder_gc_info.p()) }
}

impl GCInfoTrait_AlignedCustomPadding_16 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_AlignedCustomPadding_16_gc_info.p()) }
}

impl GCInfoTrait_AllocatingFinalizer {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_AllocatingFinalizer_gc_info.p()) }
}

impl GCInfoTrait_BaseWithVirtualDestructor {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_BaseWithVirtualDestructor_gc_info.p()) }
}

impl GCInfoTrait_BasicType {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_BasicType_gc_info.p()) }
}

impl GCInfoTrait_CallbackInCtor {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CallbackInCtor_gc_info.p()) }
}

impl GCInfoTrait_88e8 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_88e8_gc_info.p()) }
}

impl GCInfoTrait_023f {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_023f_gc_info.p()) }
}

impl internal_GCInfoTrait_Child_274cb {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_Child_gc_info_5e903.p()) }
}

impl internal_GCInfoTrait_Child_8a190 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_Child_gc_info_9308f.p()) }
}

impl GCInfoTrait_ChildOfBaseWithVirtualDestructor {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ChildOfBaseWithVirtualDestructor_gc_info.p()) }
}

impl GCInfoTrait_ClassWithName {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ClassWithName_gc_info.p()) }
}

impl GCInfoTrait_Cloner_Persistent {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Cloner_Persistent_gc_info.p()) }
}

impl GCInfoTrait_Cloner_WeakPersistent {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Cloner_WeakPersistent_gc_info.p()) }
}

impl GCInfoTrait_Cloner_CrossThreadPersistent {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Cloner_CrossThreadPersistent_gc_info.p()) }
}

impl GCInfoTrait_Cloner_WeakCrossThreadPersistent {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Cloner_WeakCrossThreadPersistent_gc_info.p()) }
}

impl internal_GCInfoTrait_CompactableGCed_f0fe0 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_CompactableGCed_gc_info_e19a4.p()) }
}

impl internal_GCInfoTrait_CompactableGCed_7af3a {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_CompactableGCed_gc_info_fb5b3.p()) }
}

impl GCInfoTrait_CompactableHolder_10 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CompactableHolder_10_gc_info.p()) }
}

impl GCInfoTrait_CompactableHolder_1 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CompactableHolder_1_gc_info.p()) }
}

impl GCInfoTrait_CompactableHolder_3 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CompactableHolder_3_gc_info.p()) }
}

impl GCInfoTrait_ConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ConcurrentlyTraceable_gc_info.p()) }
}

impl GCInfoTrait_CustomGCed1 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomGCed1_gc_info.p()) }
}

impl GCInfoTrait_CustomGCed2 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomGCed2_gc_info.p()) }
}

impl GCInfoTrait_CustomGCedFinal1 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomGCedFinal1_gc_info.p()) }
}

impl GCInfoTrait_CustomGCedFinal2 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomGCedFinal2_gc_info.p()) }
}

impl GCInfoTrait_f626 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_f626_gc_info.p()) }
}

impl GCInfoTrait_CustomPadding_16 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomPadding_16_gc_info.p()) }
}

impl GCInfoTrait_DefaultCompactableGCed {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DefaultCompactableGCed_gc_info.p()) }
}

impl internal_GCInfoTrait_DerivedGCed_4b740 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_DerivedGCed_gc_info_d38d7.p()) }
}

impl internal_GCInfoTrait_DerivedGCed_4249a {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_DerivedGCed_gc_info_e64c3.p()) }
}

impl GCInfoTrait_DestructionCounter {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DestructionCounter_gc_info.p()) }
}

impl GCInfoTrait_DoubleWordAligned {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DoubleWordAligned_gc_info.p()) }
}

impl GCInfoTrait_DynamicallySized {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DynamicallySized_gc_info.p()) }
}

impl GCInfoTrait_DynamicallySizedObject {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DynamicallySizedObject_gc_info.p()) }
}

impl GCInfoTrait_EphemeronHolder {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronHolder_gc_info.p()) }
}

impl GCInfoTrait_e78c {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_e78c_gc_info.p()) }
}

impl GCInfoTrait_EphemeronHolderWithMixins {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronHolderWithMixins_gc_info.p()) }
}

impl GCInfoTrait_ExpectAtomicPause {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ExpectAtomicPause_gc_info.p()) }
}

impl GCInfoTrait_LargeFinalizable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeFinalizable_gc_info.p()) }
}

impl GCInfoTrait_NormalFinalizable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NormalFinalizable_gc_info.p()) }
}

impl GCInfoTrait_Foo {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Foo_gc_info.p()) }
}

impl GCInfoTrait_GCInDestructor {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCInDestructor_gc_info.p()) }
}

impl internal_GCInfoTrait_GCed_128_4fb92 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_128_gc_info_75587.p()) }
}

impl internal_GCInfoTrait_GCed_128_55d89 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_128_gc_info_af496.p()) }
}

impl internal_GCInfoTrait_GCed_128_8ee88 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_128_gc_info_07445.p()) }
}

impl internal_GCInfoTrait_GCed_131072_c0e48 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_131072_gc_info_fb4ab.p()) }
}

impl internal_GCInfoTrait_GCed_131072_420ba {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_131072_gc_info_20c6d.p()) }
}

impl internal_GCInfoTrait_GCed_131072_0a1d3 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_131072_gc_info_ae238.p()) }
}

impl internal_GCInfoTrait_GCed_1_3c650 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_1_gc_info_30ca0.p()) }
}

impl internal_GCInfoTrait_GCed_1_b52b8 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_1_gc_info_65fb8.p()) }
}

impl internal_GCInfoTrait_GCed_1_1f132 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_1_gc_info_e5d50.p()) }
}

impl internal_GCInfoTrait_GCed_1_482ae {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_1_gc_info_dcbaa.p()) }
}

impl GCInfoTrait_GCed_240 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCed_240_gc_info.p()) }
}

impl GCInfoTrait_GCed_256 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCed_256_gc_info.p()) }
}

impl internal_GCInfoTrait_GCed_32_afcba {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_32_gc_info_e9b7a.p()) }
}

impl internal_GCInfoTrait_GCed_32_85729 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_32_gc_info_0ad5d.p()) }
}

impl internal_GCInfoTrait_GCed_32_b1c8c {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_32_gc_info_22af9.p()) }
}

impl internal_GCInfoTrait_GCed_64_8a1ca {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_64_gc_info_be098.p()) }
}

impl internal_GCInfoTrait_GCed_64_81e5d {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_64_gc_info_adac4.p()) }
}

impl internal_GCInfoTrait_GCed_64_b7952 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_64_gc_info_231d9.p()) }
}

impl GCInfoTrait_GCed_65536 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCed_65536_gc_info.p()) }
}

impl internal_GCInfoTrait_GCed_8_9322b {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_8_gc_info_0e322.p()) }
}

impl internal_GCInfoTrait_GCed_8_be4bd {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_8_gc_info_5d827.p()) }
}

impl internal_GCInfoTrait_GCed_147de {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_7062a.p()) }
}

impl internal_GCInfoTrait_GCed_fcd45 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_c044e.p()) }
}

impl internal_GCInfoTrait_GCed_8a6c4 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_25cf8.p()) }
}

impl internal_GCInfoTrait_GCed_3c8b0 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_edce3.p()) }
}

impl internal_GCInfoTrait_GCed_44022 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_b9147.p()) }
}

impl internal_GCInfoTrait_GCed_3ec31 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_5a5a1.p()) }
}

impl internal_GCInfoTrait_GCed_ddef3 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_cc129.p()) }
}

impl internal_GCInfoTrait_GCed_5f2e6 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_540b1.p()) }
}

impl internal_GCInfoTrait_GCed_e39b7 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_6b625.p()) }
}

impl internal_GCInfoTrait_GCed_14f1d {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_dabb3.p()) }
}

impl internal_GCInfoTrait_GCed_87fe5 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_2fad9.p()) }
}

impl internal_GCInfoTrait_GCed_62c41 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_d78a4.p()) }
}

impl internal_GCInfoTrait_GCed_ade24 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_43590.p()) }
}

impl internal_GCInfoTrait_GCed_35f66 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_15ed8.p()) }
}

impl internal_GCInfoTrait_GCed_e3284 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_4f1b0.p()) }
}

impl internal_GCInfoTrait_GCed_2643c {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_0219a.p()) }
}

impl internal_GCInfoTrait_GCed_5792a {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_9a604.p()) }
}

impl GCInfoTrait_GCedExpectSweepingOnOwningThread {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedExpectSweepingOnOwningThread_gc_info.p()) }
}

impl GCInfoTrait_GCedHolder_ConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedHolder_ConcurrentlyTraceable_gc_info.p()) }
}

impl GCInfoTrait_GCedHolder_GCed {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedHolder_GCed_gc_info.p()) }
}

impl GCInfoTrait_GCedHolder_GCedWithCallback {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedHolder_GCedWithCallback_gc_info.p()) }
}

impl GCInfoTrait_GCedHolder_Mixin {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedHolder_Mixin_gc_info.p()) }
}

impl GCInfoTrait_bdf1 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_bdf1_gc_info.p()) }
}

impl GCInfoTrait_GCedMixinApplication {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedMixinApplication_gc_info.p()) }
}

impl internal_GCInfoTrait_GCedWithCallback_2783e {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCallback_gc_info_9d3c4.p()) }
}

impl internal_GCInfoTrait_GCedWithCallback_753e3 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCallback_gc_info_d1f23.p()) }
}

impl internal_GCInfoTrait_GCedWithCallback_4041e {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCallback_gc_info_b56d2.p()) }
}

impl GCInfoTrait_GCedWithCallbackAndChild {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithCallbackAndChild_gc_info.p()) }
}

impl GCInfoTrait_GCedWithComposite {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithComposite_gc_info.p()) }
}

impl GCInfoTrait_GCedWithCompositeWithVtable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithCompositeWithVtable_gc_info.p()) }
}

impl GCInfoTrait_GCedWithConstWeakMember {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithConstWeakMember_gc_info.p()) }
}

impl internal_GCInfoTrait_GCedWithCustomWeakCallback_29956 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCustomWeakCallback_gc_info_7b2fa.p())
    }
}

impl internal_GCInfoTrait_GCedWithCustomWeakCallback_ecd42 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCustomWeakCallback_gc_info_1214c.p())
    }
}

impl GCInfoTrait_GCedWithDestructor {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithDestructor_gc_info.p()) }
}

impl GCInfoTrait_GCedWithFinalizer {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithFinalizer_gc_info.p()) }
}

impl GCInfoTrait_GCedWithInConstructionCallback {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithInConstructionCallback_gc_info.p()) }
}

impl GCInfoTrait_235a {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_235a_gc_info.p()) }
}

impl GCInfoTrait_GCedWithInlinedArray_Large {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithInlinedArray_Large_gc_info.p()) }
}

impl GCInfoTrait_GCedWithInlinedArray_Small {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithInlinedArray_Small_gc_info.p()) }
}

impl GCInfoTrait_GCedWithInlinedArray {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithInlinedArray_gc_info.p()) }
}

impl GCInfoTrait_GCedWithMembers {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithMembers_gc_info.p()) }
}

impl internal_GCInfoTrait_GCedWithMixin_1ed14 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_25518.p()) }
}

impl internal_GCInfoTrait_GCedWithMixin_c9c5b {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_f1400.p()) }
}

impl internal_GCInfoTrait_GCedWithMixin_93347 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_d500a.p()) }
}

impl internal_GCInfoTrait_GCedWithMixin_ac212 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_6bde4.p()) }
}

impl internal_GCInfoTrait_GCedWithMixin_c1cd0 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_5f1e9.p()) }
}

impl internal_GCInfoTrait_GCedWithMixin_5566f {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_ca4a7.p()) }
}

impl GCInfoTrait_e6c5 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_e6c5_gc_info.p()) }
}

impl GCInfoTrait_ca54 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ca54_gc_info.p()) }
}

impl GCInfoTrait_GCedWithMixins {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithMixins_gc_info.p()) }
}

impl GCInfoTrait_GCedWithMultipleComposite {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithMultipleComposite_gc_info.p()) }
}

impl GCInfoTrait_723b {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_723b_gc_info.p()) }
}

impl GCInfoTrait_77e9 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_77e9_gc_info.p()) }
}

impl GCInfoTrait_0415 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_0415_gc_info.p()) }
}

impl GCInfoTrait_GCedWithPostConstructionCallback {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithPostConstructionCallback_gc_info.p()) }
}

impl GCInfoTrait_HeapAllocatedArray {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_HeapAllocatedArray_gc_info.p()) }
}

impl GCInfoTrait_Holder_GCedWithCallbackAndChild {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Holder_GCedWithCallbackAndChild_gc_info.p()) }
}

impl internal_GCInfoTrait_Holder_c5eb4 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_Holder_gc_info_da710.p()) }
}

impl internal_GCInfoTrait_Holder_0389d {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_Holder_gc_info_bdc17.p()) }
}

impl GCInfoTrait_InConstructionWithYoungRef_1 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_InConstructionWithYoungRef_1_gc_info.p()) }
}

impl GCInfoTrait_InConstructionWithYoungRef_0 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_InConstructionWithYoungRef_0_gc_info.p()) }
}

impl GCInfoTrait_KeyWithCallback {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_KeyWithCallback_gc_info.p()) }
}

impl GCInfoTrait_LargeDoubleWordAligned {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeDoubleWordAligned_gc_info.p()) }
}

impl GCInfoTrait_a54a {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_a54a_gc_info.p()) }
}

impl GCInfoTrait_LargeObjectGCDuringCtor {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeObjectGCDuringCtor_gc_info.p()) }
}

impl GCInfoTrait_LargeSampledObject {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeSampledObject_gc_info.p()) }
}

impl GCInfoTrait_LinkedNode {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LinkedNode_gc_info.p()) }
}

impl GCInfoTrait_MixinInstanceWithoutTrace {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_MixinInstanceWithoutTrace_gc_info.p()) }
}

impl GCInfoTrait_MutatingPrefinalizer {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_MutatingPrefinalizer_gc_info.p()) }
}

impl GCInfoTrait_43bb {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_43bb_gc_info.p()) }
}

impl GCInfoTrait_NoName {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NoName_gc_info.p()) }
}

impl GCInfoTrait_LargeNonFinalizable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeNonFinalizable_gc_info.p()) }
}

impl GCInfoTrait_NormalNonFinalizable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NormalNonFinalizable_gc_info.p()) }
}

impl GCInfoTrait_NonTraceableGCed {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NonTraceableGCed_gc_info.p()) }
}

impl GCInfoTrait_NotCompactableGCed {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NotCompactableGCed_gc_info.p()) }
}

impl GCInfoTrait_NotConcurrentlyTraceable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NotConcurrentlyTraceable_gc_info.p()) }
}

impl GCInfoTrait_ObjectWithEphemeronPair {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ObjectWithEphemeronPair_gc_info.p()) }
}

impl GCInfoTrait_OtherBasicType {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_OtherBasicType_gc_info.p()) }
}

impl GCInfoTrait_OtherNoName {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_OtherNoName_gc_info.p()) }
}

impl GCInfoTrait_ParentWithMixinPointer {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ParentWithMixinPointer_gc_info.p()) }
}

impl GCInfoTrait_PointsBack {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_PointsBack_gc_info.p()) }
}

impl GCInfoTrait_RegularGCed {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_RegularGCed_gc_info.p()) }
}

impl GCInfoTrait_SampledObject {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SampledObject_gc_info.p()) }
}

impl GCInfoTrait_Large {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Large_gc_info.p()) }
}

impl GCInfoTrait_SimpleGCed_16 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SimpleGCed_16_gc_info.p()) }
}

impl GCInfoTrait_Small {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Small_gc_info.p()) }
}

impl GCInfoTrait_SimpleObject {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SimpleObject_gc_info.p()) }
}

impl GCInfoTrait_SubClass {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SubClass_gc_info.p()) }
}

impl GCInfoTrait_SubData {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SubData_gc_info.p()) }
}

impl GCInfoTrait_SuperClass {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SuperClass_gc_info.p()) }
}

impl GCInfoTrait_TraceCounter {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TraceCounter_gc_info.p()) }
}

impl GCInfoTrait_TraceableGCed {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TraceableGCed_gc_info.p()) }
}

impl GCInfoTrait_WeakTableBacking {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WeakTableBacking_gc_info.p()) }
}

impl GCInfoTrait_WeakTableHolder {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WeakTableHolder_gc_info.p()) }
}

impl GCInfoTrait_GCedInherited {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedInherited_gc_info.p()) }
}

impl GCInfoTrait_ConsoleImpl {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ConsoleImpl_gc_info.p()) }
}

impl GCInfoTrait_BaseWithoutName {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_BaseWithoutName_gc_info.p()) }
}

impl GCInfoTrait_ExternalData {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ExternalData_gc_info.p()) }
}

impl GCInfoTrait_ExternalDataWithJSRef {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ExternalDataWithJSRef_gc_info.p()) }
}

impl internal_GCInfoTrait_GCed_ec213 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_7f655.p()) }
}

impl internal_GCInfoTrait_GCed_57741 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_00892.p()) }
}

impl GCInfoTrait_GCedWithCppHeapExternalJSRef {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithCppHeapExternalJSRef_gc_info.p()) }
}

impl GCInfoTrait_GCedWithDynamicName {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithDynamicName_gc_info.p()) }
}

impl GCInfoTrait_GCedWithHeapRef {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithHeapRef_gc_info.p()) }
}

impl GCInfoTrait_GCedWithJSRef {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithJSRef_gc_info.p()) }
}

impl GCInfoTrait_GCedWithTracedReference {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithTracedReference_gc_info.p()) }
}

impl GCInfoTrait_950c {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_950c_gc_info.p()) }
}

impl GCInfoTrait_ResetReferenceInDestructorObject {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ResetReferenceInDestructorObject_gc_info.p()) }
}

impl GCInfoTrait_ResettingPreFinalizer {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ResettingPreFinalizer_gc_info.p()) }
}

impl internal_GCInfoTrait_Wrappable_c7aff {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_Wrappable_gc_info_f8373.p()) }
}

impl internal_GCInfoTrait_Wrappable_a220b {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_Wrappable_gc_info_9471f.p()) }
}

impl GCInfoTrait_WrappedContext {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WrappedContext_gc_info.p()) }
}

impl GCInfoTrait_WrappedData {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WrappedData_gc_info.p()) }
}

impl GCInfoTrait_WrappedWithConservativeGCInCtor {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WrappedWithConservativeGCInCtor_gc_info.p()) }
}

impl internal_GCInfoTrait_CompactableGCed_44718 {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(internal_GCInfoTrait_CompactableGCed_gc_info_22317.p()) }
}

impl GCInfoTrait_CompactableHolder {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CompactableHolder_gc_info.p()) }
}

impl GCInfoTrait_EphemeronContainer {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronContainer_gc_info.p()) }
}

impl GCInfoTrait_EphemeronContainerBacking {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronContainerBacking_gc_info.p()) }
}

impl GCInfoTrait_EphemeronKey {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronKey_gc_info.p()) }
}

impl GCInfoTrait_EphemeronValue {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronValue_gc_info.p()) }
}

impl GCInfoTrait_GCedWithWeakMember {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithWeakMember_gc_info.p()) }
}

impl GCInfoTrait_DummyWrappable {
    #[inline(always)]
    pub unsafe fn Index() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DummyWrappable_gc_info.p()) }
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

pub static internal_GCInfoTrait_GCed_128_gc_info_07445: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 52);

pub static internal_GCInfoTrait_GCed_128_gc_info_75587: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 53);

pub static internal_GCInfoTrait_GCed_128_gc_info_af496: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 54);

pub static internal_GCInfoTrait_GCed_131072_gc_info_20c6d: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 55);

pub static internal_GCInfoTrait_GCed_131072_gc_info_ae238: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 56);

pub static internal_GCInfoTrait_GCed_131072_gc_info_fb4ab: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 57);

pub static internal_GCInfoTrait_GCed_1_gc_info_e5d50: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 58);

pub static internal_GCInfoTrait_GCed_1_gc_info_30ca0: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 59);

pub static internal_GCInfoTrait_GCed_1_gc_info_65fb8: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 60);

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

pub static internal_GCInfoTrait_GCed_64_gc_info_adac4: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 67);

pub static internal_GCInfoTrait_GCed_64_gc_info_231d9: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 68);

pub static internal_GCInfoTrait_GCed_64_gc_info_be098: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 69);

pub static GCInfoTrait_GCed_65536_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 70);

pub static internal_GCInfoTrait_GCed_8_gc_info_5d827: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 71);

pub static internal_GCInfoTrait_GCed_8_gc_info_0e322: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 72);

pub static internal_GCInfoTrait_GCed_gc_info_c044e: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 73);

pub static internal_GCInfoTrait_GCed_gc_info_b9147: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 74);

pub static internal_GCInfoTrait_GCed_gc_info_0219a: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 75);

pub static internal_GCInfoTrait_GCed_gc_info_2fad9: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 76);

pub static internal_GCInfoTrait_GCed_gc_info_d78a4: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 77);

pub static internal_GCInfoTrait_GCed_gc_info_5a5a1: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 78);

pub static internal_GCInfoTrait_GCed_gc_info_6b625: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 79);

pub static internal_GCInfoTrait_GCed_gc_info_edce3: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 80);

pub static internal_GCInfoTrait_GCed_gc_info_25cf8: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 81);

pub static internal_GCInfoTrait_GCed_gc_info_540b1: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 82);

pub static internal_GCInfoTrait_GCed_gc_info_43590: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 83);

pub static internal_GCInfoTrait_GCed_gc_info_15ed8: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 84);

pub static internal_GCInfoTrait_GCed_gc_info_cc129: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 85);

pub static internal_GCInfoTrait_GCed_gc_info_9a604: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 86);

pub static internal_GCInfoTrait_GCed_gc_info_dabb3: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 87);

pub static internal_GCInfoTrait_GCed_gc_info_4f1b0: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 88);

pub static internal_GCInfoTrait_GCed_gc_info_7062a: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 89);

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

pub static internal_GCInfoTrait_GCedWithCallback_gc_info_d1f23: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 97);

pub static internal_GCInfoTrait_GCedWithCallback_gc_info_9d3c4: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 98);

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

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_ca4a7: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 115);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_f1400: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 116);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_6bde4: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 117);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_5f1e9: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 118);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_d500a: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 119);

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

pub static internal_GCInfoTrait_Holder_gc_info_bdc17: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 131);

pub static internal_GCInfoTrait_Holder_gc_info_da710: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 133);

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

pub static internal_GCInfoTrait_GCed_gc_info_00892: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 177);

pub static internal_GCInfoTrait_GCed_gc_info_7f655: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 178);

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
