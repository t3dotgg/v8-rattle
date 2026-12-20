// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer_43, NameBuffer_47, NameBuffer_50, NameBuffer_51,
    heap_object_name_for_unnamed_object,
};
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName, NameProvider_vtable};
use crate::test_::shared::copies::include::cppgc::internal::name_trait::{
    NameBuffer_25, NameBuffer_28, NameBuffer_31, NameBuffer_46, NameBuffer_53,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed;
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

// Provides constexpr c-string storage for a name of fixed |Size| characters.
// Automatically appends terminating 0 byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_108 {
    pub name: [i8; 109],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_112 {
    pub name: [i8; 113],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_113 {
    pub name: [i8; 114],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_116 {
    pub name: [i8; 117],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_120 {
    pub name: [i8; 121],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_122 {
    pub name: [i8; 123],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_128 {
    pub name: [i8; 129],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_136 {
    pub name: [i8; 137],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_156 {
    pub name: [i8; 157],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_15 {
    pub name: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_17 {
    pub name: [i8; 18],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_26 {
    pub name: [i8; 27],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_27 {
    pub name: [i8; 28],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_30 {
    pub name: [i8; 31],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_32 {
    pub name: [i8; 33],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_39 {
    pub name: [i8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_41 {
    pub name: [i8; 42],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_44 {
    pub name: [i8; 45],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_45 {
    pub name: [i8; 46],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_48 {
    pub name: [i8; 49],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_49 {
    pub name: [i8; 50],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_52 {
    pub name: [i8; 53],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_54 {
    pub name: [i8; 55],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_55 {
    pub name: [i8; 56],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_56 {
    pub name: [i8; 57],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_57 {
    pub name: [i8; 58],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_58 {
    pub name: [i8; 59],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_59 {
    pub name: [i8; 60],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_60 {
    pub name: [i8; 61],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_61 {
    pub name: [i8; 62],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_62 {
    pub name: [i8; 63],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_63 {
    pub name: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_64 {
    pub name: [i8; 65],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_65 {
    pub name: [i8; 66],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_66 {
    pub name: [i8; 67],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_67 {
    pub name: [i8; 68],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_68 {
    pub name: [i8; 69],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_69 {
    pub name: [i8; 70],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_70 {
    pub name: [i8; 71],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_72 {
    pub name: [i8; 73],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_73 {
    pub name: [i8; 74],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_79 {
    pub name: [i8; 80],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_80 {
    pub name: [i8; 81],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_81 {
    pub name: [i8; 82],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_84 {
    pub name: [i8; 85],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_86 {
    pub name: [i8; 87],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_88 {
    pub name: [i8; 89],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_93 {
    pub name: [i8; 94],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_96 {
    pub name: [i8; 97],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_97 {
    pub name: [i8; 98],
}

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

pub unsafe fn internal_GetTypename_Child_36_33090() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_Child_buffer_48_3cd57.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_Child_36_21da4() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_Child_buffer_48_91d30.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_CompactableGCed_36_89998() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_CompactableGCed_buffer_48_be027.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_CompactableGCed_36_0ae50() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_CompactableGCed_buffer_48_ca50b.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_DerivedGCed_36_c4fcc() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_DerivedGCed_buffer_48_a8aee.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_DerivedGCed_36_5558a() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_DerivedGCed_buffer_48_43e01.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_GCed_128_36_0edb3() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_128_buffer_48_cf1cf.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_128_36_fbcf3() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_128_buffer_48_18cca.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_128_36_10d10() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_128_buffer_48_02a3c.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_131072_36_eacc8() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_131072_buffer_48_91475.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_131072_36_39518() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_131072_buffer_48_cb9cf.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_131072_36_6b8cd() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_131072_buffer_48_48d8c.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_1_36_a0bcb() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_1_buffer_48_62537.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_1_36_767ab() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_1_buffer_48_370b5.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_1_36_01b0c() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_1_buffer_48_a560f.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_1_36_905be() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_1_buffer_48_15a94.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_GCed_32_36_4fe5c() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_32_buffer_48_fe4e4.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_32_36_f151a() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_32_buffer_48_22562.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_32_36_a4e2a() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_32_buffer_48_a088e.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_64_36_5f767() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_64_buffer_48_14861.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_64_36_9c43a() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_64_buffer_48_6b449.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_64_36_1ecaf() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_64_buffer_48_b9711.p()).name as *const i8
}

pub unsafe fn GetTypename_GCed_65536() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCed_65536_buffer.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_8_36_43815() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_8_buffer_48_08ce6.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_8_36_d56a9() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_8_buffer_48_62d04.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_a2b94() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_021ad.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_69d34() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_89195.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_ab246() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_315a9.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_be6a7() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_0335a.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_4fa77() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_f5039.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_d12aa() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_40732.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_47989() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_ee148.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_02b36() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_3a3b1.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_0145a() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_dc09a.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_d9418() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_4c587.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_09442() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_e55e1.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_ec3bc() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_5cd6f.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_5c19c() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_ed6cb.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_28b76() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_139ec.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_6d506() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_561ff.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_22397() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_aa9d2.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCed_36_259ea() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_30bad.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_GCedWithCallback_36_5af3a() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithCallback_buffer_48_520e8.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCedWithCallback_36_52335() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithCallback_buffer_48_0807b.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCedWithCallback_36_20f28() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithCallback_buffer_48_a3fd5.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_GCedWithCustomWeakCallback_36_6d388() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithCustomWeakCallback_buffer_48_0d4be.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCedWithCustomWeakCallback_36_16787() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithCustomWeakCallback_buffer_48_38b2a.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_GCedWithMixin_36_cbdfa() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithMixin_buffer_48_7590a.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCedWithMixin_36_03774() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithMixin_buffer_48_aa291.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCedWithMixin_36_75dbf() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithMixin_buffer_48_f1aaa.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCedWithMixin_36_b809b() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithMixin_buffer_48_1458f.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCedWithMixin_36_f823c() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithMixin_buffer_48_16039.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_GCedWithMixin_36_14afd() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCedWithMixin_buffer_48_9f6a9.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_Holder_36_97d59() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_Holder_buffer_48_340ae.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_Holder_36_218dc() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_Holder_buffer_48_9c93f.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_GCed_36_a3703() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_GCed_buffer_48_55ef5.p()).name as *const i8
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

pub unsafe fn internal_GetTypename_Wrappable_36_2d977() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_Wrappable_buffer_48_d872a.p()).name as *const i8
}

pub unsafe fn internal_GetTypename_Wrappable_36_4a4de() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_Wrappable_buffer_48_7c2de.p()).name as *const i8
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

// NameBuffer is an indirection that is needed to make sure that only a
// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_EphemeronContainerBacking_buffer: rt::Const<NameBuffer_39> =
    rt::Const::new(NameBuffer_39 { name: rt::chars(b"v8::internal::EphemeronContainerBacking") });

pub static internal_GetTypename_GCed_1_buffer_48_62537: rt::Const<NameBuffer_47> =
    rt::Const::new(NameBuffer_47 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<1>") });

pub static internal_GetTypename_GCed_1_buffer_48_370b5: rt::Const<NameBuffer_47> =
    rt::Const::new(NameBuffer_47 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<1>") });

pub static internal_GetTypename_GCed_1_buffer_48_a560f: rt::Const<NameBuffer_47> =
    rt::Const::new(NameBuffer_47 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<1>") });

pub static internal_GetTypename_GCed_1_buffer_48_15a94: rt::Const<NameBuffer_47> =
    rt::Const::new(NameBuffer_47 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<1>") });

pub static internal_GetTypename_GCed_8_buffer_48_08ce6: rt::Const<NameBuffer_47> =
    rt::Const::new(NameBuffer_47 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<8>") });

pub static internal_GetTypename_GCed_8_buffer_48_62d04: rt::Const<NameBuffer_47> =
    rt::Const::new(NameBuffer_47 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<8>") });

pub static GetTypename_SubData_buffer: rt::Const<NameBuffer_47> =
    rt::Const::new(NameBuffer_47 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SubData") });

pub static GetTypename_LargeNormalObject_buffer: rt::Const<NameBuffer_17> =
    rt::Const::new(NameBuffer_17 { name: rt::chars(b"LargeNormalObject") });

pub static GetTypename_BaseWithVirtualDestructor_buffer: rt::Const<NameBuffer_65> = rt::Const::new(NameBuffer_65 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::BaseWithVirtualDestructor"),
});

pub static GetTypename_Cloner_Persistent_buffer: rt::Const<NameBuffer_65> = rt::Const::new(NameBuffer_65 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::Persistent>"),
});

pub static GetTypename_EphemeronHolderWithMixins_buffer: rt::Const<NameBuffer_65> = rt::Const::new(NameBuffer_65 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolderWithMixins"),
});

pub static GetTypename_GCedWithMultipleComposite_buffer: rt::Const<NameBuffer_65> = rt::Const::new(NameBuffer_65 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleComposite"),
});

pub static GetTypename_MixinInstanceWithoutTrace_buffer: rt::Const<NameBuffer_65> = rt::Const::new(NameBuffer_65 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::MixinInstanceWithoutTrace"),
});

pub static GetTypename_GCedWithCppHeapExternalJSRef_buffer: rt::Const<NameBuffer_65> = rt::Const::new(NameBuffer_65 {
    name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithCppHeapExternalJSRef"),
});

pub static GetTypename_CompactableHolder_1_buffer: rt::Const<NameBuffer_60> =
    rt::Const::new(NameBuffer_60 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<1>") });

pub static GetTypename_CompactableHolder_3_buffer: rt::Const<NameBuffer_60> =
    rt::Const::new(NameBuffer_60 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<3>") });

pub static GetTypename_GCedMixinApplication_buffer: rt::Const<NameBuffer_60> =
    rt::Const::new(NameBuffer_60 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedMixinApplication") });

pub static GetTypename_GCedWithInlinedArray_buffer: rt::Const<NameBuffer_60> =
    rt::Const::new(NameBuffer_60 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray") });

pub static GetTypename_MutatingPrefinalizer_buffer: rt::Const<NameBuffer_60> =
    rt::Const::new(NameBuffer_60 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::MutatingPrefinalizer") });

pub static GetTypename_GCedWithTracedReference_buffer: rt::Const<NameBuffer_60> =
    rt::Const::new(NameBuffer_60 { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithTracedReference") });

pub static internal_GetTypename_GCedWithCustomWeakCallback_buffer_48_0d4be: rt::Const<NameBuffer_66> =
    rt::Const::new(NameBuffer_66 {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCustomWeakCallback"),
    });

pub static internal_GetTypename_GCedWithCustomWeakCallback_buffer_48_38b2a: rt::Const<NameBuffer_66> =
    rt::Const::new(NameBuffer_66 {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCustomWeakCallback"),
    });

pub static GetTypename_CustomGCedFinal1_buffer: rt::Const<NameBuffer_56> =
    rt::Const::new(NameBuffer_56 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedFinal1") });

pub static GetTypename_CustomGCedFinal2_buffer: rt::Const<NameBuffer_56> =
    rt::Const::new(NameBuffer_56 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedFinal2") });

pub static GetTypename_DynamicallySized_buffer: rt::Const<NameBuffer_56> =
    rt::Const::new(NameBuffer_56 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::DynamicallySized") });

pub static internal_GetTypename_GCedWithCallback_buffer_48_520e8: rt::Const<NameBuffer_56> =
    rt::Const::new(NameBuffer_56 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCallback") });

pub static internal_GetTypename_GCedWithCallback_buffer_48_0807b: rt::Const<NameBuffer_56> =
    rt::Const::new(NameBuffer_56 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCallback") });

pub static internal_GetTypename_GCedWithCallback_buffer_48_a3fd5: rt::Const<NameBuffer_56> =
    rt::Const::new(NameBuffer_56 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCallback") });

pub static GetTypename_NonTraceableGCed_buffer: rt::Const<NameBuffer_56> =
    rt::Const::new(NameBuffer_56 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonTraceableGCed") });

pub static GetTypename_WeakTableBacking_buffer: rt::Const<NameBuffer_56> =
    rt::Const::new(NameBuffer_56 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::WeakTableBacking") });

pub static GetTypename_CompactableHolder_buffer: rt::Const<NameBuffer_31> =
    rt::Const::new(NameBuffer_31 { name: rt::chars(b"v8::internal::CompactableHolder") });

pub static GetTypename_GCedHolder_ConcurrentlyTraceable_buffer: rt::Const<NameBuffer_113> = rt::Const::new(NameBuffer_113 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::ConcurrentlyTraceable>") });

pub static GetTypename_GCedWithConstWeakMember_buffer: rt::Const<NameBuffer_63> = rt::Const::new(NameBuffer_63 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithConstWeakMember"),
});

pub static GetTypename_LargeObjectGCDuringCtor_buffer: rt::Const<NameBuffer_63> = rt::Const::new(NameBuffer_63 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObjectGCDuringCtor"),
});

pub static GetTypename_ObjectWithEphemeronPair_buffer: rt::Const<NameBuffer_63> = rt::Const::new(NameBuffer_63 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::ObjectWithEphemeronPair"),
});

pub static GetTypename_MovableSampledGCed_buffer: rt::Const<NameBuffer_25> =
    rt::Const::new(NameBuffer_25 { name: rt::chars(b"cppgc::MovableSampledGCed") });

pub static GetTypename_DefaultCompactableGCed_buffer: rt::Const<NameBuffer_62> = rt::Const::new(NameBuffer_62 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::DefaultCompactableGCed"),
});

pub static GetTypename_DynamicallySizedObject_buffer: rt::Const<NameBuffer_62> = rt::Const::new(NameBuffer_62 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::DynamicallySizedObject"),
});

pub static GetTypename_LargeDoubleWordAligned_buffer: rt::Const<NameBuffer_62> = rt::Const::new(NameBuffer_62 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeDoubleWordAligned"),
});

pub static GetTypename_LargeNonFinalizable_buffer: rt::Const<NameBuffer_62> = rt::Const::new(NameBuffer_62 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonFinalizable<131072>"),
});

pub static GetTypename_ParentWithMixinPointer_buffer: rt::Const<NameBuffer_62> = rt::Const::new(NameBuffer_62 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::ParentWithMixinPointer"),
});

pub static GetTypename_832a_buffer: rt::Const<NameBuffer_81> = rt::Const::new(NameBuffer_81 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixinWithPostConstructionCallback"),
});

pub static GetTypename_LinkedNode_buffer: rt::Const<NameBuffer_50> =
    rt::Const::new(NameBuffer_50 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::LinkedNode") });

pub static GetTypename_PointsBack_buffer: rt::Const<NameBuffer_50> =
    rt::Const::new(NameBuffer_50 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::PointsBack") });

pub static GetTypename_SuperClass_buffer: rt::Const<NameBuffer_50> =
    rt::Const::new(NameBuffer_50 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SuperClass") });

pub static GetTypename_GCedWithJSRef_buffer: rt::Const<NameBuffer_50> =
    rt::Const::new(NameBuffer_50 { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithJSRef") });

pub static GetTypename_Cloner_CrossThreadPersistent_buffer: rt::Const<NameBuffer_84> = rt::Const::new(NameBuffer_84 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::subtle::CrossThreadPersistent>"),
});

pub static GetTypename_cb4f_buffer: rt::Const<NameBuffer_84> = rt::Const::new(NameBuffer_84 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleCompositeUninitializedVtable"),
});

pub static GetTypename_2757_buffer: rt::Const<NameBuffer_80> = rt::Const::new(NameBuffer_80 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInConstructionCallbackWithMember"),
});

pub static GetTypename_f67a_buffer: rt::Const<NameBuffer_80> = rt::Const::new(NameBuffer_80 {
    name: rt::chars(b"v8::internal::(anonymous namespace)::InConstructionObjectReferringToGlobalHandle"),
});

pub static GetTypename_CallbackInCtor_buffer: rt::Const<NameBuffer_54> =
    rt::Const::new(NameBuffer_54 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CallbackInCtor") });

pub static GetTypename_GCInDestructor_buffer: rt::Const<NameBuffer_54> =
    rt::Const::new(NameBuffer_54 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCInDestructor") });

pub static GetTypename_GCedWithMixins_buffer: rt::Const<NameBuffer_54> =
    rt::Const::new(NameBuffer_54 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixins") });

pub static GetTypename_OtherBasicType_buffer: rt::Const<NameBuffer_54> =
    rt::Const::new(NameBuffer_54 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::OtherBasicType") });

pub static GetTypename_SimpleGCed_16_buffer: rt::Const<NameBuffer_54> =
    rt::Const::new(NameBuffer_54 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<16>") });

pub static GetTypename_Small_buffer: rt::Const<NameBuffer_54> =
    rt::Const::new(NameBuffer_54 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<64>") });

pub static GetTypename_GCedHolder_GCedWithCallback_buffer: rt::Const<NameBuffer_108> = rt::Const::new(NameBuffer_108 {
    name: rt::chars(
        b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::GCedWithCallback>",
    ),
});

pub static GetTypename_988d_buffer: rt::Const<NameBuffer_86> = rt::Const::new(NameBuffer_86 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CheckObjectInConstructionBeforeInitializerList"),
});

pub static GetTypename_EphemeronContainer_buffer: rt::Const<NameBuffer_32> =
    rt::Const::new(NameBuffer_32 { name: rt::chars(b"v8::internal::EphemeronContainer") });

pub static GetTypename_GCedHolder_GCed_buffer: rt::Const<NameBuffer_96> = rt::Const::new(NameBuffer_96 {
    name: rt::chars(
        b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::GCed>",
    ),
});

pub static GetTypename_InConstructionWithYoungRef_1_buffer: rt::Const<NameBuffer_122> = rt::Const::new(NameBuffer_122 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::InConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMajor>") });

pub static GetTypename_InConstructionWithYoungRef_0_buffer: rt::Const<NameBuffer_122> = rt::Const::new(NameBuffer_122 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::InConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMinor>") });

pub static internal_GetTypename_GCed_buffer_48_021ad: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_89195: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_315a9: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_0335a: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_f5039: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_40732: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_ee148: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_3a3b1: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_dc09a: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_4c587: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_e55e1: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_5cd6f: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_ed6cb: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_139ec: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_561ff: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_aa9d2: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCed_buffer_48_30bad: rt::Const<NameBuffer_44> =
    rt::Const::new(NameBuffer_44 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed") });

pub static internal_GetTypename_GCedWithMixin_buffer_48_7590a: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixin") });

pub static internal_GetTypename_GCedWithMixin_buffer_48_aa291: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixin") });

pub static internal_GetTypename_GCedWithMixin_buffer_48_f1aaa: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixin") });

pub static internal_GetTypename_GCedWithMixin_buffer_48_1458f: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixin") });

pub static internal_GetTypename_GCedWithMixin_buffer_48_16039: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixin") });

pub static internal_GetTypename_GCedWithMixin_buffer_48_9f6a9: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixin") });

pub static GetTypename_SampledObject_buffer: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SampledObject") });

pub static GetTypename_TraceableGCed_buffer: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TraceableGCed") });

pub static GetTypename_DestructionCounter_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::DestructionCounter") });

pub static GetTypename_GCedWithDestructor_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithDestructor") });

pub static GetTypename_HeapAllocatedArray_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::HeapAllocatedArray") });

pub static GetTypename_LargeSampledObject_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeSampledObject") });

pub static GetTypename_NormalNonFinalizable_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NonFinalizable<32>") });

pub static GetTypename_NotCompactableGCed_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NotCompactableGCed") });

pub static GetTypename_Large_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleGCed<131072>") });

pub static GetTypename_ExternalDataWithJSRef_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"v8::internal::(anonymous namespace)::ExternalDataWithJSRef") });

pub static GetTypename_ResettingPreFinalizer_buffer: rt::Const<NameBuffer_58> =
    rt::Const::new(NameBuffer_58 { name: rt::chars(b"v8::internal::(anonymous namespace)::ResettingPreFinalizer") });

pub static GetTypename_6ba5_buffer: rt::Const<NameBuffer_93> = rt::Const::new(NameBuffer_93 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CheckGCedWithMixinInConstructionBeforeInitializerList"),
});

pub static GetTypename_4eb6_buffer: rt::Const<NameBuffer_128> = rt::Const::new(NameBuffer_128 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NestedInConstructionWithYoungRef<cppgc::internal::(anonymous namespace)::GCType::kMinor>") });

pub static internal_GetTypename_CompactableGCed_buffer_48_be027: rt::Const<NameBuffer_55> =
    rt::Const::new(NameBuffer_55 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableGCed") });

pub static internal_GetTypename_CompactableGCed_buffer_48_ca50b: rt::Const<NameBuffer_55> =
    rt::Const::new(NameBuffer_55 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableGCed") });

pub static GetTypename_EphemeronHolder_buffer: rt::Const<NameBuffer_55> =
    rt::Const::new(NameBuffer_55 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolder") });

pub static GetTypename_NormalFinalizable_buffer: rt::Const<NameBuffer_55> =
    rt::Const::new(NameBuffer_55 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Finalizable<32>") });

pub static GetTypename_GCedWithMembers_buffer: rt::Const<NameBuffer_55> =
    rt::Const::new(NameBuffer_55 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMembers") });

pub static GetTypename_KeyWithCallback_buffer: rt::Const<NameBuffer_55> =
    rt::Const::new(NameBuffer_55 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::KeyWithCallback") });

pub static GetTypename_WeakTableHolder_buffer: rt::Const<NameBuffer_55> =
    rt::Const::new(NameBuffer_55 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::WeakTableHolder") });

pub static GetTypename_MovableSampledHolder_buffer: rt::Const<NameBuffer_27> =
    rt::Const::new(NameBuffer_27 { name: rt::chars(b"cppgc::MovableSampledHolder") });

pub static GetTypename_EphemeronKey_buffer: rt::Const<NameBuffer_26> =
    rt::Const::new(NameBuffer_26 { name: rt::chars(b"v8::internal::EphemeronKey") });

pub static GetTypename_3c32_buffer: rt::Const<NameBuffer_136> = rt::Const::new(NameBuffer_136 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleMember<cppgc::Member, cppgc::internal::(anonymous namespace)::GCedWithComposite>") });

pub static GetTypename_2a10_buffer: rt::Const<NameBuffer_79> = rt::Const::new(NameBuffer_79 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixinWithInConstructionCallback"),
});

pub static GetTypename_0665_buffer: rt::Const<NameBuffer_79> = rt::Const::new(NameBuffer_79 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObjectCheckingPayloadForZeroMemory"),
});

pub static internal_GetTypename_GCed_131072_buffer_48_91475: rt::Const<NameBuffer_52> =
    rt::Const::new(NameBuffer_52 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<131072>") });

pub static internal_GetTypename_GCed_131072_buffer_48_cb9cf: rt::Const<NameBuffer_52> =
    rt::Const::new(NameBuffer_52 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<131072>") });

pub static internal_GetTypename_GCed_131072_buffer_48_48d8c: rt::Const<NameBuffer_52> =
    rt::Const::new(NameBuffer_52 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<131072>") });

pub static GetTypename_SimpleObject_buffer: rt::Const<NameBuffer_52> =
    rt::Const::new(NameBuffer_52 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SimpleObject") });

pub static GetTypename_TraceCounter_buffer: rt::Const<NameBuffer_52> =
    rt::Const::new(NameBuffer_52 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TraceCounter") });

pub static GetTypename_BaseWithoutName_buffer: rt::Const<NameBuffer_52> =
    rt::Const::new(NameBuffer_52 { name: rt::chars(b"v8::internal::(anonymous namespace)::BaseWithoutName") });

pub static GetTypename_GCedWithHeapRef_buffer: rt::Const<NameBuffer_52> =
    rt::Const::new(NameBuffer_52 { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedWithHeapRef") });

pub static GetTypename_8cf8_buffer: rt::Const<NameBuffer_73> = rt::Const::new(NameBuffer_73 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCedWithDoubleWordAlignment"),
});

pub static GetTypename_95e1_buffer: rt::Const<NameBuffer_73> = rt::Const::new(NameBuffer_73 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::EphemeronHolderForKeyWithCallback"),
});

pub static GetTypename_Foo_buffer: rt::Const<NameBuffer_43> =
    rt::Const::new(NameBuffer_43 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Foo") });

pub static GetTypename_1389_buffer: rt::Const<NameBuffer_116> = rt::Const::new(NameBuffer_116 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::NotConcurrentlyTraceable>") });

pub static GetTypename_GCedWithInlinedArray_Small_buffer: rt::Const<NameBuffer_116> = rt::Const::new(NameBuffer_116 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray<cppgc::internal::(anonymous namespace)::SimpleGCed<64>>") });

pub static GetTypename_GCedWithInlinedArray_Large_buffer: rt::Const<NameBuffer_120> = rt::Const::new(NameBuffer_120 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInlinedArray<cppgc::internal::(anonymous namespace)::SimpleGCed<131072>>") });

pub static GetTypename_BasicType_buffer: rt::Const<NameBuffer_49> =
    rt::Const::new(NameBuffer_49 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::BasicType") });

pub static internal_GetTypename_GCed_128_buffer_48_cf1cf: rt::Const<NameBuffer_49> =
    rt::Const::new(NameBuffer_49 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<128>") });

pub static internal_GetTypename_GCed_128_buffer_48_18cca: rt::Const<NameBuffer_49> =
    rt::Const::new(NameBuffer_49 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<128>") });

pub static internal_GetTypename_GCed_128_buffer_48_02a3c: rt::Const<NameBuffer_49> =
    rt::Const::new(NameBuffer_49 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<128>") });

pub static GetTypename_GCed_240_buffer: rt::Const<NameBuffer_49> =
    rt::Const::new(NameBuffer_49 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<240>") });

pub static GetTypename_GCed_256_buffer: rt::Const<NameBuffer_49> =
    rt::Const::new(NameBuffer_49 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<256>") });

pub static GetTypename_ExternalData_buffer: rt::Const<NameBuffer_49> =
    rt::Const::new(NameBuffer_49 { name: rt::chars(b"v8::internal::(anonymous namespace)::ExternalData") });

pub static GetTypename_ConsoleImpl_buffer: rt::Const<NameBuffer_15> =
    rt::Const::new(NameBuffer_15 { name: rt::chars(b"v8::ConsoleImpl") });

pub static GetTypename_ChildOfBaseWithVirtualDestructor_buffer: rt::Const<NameBuffer_72> =
    rt::Const::new(NameBuffer_72 {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::ChildOfBaseWithVirtualDestructor"),
    });

pub static GetTypename_GCedExpectSweepingOnOwningThread_buffer: rt::Const<NameBuffer_72> =
    rt::Const::new(NameBuffer_72 {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedExpectSweepingOnOwningThread"),
    });

pub static GetTypename_GCedWithPostConstructionCallback_buffer: rt::Const<NameBuffer_72> =
    rt::Const::new(NameBuffer_72 {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithPostConstructionCallback"),
    });

pub static GetTypename_Holder_GCedWithCallbackAndChild_buffer: rt::Const<NameBuffer_112> = rt::Const::new(NameBuffer_112 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Holder<cppgc::internal::(anonymous namespace)::GCedWithCallbackAndChild>") });

pub static GetTypename_GCedWithCompositeWithVtable_buffer: rt::Const<NameBuffer_67> = rt::Const::new(NameBuffer_67 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCompositeWithVtable"),
});

pub static internal_GetTypename_Child_buffer_48_3cd57: rt::Const<NameBuffer_45> =
    rt::Const::new(NameBuffer_45 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Child") });

pub static internal_GetTypename_Child_buffer_48_91d30: rt::Const<NameBuffer_45> =
    rt::Const::new(NameBuffer_45 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Child") });

pub static GetTypename_CompactableHolder_10_buffer: rt::Const<NameBuffer_61> =
    rt::Const::new(NameBuffer_61 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CompactableHolder<10>") });

pub static GetTypename_ConcurrentlyTraceable_buffer: rt::Const<NameBuffer_61> =
    rt::Const::new(NameBuffer_61 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::ConcurrentlyTraceable") });

pub static internal_GetTypename_GCed_32_buffer_48_fe4e4: rt::Const<NameBuffer_48> =
    rt::Const::new(NameBuffer_48 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<32>") });

pub static internal_GetTypename_GCed_32_buffer_48_22562: rt::Const<NameBuffer_48> =
    rt::Const::new(NameBuffer_48 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<32>") });

pub static internal_GetTypename_GCed_32_buffer_48_a088e: rt::Const<NameBuffer_48> =
    rt::Const::new(NameBuffer_48 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<32>") });

pub static internal_GetTypename_GCed_64_buffer_48_14861: rt::Const<NameBuffer_48> =
    rt::Const::new(NameBuffer_48 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<64>") });

pub static internal_GetTypename_GCed_64_buffer_48_6b449: rt::Const<NameBuffer_48> =
    rt::Const::new(NameBuffer_48 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<64>") });

pub static internal_GetTypename_GCed_64_buffer_48_b9711: rt::Const<NameBuffer_48> =
    rt::Const::new(NameBuffer_48 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<64>") });

pub static GetTypename_SubClass_buffer: rt::Const<NameBuffer_48> =
    rt::Const::new(NameBuffer_48 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::SubClass") });

pub static GetTypename_WrappedData_buffer: rt::Const<NameBuffer_48> =
    rt::Const::new(NameBuffer_48 { name: rt::chars(b"v8::internal::(anonymous namespace)::WrappedData") });

pub static GetTypename_CustomPadding_16_buffer: rt::Const<NameBuffer_57> =
    rt::Const::new(NameBuffer_57 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomPadding<16>") });

pub static GetTypename_DoubleWordAligned_buffer: rt::Const<NameBuffer_57> =
    rt::Const::new(NameBuffer_57 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::DoubleWordAligned") });

pub static GetTypename_ExpectAtomicPause_buffer: rt::Const<NameBuffer_57> =
    rt::Const::new(NameBuffer_57 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::ExpectAtomicPause") });

pub static GetTypename_GCedWithComposite_buffer: rt::Const<NameBuffer_57> =
    rt::Const::new(NameBuffer_57 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithComposite") });

pub static GetTypename_GCedWithFinalizer_buffer: rt::Const<NameBuffer_57> =
    rt::Const::new(NameBuffer_57 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithFinalizer") });

pub static GetTypename_EphemeronValue_buffer: rt::Const<NameBuffer_28> =
    rt::Const::new(NameBuffer_28 { name: rt::chars(b"v8::internal::EphemeronValue") });

pub static GetTypename_CustomGCed1_buffer: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCed1") });

pub static GetTypename_CustomGCed2_buffer: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::CustomGCed2") });

pub static internal_GetTypename_DerivedGCed_buffer_48_a8aee: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::DerivedGCed") });

pub static internal_GetTypename_DerivedGCed_buffer_48_43e01: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::DerivedGCed") });

pub static GetTypename_GCed_65536_buffer: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCed<65536>") });

pub static GetTypename_OtherNoName_buffer: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::OtherNoName") });

pub static GetTypename_RegularGCed_buffer: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::RegularGCed") });

pub static GetTypename_Cloner_WeakPersistent_buffer: rt::Const<NameBuffer_69> = rt::Const::new(NameBuffer_69 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::WeakPersistent>"),
});

pub static GetTypename_ResetReferenceInDestructorObject_buffer: rt::Const<NameBuffer_69> =
    rt::Const::new(NameBuffer_69 {
        name: rt::chars(b"v8::internal::(anonymous namespace)::ResetReferenceInDestructorObject"),
    });

pub static internal_GetTypename_Holder_buffer_48_340ae: rt::Const<NameBuffer_46> =
    rt::Const::new(NameBuffer_46 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Holder") });

pub static internal_GetTypename_Holder_buffer_48_9c93f: rt::Const<NameBuffer_46> =
    rt::Const::new(NameBuffer_46 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Holder") });

pub static GetTypename_NoName_buffer: rt::Const<NameBuffer_46> =
    rt::Const::new(NameBuffer_46 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::NoName") });

pub static internal_GetTypename_Wrappable_buffer_48_d872a: rt::Const<NameBuffer_46> =
    rt::Const::new(NameBuffer_46 { name: rt::chars(b"v8::internal::(anonymous namespace)::Wrappable") });

pub static internal_GetTypename_Wrappable_buffer_48_7c2de: rt::Const<NameBuffer_46> =
    rt::Const::new(NameBuffer_46 { name: rt::chars(b"v8::internal::(anonymous namespace)::Wrappable") });

pub static GetTypename_WrappedWithConservativeGCInCtor_buffer: rt::Const<NameBuffer_68> =
    rt::Const::new(NameBuffer_68 {
        name: rt::chars(b"v8::internal::(anonymous namespace)::WrappedWithConservativeGCInCtor"),
    });

pub static GetTypename_Cloner_WeakCrossThreadPersistent_buffer: rt::Const<NameBuffer_88> =
    rt::Const::new(NameBuffer_88 {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::Cloner<cppgc::subtle::WeakCrossThreadPersistent>"),
    });

pub static GetTypename_GCedInherited_buffer: rt::Const<NameBuffer_30> =
    rt::Const::new(NameBuffer_30 { name: rt::chars(b"cppgc::internal::GCedInherited") });

pub static GetTypename_GCedWithInConstructionCallback_buffer: rt::Const<NameBuffer_70> =
    rt::Const::new(NameBuffer_70 {
        name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithInConstructionCallback"),
    });

pub static GetTypename_AlignedCustomPadding_16_buffer: rt::Const<NameBuffer_64> = rt::Const::new(NameBuffer_64 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::AlignedCustomPadding<16>"),
});

pub static GetTypename_GCedWithCallbackAndChild_buffer: rt::Const<NameBuffer_64> = rt::Const::new(NameBuffer_64 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithCallbackAndChild"),
});

pub static GetTypename_NotConcurrentlyTraceable_buffer: rt::Const<NameBuffer_64> = rt::Const::new(NameBuffer_64 {
    name: rt::chars(b"cppgc::internal::(anonymous namespace)::NotConcurrentlyTraceable"),
});

pub static GetTypename_GCedHolder_Mixin_buffer: rt::Const<NameBuffer_97> = rt::Const::new(NameBuffer_97 {
    name: rt::chars(
        b"cppgc::internal::(anonymous namespace)::GCedHolder<cppgc::internal::(anonymous namespace)::Mixin>",
    ),
});

pub static internal_GetTypename_GCed_buffer_48_55ef5: rt::Const<NameBuffer_41> =
    rt::Const::new(NameBuffer_41 { name: rt::chars(b"v8::internal::(anonymous namespace)::GCed") });

pub static GetTypename_33b2_buffer: rt::Const<NameBuffer_156> = rt::Const::new(NameBuffer_156 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMultipleMember<cppgc::subtle::UncompressedMember, cppgc::internal::(anonymous namespace)::GCedWithComposite>") });

pub static GetTypename_AllocatingFinalizer_buffer: rt::Const<NameBuffer_59> =
    rt::Const::new(NameBuffer_59 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::AllocatingFinalizer") });

pub static GetTypename_LargeFinalizable_buffer: rt::Const<NameBuffer_59> =
    rt::Const::new(NameBuffer_59 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Finalizable<131072>") });

// Trait that specifies how the garbage collector retrieves the name for a
// given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_LargeNormalObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_MovableSampledGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_MovableSampledHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_AlignedCustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_AllocatingFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_BaseWithVirtualDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_BasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CallbackInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_9d88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_bdfb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_Child_483af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_Child_149f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ChildOfBaseWithVirtualDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ClassWithName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Cloner_Persistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Cloner_WeakPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Cloner_CrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Cloner_WeakCrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_CompactableGCed_def29 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_CompactableGCed_c28c3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CompactableHolder_10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CompactableHolder_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CompactableHolder_3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CustomGCed1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CustomGCed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CustomGCedFinal1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CustomGCedFinal2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_04ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CustomPadding_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_DefaultCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_DerivedGCed_d6816 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_DerivedGCed_044cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_DestructionCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_DoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_DynamicallySized {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_DynamicallySizedObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_EphemeronHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_c2ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_EphemeronHolderWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ExpectAtomicPause {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_LargeFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_NormalFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Foo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCInDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_128_be521 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_128_76b31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_128_8799e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_131072_3dac0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_131072_bb7f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_131072_97e4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_1_8d5ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_1_1440e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_1_7bb41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_1_5c7ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCed_240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCed_256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_32_f8d6c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_32_430b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_32_24d77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_64_e8181 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_64_fb428 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_64_bc3c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCed_65536 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_8_5319d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_8_5ebf5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_645e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_fb6ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_094be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_15a40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_313ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_20c10 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_54a3f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_7dc20 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_e1a11 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_a1bbc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_e7be3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_baaf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_eddb9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_571f5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_77f3c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_fbcf5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_9c81c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedExpectSweepingOnOwningThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedHolder_ConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedHolder_GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedHolder_GCedWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedHolder_Mixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_4606 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedMixinApplication {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithCallback_4f908 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithCallback_e447e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithCallback_57542 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithCompositeWithVtable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithConstWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithCustomWeakCallback_f1564 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithCustomWeakCallback_87850 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithInConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_c7df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithInlinedArray_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithInlinedArray_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithInlinedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithMembers {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithMixin_029b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithMixin_17fa3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithMixin_993c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithMixin_f2cd0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithMixin_86c8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCedWithMixin_4b973 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_411b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_9b28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithMixins {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithMultipleComposite {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_5a8b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_11be {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_8e90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithPostConstructionCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_HeapAllocatedArray {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Holder_GCedWithCallbackAndChild {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_Holder_5403e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_Holder_91046 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_InConstructionWithYoungRef_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_InConstructionWithYoungRef_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_KeyWithCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_LargeDoubleWordAligned {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_016e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_LargeObjectGCDuringCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_LargeSampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_LinkedNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_MixinInstanceWithoutTrace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_MutatingPrefinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_733d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_NoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_LargeNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_NormalNonFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_NonTraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_NotCompactableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_NotConcurrentlyTraceable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ObjectWithEphemeronPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_OtherBasicType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_OtherNoName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ParentWithMixinPointer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_PointsBack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_RegularGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_SampledObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_SimpleGCed_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_SimpleObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_SubClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_SubData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_SuperClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_TraceCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_TraceableGCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_WeakTableBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_WeakTableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedInherited {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ConsoleImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_BaseWithoutName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ExternalData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ExternalDataWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_9a3e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_GCed_815fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithDynamicName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithHeapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithTracedReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_2ec2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ResetReferenceInDestructorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ResettingPreFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_Wrappable_a8a31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_Wrappable_b4df7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_WrappedContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_WrappedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_WrappedWithConservativeGCInCtor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_NameTrait_CompactableGCed_f634e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CompactableHolder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_EphemeronContainer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_EphemeronContainerBacking {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_EphemeronKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_EphemeronValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_DummyWrappable {
    pub _empty: u8,
}

impl NameTrait_LargeNormalObject {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_MovableSampledGCed {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_MovableSampledHolder {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_AlignedCustomPadding_16 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_AllocatingFinalizer {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_BaseWithVirtualDestructor {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_BasicType {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CallbackInCtor {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_9d88 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_bdfb {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_Child_149f7 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_Child_483af {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ChildOfBaseWithVirtualDestructor {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ClassWithName {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait_Cloner_Persistent {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Cloner_WeakPersistent {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Cloner_CrossThreadPersistent {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Cloner_WeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_CompactableGCed_c28c3 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_CompactableGCed_def29 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CompactableHolder_10 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CompactableHolder_1 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CompactableHolder_3 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CustomGCed1 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CustomGCed2 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CustomGCedFinal1 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CustomGCedFinal2 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_04ec {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CustomPadding_16 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_DefaultCompactableGCed {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_DerivedGCed_044cd {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_DerivedGCed_d6816 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_DestructionCounter {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_DoubleWordAligned {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_DynamicallySized {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_DynamicallySizedObject {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_EphemeronHolder {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_c2ff {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_EphemeronHolderWithMixins {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ExpectAtomicPause {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_LargeFinalizable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_NormalFinalizable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Foo {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCInDestructor {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_128_8799e {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_128_76b31 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_128_be521 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_131072_97e4e {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_131072_bb7f1 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_131072_3dac0 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_1_7bb41 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_1_1440e {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_1_8d5ad {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_1_5c7ff {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCed_240 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCed_256 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_32_f8d6c {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_32_24d77 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_32_430b9 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_64_fb428 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_64_bc3c5 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_64_e8181 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCed_65536 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_8_5ebf5 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_8_5319d {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_15a40 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_a1bbc {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_7dc20 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_54a3f {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_baaf8 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_9c81c {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_fbcf5 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_fb6ad {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_313ec {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_e7be3 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_094be {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_20c10 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_eddb9 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_571f5 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_645e8 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_e1a11 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_77f3c {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedExpectSweepingOnOwningThread {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedHolder_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedHolder_GCed {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedHolder_GCedWithCallback {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedHolder_Mixin {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_4606 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedMixinApplication {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithCallback_e447e {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithCallback_57542 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithCallback_4f908 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithComposite {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithConstWeakMember {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithCustomWeakCallback_f1564 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithCustomWeakCallback_87850 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithDestructor {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithFinalizer {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithInConstructionCallback {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_c7df {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithInlinedArray_Large {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithInlinedArray_Small {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithInlinedArray {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithMembers {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithMixin_993c4 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithMixin_f2cd0 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithMixin_86c8d {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithMixin_4b973 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithMixin_17fa3 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCedWithMixin_029b9 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_411b {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_9b28 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithMixins {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_5a8b {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_11be {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_8e90 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_HeapAllocatedArray {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Holder_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_Holder_5403e {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_Holder_91046 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_InConstructionWithYoungRef_1 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_InConstructionWithYoungRef_0 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_KeyWithCallback {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_LargeDoubleWordAligned {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_016e {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_LargeObjectGCDuringCtor {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_LargeSampledObject {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_LinkedNode {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_MixinInstanceWithoutTrace {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_MutatingPrefinalizer {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_733d {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_NoName {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_LargeNonFinalizable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_NormalNonFinalizable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_NonTraceableGCed {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_NotCompactableGCed {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_NotConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ObjectWithEphemeronPair {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_OtherBasicType {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_OtherNoName {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ParentWithMixinPointer {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_PointsBack {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_RegularGCed {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_SampledObject {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Large {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_SimpleGCed_16 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Small {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_SimpleObject {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_SubClass {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_SubData {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_SuperClass {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_TraceCounter {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_TraceableGCed {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_WeakTableBacking {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_WeakTableHolder {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedInherited {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ConsoleImpl {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_BaseWithoutName {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ExternalData {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_GCed_9a3e5 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(
            if (obj as *const GCed).is_null() {
                std::ptr::null::<NameProvider>()
            } else {
                &raw const (*(obj as *const GCed)).base_NameProvider
            },
            name_retrieval_mode,
        )
    }
}

impl internal_NameTrait_GCed_815fc {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithDynamicName {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithHeapRef {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithJSRef {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithTracedReference {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_2ec2 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ResetReferenceInDestructorObject {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ResettingPreFinalizer {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_Wrappable_a8a31 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_Wrappable_b4df7 {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_WrappedContext {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait_WrappedData {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_WrappedWithConservativeGCInCtor {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl internal_NameTrait_CompactableGCed_f634e {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait_CompactableHolder {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_EphemeronContainer {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_EphemeronContainerBacking {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_EphemeronKey {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_EphemeronValue {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithWeakMember {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait_DummyWrappable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(&raw const (*(obj as *const DummyWrappable)).base.base, name_retrieval_mode)
    }
}

impl NameTrait_ClassWithName {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl internal_NameTrait_GCed_9a3e5 {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_GCedWithDynamicName {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_WrappedContext {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl internal_NameTrait_CompactableGCed_f634e {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_GCedWithWeakMember {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_DummyWrappable {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_LargeNormalObject {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeNormalObject(), name_was_hidden: false }
    }
}

impl NameTrait_MovableSampledGCed {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_MovableSampledGCed(), name_was_hidden: false }
    }
}

impl NameTrait_MovableSampledHolder {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_MovableSampledHolder(), name_was_hidden: false }
    }
}

impl NameTrait_AlignedCustomPadding_16 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_AlignedCustomPadding_16(), name_was_hidden: false }
    }
}

impl NameTrait_AllocatingFinalizer {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_AllocatingFinalizer(), name_was_hidden: false }
    }
}

impl NameTrait_BaseWithVirtualDestructor {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_BaseWithVirtualDestructor(), name_was_hidden: false }
    }
}

impl NameTrait_BasicType {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_BasicType(), name_was_hidden: false }
    }
}

impl NameTrait_CallbackInCtor {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CallbackInCtor(), name_was_hidden: false }
    }
}

impl NameTrait_9d88 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_6ba5(), name_was_hidden: false }
    }
}

impl NameTrait_bdfb {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_988d(), name_was_hidden: false }
    }
}

impl internal_NameTrait_Child_483af {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_Child_36_21da4(), name_was_hidden: false }
    }
}

impl internal_NameTrait_Child_149f7 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_Child_36_33090(), name_was_hidden: false }
    }
}

impl NameTrait_ChildOfBaseWithVirtualDestructor {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ChildOfBaseWithVirtualDestructor(), name_was_hidden: false }
    }
}

impl NameTrait_Cloner_Persistent {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Cloner_Persistent(), name_was_hidden: false }
    }
}

impl NameTrait_Cloner_WeakPersistent {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Cloner_WeakPersistent(), name_was_hidden: false }
    }
}

impl NameTrait_Cloner_CrossThreadPersistent {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Cloner_CrossThreadPersistent(), name_was_hidden: false }
    }
}

impl NameTrait_Cloner_WeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Cloner_WeakCrossThreadPersistent(), name_was_hidden: false }
    }
}

impl internal_NameTrait_CompactableGCed_c28c3 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_CompactableGCed_36_89998(), name_was_hidden: false }
    }
}

impl internal_NameTrait_CompactableGCed_def29 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_CompactableGCed_36_0ae50(), name_was_hidden: false }
    }
}

impl NameTrait_CompactableHolder_10 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CompactableHolder_10(), name_was_hidden: false }
    }
}

impl NameTrait_CompactableHolder_1 {
    #[inline]
    pub unsafe fn GetNameFor(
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
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CompactableHolder_3(), name_was_hidden: false }
    }
}

impl NameTrait_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ConcurrentlyTraceable(), name_was_hidden: false }
    }
}

impl NameTrait_CustomGCed1 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomGCed1(), name_was_hidden: false }
    }
}

impl NameTrait_CustomGCed2 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomGCed2(), name_was_hidden: false }
    }
}

impl NameTrait_CustomGCedFinal1 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomGCedFinal1(), name_was_hidden: false }
    }
}

impl NameTrait_CustomGCedFinal2 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomGCedFinal2(), name_was_hidden: false }
    }
}

impl NameTrait_04ec {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_8cf8(), name_was_hidden: false }
    }
}

impl NameTrait_CustomPadding_16 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CustomPadding_16(), name_was_hidden: false }
    }
}

impl NameTrait_DefaultCompactableGCed {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DefaultCompactableGCed(), name_was_hidden: false }
    }
}

impl internal_NameTrait_DerivedGCed_044cd {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_DerivedGCed_36_c4fcc(), name_was_hidden: false }
    }
}

impl internal_NameTrait_DerivedGCed_d6816 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_DerivedGCed_36_5558a(), name_was_hidden: false }
    }
}

impl NameTrait_DestructionCounter {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DestructionCounter(), name_was_hidden: false }
    }
}

impl NameTrait_DoubleWordAligned {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DoubleWordAligned(), name_was_hidden: false }
    }
}

impl NameTrait_DynamicallySized {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DynamicallySized(), name_was_hidden: false }
    }
}

impl NameTrait_DynamicallySizedObject {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DynamicallySizedObject(), name_was_hidden: false }
    }
}

impl NameTrait_EphemeronHolder {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronHolder(), name_was_hidden: false }
    }
}

impl NameTrait_c2ff {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_95e1(), name_was_hidden: false }
    }
}

impl NameTrait_EphemeronHolderWithMixins {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronHolderWithMixins(), name_was_hidden: false }
    }
}

impl NameTrait_ExpectAtomicPause {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ExpectAtomicPause(), name_was_hidden: false }
    }
}

impl NameTrait_LargeFinalizable {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeFinalizable(), name_was_hidden: false }
    }
}

impl NameTrait_NormalFinalizable {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NormalFinalizable(), name_was_hidden: false }
    }
}

impl NameTrait_Foo {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Foo(), name_was_hidden: false }
    }
}

impl NameTrait_GCInDestructor {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCInDestructor(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_128_76b31 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_128_36_fbcf3(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_128_8799e {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_128_36_0edb3(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_128_be521 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_128_36_10d10(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_131072_bb7f1 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_131072_36_eacc8(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_131072_97e4e {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_131072_36_6b8cd(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_131072_3dac0 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_131072_36_39518(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_1_1440e {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_1_36_a0bcb(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_1_8d5ad {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_1_36_905be(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_1_7bb41 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_1_36_767ab(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_1_5c7ff {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_1_36_01b0c(), name_was_hidden: false }
    }
}

impl NameTrait_GCed_240 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCed_240(), name_was_hidden: false }
    }
}

impl NameTrait_GCed_256 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCed_256(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_32_24d77 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_32_36_4fe5c(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_32_f8d6c {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_32_36_f151a(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_32_430b9 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_32_36_a4e2a(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_64_fb428 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_64_36_1ecaf(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_64_e8181 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_64_36_9c43a(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_64_bc3c5 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_64_36_5f767(), name_was_hidden: false }
    }
}

impl NameTrait_GCed_65536 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCed_65536(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_8_5319d {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_8_36_43815(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_8_5ebf5 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_8_36_d56a9(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_baaf8 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_d9418(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_645e8 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_6d506(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_313ec {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_02b36(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_fbcf5 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_47989(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_094be {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_259ea(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_571f5 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_d12aa(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_eddb9 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_0145a(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_54a3f {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_5c19c(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_15a40 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_22397(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_20c10 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_ab246(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_fb6ad {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_09442(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_e7be3 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_4fa77(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_a1bbc {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_ec3bc(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_7dc20 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_28b76(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_9c81c {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_69d34(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_77f3c {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_be6a7(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_e1a11 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_a2b94(), name_was_hidden: false }
    }
}

impl NameTrait_GCedExpectSweepingOnOwningThread {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedExpectSweepingOnOwningThread(), name_was_hidden: false }
    }
}

impl NameTrait_GCedHolder_ConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedHolder_ConcurrentlyTraceable(), name_was_hidden: false }
    }
}

impl NameTrait_GCedHolder_GCed {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedHolder_GCed(), name_was_hidden: false }
    }
}

impl NameTrait_GCedHolder_GCedWithCallback {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedHolder_GCedWithCallback(), name_was_hidden: false }
    }
}

impl NameTrait_GCedHolder_Mixin {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedHolder_Mixin(), name_was_hidden: false }
    }
}

impl NameTrait_4606 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_1389(), name_was_hidden: false }
    }
}

impl NameTrait_GCedMixinApplication {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedMixinApplication(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithCallback_57542 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithCallback_36_5af3a(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithCallback_e447e {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithCallback_36_20f28(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithCallback_4f908 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithCallback_36_52335(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithCallbackAndChild(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithComposite {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithComposite(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithCompositeWithVtable(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithConstWeakMember {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithConstWeakMember(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithCustomWeakCallback_f1564 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithCustomWeakCallback_36_16787(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithCustomWeakCallback_87850 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithCustomWeakCallback_36_6d388(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithDestructor {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithDestructor(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithFinalizer {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithFinalizer(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithInConstructionCallback {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithInConstructionCallback(), name_was_hidden: false }
    }
}

impl NameTrait_c7df {
    #[inline]
    pub unsafe fn GetNameFor(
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
    pub unsafe fn GetNameFor(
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
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithInlinedArray_Small(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithInlinedArray {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithInlinedArray(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithMembers {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithMembers(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithMixin_4b973 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithMixin_36_03774(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithMixin_86c8d {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithMixin_36_f823c(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithMixin_029b9 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithMixin_36_b809b(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithMixin_17fa3 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithMixin_36_14afd(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithMixin_f2cd0 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithMixin_36_75dbf(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCedWithMixin_993c4 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCedWithMixin_36_cbdfa(), name_was_hidden: false }
    }
}

impl NameTrait_411b {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_2a10(), name_was_hidden: false }
    }
}

impl NameTrait_9b28 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_832a(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithMixins {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithMixins(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithMultipleComposite {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithMultipleComposite(), name_was_hidden: false }
    }
}

impl NameTrait_5a8b {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_cb4f(), name_was_hidden: false }
    }
}

impl NameTrait_11be {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_3c32(), name_was_hidden: false }
    }
}

impl NameTrait_8e90 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_33b2(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithPostConstructionCallback {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithPostConstructionCallback(), name_was_hidden: false }
    }
}

impl NameTrait_HeapAllocatedArray {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_HeapAllocatedArray(), name_was_hidden: false }
    }
}

impl NameTrait_Holder_GCedWithCallbackAndChild {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Holder_GCedWithCallbackAndChild(), name_was_hidden: false }
    }
}

impl internal_NameTrait_Holder_5403e {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_Holder_36_218dc(), name_was_hidden: false }
    }
}

impl internal_NameTrait_Holder_91046 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_Holder_36_97d59(), name_was_hidden: false }
    }
}

impl NameTrait_InConstructionWithYoungRef_1 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_InConstructionWithYoungRef_1(), name_was_hidden: false }
    }
}

impl NameTrait_InConstructionWithYoungRef_0 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_InConstructionWithYoungRef_0(), name_was_hidden: false }
    }
}

impl NameTrait_KeyWithCallback {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_KeyWithCallback(), name_was_hidden: false }
    }
}

impl NameTrait_LargeDoubleWordAligned {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeDoubleWordAligned(), name_was_hidden: false }
    }
}

impl NameTrait_016e {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_0665(), name_was_hidden: false }
    }
}

impl NameTrait_LargeObjectGCDuringCtor {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeObjectGCDuringCtor(), name_was_hidden: false }
    }
}

impl NameTrait_LargeSampledObject {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeSampledObject(), name_was_hidden: false }
    }
}

impl NameTrait_LinkedNode {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LinkedNode(), name_was_hidden: false }
    }
}

impl NameTrait_MixinInstanceWithoutTrace {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_MixinInstanceWithoutTrace(), name_was_hidden: false }
    }
}

impl NameTrait_MutatingPrefinalizer {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_MutatingPrefinalizer(), name_was_hidden: false }
    }
}

impl NameTrait_733d {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_4eb6(), name_was_hidden: false }
    }
}

impl NameTrait_NoName {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NoName(), name_was_hidden: false }
    }
}

impl NameTrait_LargeNonFinalizable {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeNonFinalizable(), name_was_hidden: false }
    }
}

impl NameTrait_NormalNonFinalizable {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NormalNonFinalizable(), name_was_hidden: false }
    }
}

impl NameTrait_NonTraceableGCed {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NonTraceableGCed(), name_was_hidden: false }
    }
}

impl NameTrait_NotCompactableGCed {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NotCompactableGCed(), name_was_hidden: false }
    }
}

impl NameTrait_NotConcurrentlyTraceable {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_NotConcurrentlyTraceable(), name_was_hidden: false }
    }
}

impl NameTrait_ObjectWithEphemeronPair {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ObjectWithEphemeronPair(), name_was_hidden: false }
    }
}

impl NameTrait_OtherBasicType {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_OtherBasicType(), name_was_hidden: false }
    }
}

impl NameTrait_OtherNoName {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_OtherNoName(), name_was_hidden: false }
    }
}

impl NameTrait_ParentWithMixinPointer {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ParentWithMixinPointer(), name_was_hidden: false }
    }
}

impl NameTrait_PointsBack {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_PointsBack(), name_was_hidden: false }
    }
}

impl NameTrait_RegularGCed {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_RegularGCed(), name_was_hidden: false }
    }
}

impl NameTrait_SampledObject {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SampledObject(), name_was_hidden: false }
    }
}

impl NameTrait_Large {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Large(), name_was_hidden: false }
    }
}

impl NameTrait_SimpleGCed_16 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SimpleGCed_16(), name_was_hidden: false }
    }
}

impl NameTrait_Small {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Small(), name_was_hidden: false }
    }
}

impl NameTrait_SimpleObject {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SimpleObject(), name_was_hidden: false }
    }
}

impl NameTrait_SubClass {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SubClass(), name_was_hidden: false }
    }
}

impl NameTrait_SubData {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SubData(), name_was_hidden: false }
    }
}

impl NameTrait_SuperClass {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_SuperClass(), name_was_hidden: false }
    }
}

impl NameTrait_TraceCounter {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TraceCounter(), name_was_hidden: false }
    }
}

impl NameTrait_TraceableGCed {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TraceableGCed(), name_was_hidden: false }
    }
}

impl NameTrait_WeakTableBacking {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_WeakTableBacking(), name_was_hidden: false }
    }
}

impl NameTrait_WeakTableHolder {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_WeakTableHolder(), name_was_hidden: false }
    }
}

impl NameTrait_GCedInherited {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedInherited(), name_was_hidden: false }
    }
}

impl NameTrait_ConsoleImpl {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ConsoleImpl(), name_was_hidden: false }
    }
}

impl NameTrait_BaseWithoutName {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_BaseWithoutName(), name_was_hidden: false }
    }
}

impl NameTrait_ExternalData {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ExternalData(), name_was_hidden: false }
    }
}

impl NameTrait_ExternalDataWithJSRef {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ExternalDataWithJSRef(), name_was_hidden: false }
    }
}

impl internal_NameTrait_GCed_815fc {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_GCed_36_a3703(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithCppHeapExternalJSRef(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithHeapRef {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithHeapRef(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithJSRef {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithJSRef(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithTracedReference {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithTracedReference(), name_was_hidden: false }
    }
}

impl NameTrait_2ec2 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_f67a(), name_was_hidden: false }
    }
}

impl NameTrait_ResetReferenceInDestructorObject {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ResetReferenceInDestructorObject(), name_was_hidden: false }
    }
}

impl NameTrait_ResettingPreFinalizer {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ResettingPreFinalizer(), name_was_hidden: false }
    }
}

impl internal_NameTrait_Wrappable_a8a31 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_Wrappable_36_4a4de(), name_was_hidden: false }
    }
}

impl internal_NameTrait_Wrappable_b4df7 {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_Wrappable_36_2d977(), name_was_hidden: false }
    }
}

impl NameTrait_WrappedData {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_WrappedData(), name_was_hidden: false }
    }
}

impl NameTrait_WrappedWithConservativeGCInCtor {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_WrappedWithConservativeGCInCtor(), name_was_hidden: false }
    }
}

impl NameTrait_CompactableHolder {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CompactableHolder(), name_was_hidden: false }
    }
}

impl NameTrait_EphemeronContainer {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronContainer(), name_was_hidden: false }
    }
}

impl NameTrait_EphemeronContainerBacking {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronContainerBacking(), name_was_hidden: false }
    }
}

impl NameTrait_EphemeronKey {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronKey(), name_was_hidden: false }
    }
}

impl NameTrait_EphemeronValue {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EphemeronValue(), name_was_hidden: false }
    }
}
