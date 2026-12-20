// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-object-inl.h, src/objects/heap-object.h

use crate::include::v8_internal::{Internals, kHeapObjectTag};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AcquireLoadTag, RelaxedLoadTag, kAcquireLoad, kRelaxedLoad};
use crate::src::common::ptr_compr::{ReadMaybeUnalignedValue, WriteMaybeUnalignedValue};
use crate::src::objects::casting::TryCast_HeapObject_Object_Tagged;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::map_word::MapWord;
use crate::src::objects::object_predicates::{IsHeapObject, IsSmi_0_usize, IsSmi_Tagged_Object};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::Union_Smi_b316;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

impl HeapObject {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// During garbage collection, the map word of a heap object does not
    /// necessarily contain a map pointer.
    #[inline]
    pub unsafe fn map_word_RelaxedLoadTag(this: *const Self, tag: RelaxedLoadTag) -> MapWord {
        <TaggedField<MapWord>>::Relaxed_Load_Map_Word(Tagged_HeapObject::new_HeapObject_ptr(this))
    }

    /// Access the map word using acquire load and release store.
    #[inline]
    pub unsafe fn map_word(this: *const Self, tag: AcquireLoadTag) -> MapWord {
        <TaggedField<MapWord>>::Acquire_Load_No_Unpack(Tagged_HeapObject::new_HeapObject_ptr(this), 0)
    }

    /// [map]: Contains a map which contains the object's reflective
    /// information.
    #[inline]
    pub unsafe fn map(this: *const Self) -> internal_Tagged_c3d49<Map> {
        Self::map_word_RelaxedLoadTag(this, kRelaxedLoad).ToMap()
    }

    /// Access the map using acquire load and release store.
    #[inline]
    pub unsafe fn map_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> internal_Tagged_c3d49<Map> {
        Self::map_word(this, kAcquireLoad).ToMap()
    }

    /// Returns the heap object's size in bytes
    #[inline]
    pub unsafe fn Size(this: *const Self) -> i32 { Self::SizeFromMap(this, Self::map(this)) }

    #[inline]
    pub unsafe fn SafeSize(this: *const Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        Self::SafeSizeFromMap(this, Self::map(this))
    }
}

#[inline(always)]
pub unsafe fn IsAbstractCode(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsAbstractCode(map_object)
}

#[inline(always)]
pub unsafe fn IsAccessorInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsAccessorInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsAccessorInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsAccessorInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsAccessorPair(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsAccessorPair_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsAccessorPair_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsAccessorPair(map_object)
}

#[inline(always)]
pub unsafe fn IsAliasedArgumentsEntry(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsAliasedArgumentsEntry_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsAliasedArgumentsEntry_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsAliasedArgumentsEntry(map_object)
}

#[inline(always)]
pub unsafe fn IsAllocationSite(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsAllocationSite_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsAllocationSite_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsAllocationSite(map_object)
}

#[inline(always)]
pub unsafe fn IsArrayBoilerplateDescription(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsArrayBoilerplateDescription_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsArrayBoilerplateDescription_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsArrayBoilerplateDescription(map_object)
}

#[inline(always)]
pub unsafe fn IsArrayList(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsArrayList(map_object)
}

#[inline(always)]
pub unsafe fn IsAsyncResumeTask(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsAsyncResumeTask_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsAsyncResumeTask_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsAsyncResumeTask(map_object)
}

#[inline(always)]
pub unsafe fn IsAtomRegExpData(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsAtomRegExpData(map_object)
}

#[inline(always)]
pub unsafe fn IsBigInt(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsBigInt_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsBigInt_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsBigInt(map_object)
}

#[inline(always)]
pub unsafe fn IsByteArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsByteArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsByteArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsByteArray(map_object)
}

#[inline(always)]
pub unsafe fn IsBytecodeArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsBytecodeArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsBytecodeArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsBytecodeArray(map_object)
}

#[inline(always)]
pub unsafe fn IsBytecodeWrapper(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsBytecodeWrapper_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsBytecodeWrapper_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsBytecodeWrapper(map_object)
}

#[inline(always)]
pub unsafe fn IsCallableJSFunction(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsCallableJSFunction_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsCallableJSFunction_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsCallableJSFunction(map_object)
}

#[inline(always)]
pub unsafe fn IsCallableTask(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsCallableTask(map_object)
}

#[inline(always)]
pub unsafe fn IsCallbackTask(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsCallbackTask_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsCallbackTask_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsCallbackTask(map_object)
}

#[inline(always)]
pub unsafe fn IsCell(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsCell_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsCell_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsCell(map_object)
}

#[inline(always)]
pub unsafe fn IsClassPositions(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsClassPositions_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsClassPositions_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsClassPositions(map_object)
}

#[inline(always)]
pub unsafe fn IsClosureFeedbackCellArray(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsClosureFeedbackCellArray(map_object)
}

#[inline(always)]
pub unsafe fn IsCode(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsCode_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsCode_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsCode(map_object)
}

#[inline(always)]
pub unsafe fn IsCodeWrapper(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsCodeWrapper_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsCodeWrapper_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsCodeWrapper(map_object)
}

#[inline(always)]
pub unsafe fn IsConsString(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsConsString(map_object)
}

#[inline(always)]
pub unsafe fn IsContext(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsContext_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsContext_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsContext(map_object)
}

#[inline(always)]
pub unsafe fn IsContextCell(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsContextCell_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsContextCell_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsContextCell(map_object)
}

#[inline(always)]
pub unsafe fn IsCppGCManagedBase(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsCppGCManagedBase_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsCppGCManagedBase_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsCppGCManagedBase(map_object)
}

#[inline(always)]
pub unsafe fn IsCppHeapExternalObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsCppHeapExternalObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsCppHeapExternalObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsCppHeapExternalObject(map_object)
}

#[inline(always)]
pub unsafe fn IsDataHandler(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsDataHandler_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsDataHandler_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsDataHandler(map_object)
}

#[inline(always)]
pub unsafe fn IsDebugInfo(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsDebugInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsDescriptorArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsDescriptorArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsDescriptorArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsDescriptorArray(map_object)
}

#[inline(always)]
pub unsafe fn IsDictionaryTemplateInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsDictionaryTemplateInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsDictionaryTemplateInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsDictionaryTemplateInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsEmbedderDataArray(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsEmbedderDataArray(map_object)
}

#[inline(always)]
pub unsafe fn IsEnumCache(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsEnumCache(map_object)
}

#[inline(always)]
pub unsafe fn IsEphemeronHashTable(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsEphemeronHashTable(map_object)
}

#[inline(always)]
pub unsafe fn IsErrorStackData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsErrorStackData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsErrorStackData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsErrorStackData(map_object)
}

#[inline(always)]
pub unsafe fn IsExposedTrustedObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsExposedTrustedObject(map_object)
}

#[inline(always)]
pub unsafe fn IsExternalOneByteString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsExternalOneByteString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsExternalOneByteString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsExternalOneByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsExternalString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsExternalString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsExternalString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsExternalString(map_object)
}

#[inline(always)]
pub unsafe fn IsExternalTwoByteString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsExternalTwoByteString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsExternalTwoByteString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsExternalTwoByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsFeedbackCell(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsFeedbackCell_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsFeedbackCell_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFeedbackCell(map_object)
}

#[inline(always)]
pub unsafe fn IsFeedbackMetadata(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFeedbackMetadata(map_object)
}

#[inline(always)]
pub unsafe fn IsFeedbackVector(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsFeedbackVector_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsFeedbackVector_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFeedbackVector(map_object)
}

#[inline(always)]
pub unsafe fn IsFiller(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFiller(map_object)
}

#[inline(always)]
pub unsafe fn IsFixedArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsFixedArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsFixedArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFixedArray(map_object)
}

#[inline(always)]
pub unsafe fn IsFixedArrayBase(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsFixedArrayBase_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsFixedArrayBase_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFixedArrayBase(map_object)
}

#[inline(always)]
pub unsafe fn IsFixedArrayExact(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsFixedArrayExact_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsFixedArrayExact_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFixedArrayExact(map_object)
}

#[inline(always)]
pub unsafe fn IsFixedDoubleArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsFixedDoubleArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsFixedDoubleArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFixedDoubleArray(map_object)
}

#[inline(always)]
pub unsafe fn IsForeign(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsForeign_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsForeign_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsForeign(map_object)
}

#[inline(always)]
pub unsafe fn IsFreeSpace(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFreeSpace(map_object)
}

#[inline(always)]
pub unsafe fn IsFreeSpaceOrFiller(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFreeSpaceOrFiller(map_object)
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsFunctionTemplateInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFunctionTemplateInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateRareData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsFunctionTemplateRareData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsFunctionTemplateRareData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsFunctionTemplateRareData(map_object)
}

#[inline(always)]
pub unsafe fn IsGlobalDictionary(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsGlobalDictionary(map_object)
}

#[inline(always)]
pub unsafe fn IsHashTable(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsHashTable(map_object)
}

#[inline(always)]
pub unsafe fn IsHeapNumber(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsHeapNumber_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsHeapNumber_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsHeapNumber(map_object)
}

#[inline(always)]
pub unsafe fn IsHole(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsHole(map_object)
}

#[inline(always)]
pub unsafe fn IsInstructionStream(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsInstructionStream(map_object)
}

#[inline(always)]
pub unsafe fn IsInterceptorInfo(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsInterceptorInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsInternalizedString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsInternalizedString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsInternalizedString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsInternalizedString(map_object)
}

#[inline(always)]
pub unsafe fn IsInterpreterData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsInterpreterData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsInterpreterData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsInterpreterData(map_object)
}

#[inline(always)]
pub unsafe fn IsIrRegExpData(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsIrRegExpData(map_object)
}

#[inline(always)]
pub unsafe fn IsJSApiObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSApiObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSApiObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSApiObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSApiWrapperObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSApiWrapperObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSArgumentsObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSArgumentsObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSArgumentsObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSArgumentsObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSArray(map_object)
}

#[inline(always)]
pub unsafe fn IsJSArrayBuffer(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSArrayBuffer_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSArrayBuffer_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSArrayBuffer(map_object)
}

#[inline(always)]
pub unsafe fn IsJSArrayBufferView(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSArrayBufferView_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSArrayBufferView_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSArrayBufferView(map_object)
}

#[inline(always)]
pub unsafe fn IsJSArrayConstructor(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSArrayConstructor(map_object)
}

#[inline(always)]
pub unsafe fn IsJSArrayIterator(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSArrayIterator(map_object)
}

#[inline(always)]
pub unsafe fn IsJSArrayIteratorPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSArrayIteratorPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSAsyncDisposableStack(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSAsyncDisposableStack_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSAsyncDisposableStack_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSAsyncDisposableStack(map_object)
}

#[inline(always)]
pub unsafe fn IsJSAsyncFunctionObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSAsyncFunctionObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSAsyncGeneratorObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSAsyncGeneratorObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSBoundFunction(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSBoundFunction_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSBoundFunction_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSBoundFunction(map_object)
}

#[inline(always)]
pub unsafe fn IsJSCollator(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSCollator_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSCollator_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSCollator(map_object)
}

#[inline(always)]
pub unsafe fn IsJSCollection(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSCollection(map_object)
}

#[inline(always)]
pub unsafe fn IsJSContextExtensionObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSContextExtensionObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSContextExtensionObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSContextExtensionObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSDataView(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSDataView_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSDataView_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSDataView(map_object)
}

#[inline(always)]
pub unsafe fn IsJSDate(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSDate_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSDate_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSDate(map_object)
}

#[inline(always)]
pub unsafe fn IsJSDateTimeFormat(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSDateTimeFormat_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSDateTimeFormat_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSDateTimeFormat(map_object)
}

#[inline(always)]
pub unsafe fn IsJSDeferredModuleNamespace(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSDeferredModuleNamespace_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSDeferredModuleNamespace_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSDeferredModuleNamespace(map_object)
}

#[inline(always)]
pub unsafe fn IsJSDisplayNames(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSDisplayNames_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSDisplayNames_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSDisplayNames(map_object)
}

#[inline(always)]
pub unsafe fn IsJSDisposableStackBase(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSDisposableStackBase(map_object)
}

#[inline(always)]
pub unsafe fn IsJSDurationFormat(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSDurationFormat_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSDurationFormat_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSDurationFormat(map_object)
}

#[inline(always)]
pub unsafe fn IsJSError(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSError_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSError_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSError(map_object)
}

#[inline(always)]
pub unsafe fn IsJSExternalObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSExternalObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSExternalObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSExternalObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSFinalizationRegistry(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSFinalizationRegistry_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSFinalizationRegistry_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSFinalizationRegistry(map_object)
}

#[inline(always)]
pub unsafe fn IsJSFunction(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSFunction_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSFunction_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSFunction(map_object)
}

#[inline(always)]
pub unsafe fn IsJSFunctionOrBoundFunctionOrWrappedFunction(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho)
        && IsJSFunctionOrBoundFunctionOrWrappedFunction_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSFunctionOrBoundFunctionOrWrappedFunction_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSFunctionOrBoundFunctionOrWrappedFunction(map_object)
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithPrototype(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSFunctionWithPrototype_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithPrototype_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSFunctionWithPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithoutPrototype(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSFunctionWithoutPrototype_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSFunctionWithoutPrototype_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSFunctionWithoutPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSGeneratorObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSGeneratorObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSGeneratorObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSGeneratorObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSGlobalObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSGlobalObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSGlobalObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSGlobalObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSGlobalProxy(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSGlobalProxy_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSGlobalProxy_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSGlobalProxy(map_object)
}

#[inline(always)]
pub unsafe fn IsJSIteratorPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSIteratorPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSListFormat(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSListFormat_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSListFormat_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSListFormat(map_object)
}

#[inline(always)]
pub unsafe fn IsJSLocale(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSLocale_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSLocale_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSLocale(map_object)
}

#[inline(always)]
pub unsafe fn IsJSMap(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSMap_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSMap_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSMap(map_object)
}

#[inline(always)]
pub unsafe fn IsJSMapIterator(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSMapIterator_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSMapIterator_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSMapIterator(map_object)
}

#[inline(always)]
pub unsafe fn IsJSMapIteratorPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSMapIteratorPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSMessageObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSMessageObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSMessageObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSMessageObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSModuleNamespace(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSModuleNamespace_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSModuleNamespace_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSModuleNamespace(map_object)
}

#[inline(always)]
pub unsafe fn IsJSNumberFormat(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSNumberFormat_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSNumberFormat_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSNumberFormat(map_object)
}

#[inline(always)]
pub unsafe fn IsJSObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSObject(map_object)
}

#[inline]
pub unsafe fn IsJSObjectExact(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSObjectExact_Tagged_HeapObject(ho)
}

#[inline]
pub unsafe fn IsJSObjectExact_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSObjectExact(map_object)
}

#[inline(always)]
pub unsafe fn IsJSObjectPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSObjectPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSPluralRules(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSPluralRules_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSPluralRules_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSPluralRules(map_object)
}

#[inline(always)]
pub unsafe fn IsJSPrimitiveWrapper(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSPrimitiveWrapper_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSPrimitiveWrapper_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSPrimitiveWrapper(map_object)
}

#[inline(always)]
pub unsafe fn IsJSPromise(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSPromise_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSPromise_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSPromise(map_object)
}

#[inline(always)]
pub unsafe fn IsJSPromiseConstructor(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSPromiseConstructor(map_object)
}

#[inline(always)]
pub unsafe fn IsJSPromisePrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSPromisePrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSProxy(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSProxy_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSProxy_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSProxy(map_object)
}

#[inline(always)]
pub unsafe fn IsJSRabGsabDataView(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSRabGsabDataView_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSRabGsabDataView_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSRabGsabDataView(map_object)
}

#[inline(always)]
pub unsafe fn IsJSRawJson(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSRawJson_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSRawJson_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSRawJson(map_object)
}

#[inline(always)]
pub unsafe fn IsJSReceiver(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSReceiver_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSReceiver_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSReceiver(map_object)
}

#[inline(always)]
pub unsafe fn IsJSRegExp(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSRegExp_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSRegExp_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSRegExp(map_object)
}

#[inline(always)]
pub unsafe fn IsJSRegExpConstructor(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSRegExpConstructor(map_object)
}

#[inline(always)]
pub unsafe fn IsJSRegExpPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSRegExpPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSRelativeTimeFormat(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSRelativeTimeFormat_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSRelativeTimeFormat_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSRelativeTimeFormat(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSegmentIterator(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSSegmentIterator_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSSegmentIterator_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSegmentIterator(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSegmenter(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSSegmenter_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSSegmenter_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSegmenter(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSegments(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSSegments_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSSegments_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSegments(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSet(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSSet_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSSet_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSet(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSetIterator(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSSetIterator_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSSetIterator_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSetIterator(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSetIteratorPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSetIteratorPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSetPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSetPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSetValueIterator(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSetValueIterator(map_object)
}

#[inline(always)]
pub unsafe fn IsJSShadowRealm(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSShadowRealm_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSShadowRealm_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSShadowRealm(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSpecialObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSpecialObject(map_object)
}

#[inline(always)]
pub unsafe fn IsJSStringIterator(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSStringIterator(map_object)
}

#[inline(always)]
pub unsafe fn IsJSStringIteratorPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSStringIteratorPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSSyncDisposableStack(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSSyncDisposableStack_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSSyncDisposableStack_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSSyncDisposableStack(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTemporalDuration(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTemporalDuration_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTemporalDuration_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTemporalDuration(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTemporalInstant(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTemporalInstant_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTemporalInstant_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTemporalInstant(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDate(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTemporalPlainDate_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDate_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTemporalPlainDate(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDateTime(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTemporalPlainDateTime_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainDateTime_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTemporalPlainDateTime(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainMonthDay(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTemporalPlainMonthDay_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainMonthDay_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTemporalPlainMonthDay(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainTime(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTemporalPlainTime_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainTime_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTemporalPlainTime(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainYearMonth(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTemporalPlainYearMonth_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTemporalPlainYearMonth_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTemporalPlainYearMonth(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTemporalZonedDateTime(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTemporalZonedDateTime_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTemporalZonedDateTime_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTemporalZonedDateTime(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTypedArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSTypedArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSTypedArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTypedArray(map_object)
}

#[inline(always)]
pub unsafe fn IsJSTypedArrayPrototype(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSTypedArrayPrototype(map_object)
}

#[inline(always)]
pub unsafe fn IsJSV8BreakIterator(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSV8BreakIterator_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSV8BreakIterator_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSV8BreakIterator(map_object)
}

#[inline(always)]
pub unsafe fn IsJSWeakCollection(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSWeakCollection_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSWeakCollection_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSWeakCollection(map_object)
}

#[inline(always)]
pub unsafe fn IsJSWeakMap(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSWeakMap_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSWeakMap_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSWeakMap(map_object)
}

#[inline(always)]
pub unsafe fn IsJSWeakRef(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSWeakRef_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSWeakRef_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSWeakRef(map_object)
}

#[inline(always)]
pub unsafe fn IsJSWeakSet(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSWeakSet_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSWeakSet_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSWeakSet(map_object)
}

#[inline(always)]
pub unsafe fn IsJSWrappedFunction(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsJSWrappedFunction_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsJSWrappedFunction_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsJSWrappedFunction(map_object)
}

#[inline(always)]
pub unsafe fn IsLoadHandler(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsLoadHandler_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsLoadHandler_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsLoadHandler(map_object)
}

#[inline(always)]
pub unsafe fn IsMap(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsMap_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsMap_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsMap(map_object)
}

#[inline(always)]
pub unsafe fn IsModule(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsModule_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsModule_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsModule(map_object)
}

#[inline(always)]
pub unsafe fn IsModuleRequest(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsModuleRequest_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsModuleRequest_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsModuleRequest(map_object)
}

#[inline(always)]
pub unsafe fn IsName(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsName_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsName_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsName(map_object)
}

#[inline(always)]
pub unsafe fn IsNameDictionary(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsNameDictionary_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsNameDictionary_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsNameDictionary(map_object)
}

#[inline(always)]
pub unsafe fn IsNameToIndexHashTable(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsNameToIndexHashTable_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsNameToIndexHashTable_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsNameToIndexHashTable(map_object)
}

#[inline(always)]
pub unsafe fn IsNativeContext(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsNativeContext_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsNativeContext_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsNativeContext(map_object)
}

#[inline(always)]
pub unsafe fn IsNumberDictionary(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsNumberDictionary_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsNumberDictionary_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsNumberDictionary(map_object)
}

#[inline(always)]
pub unsafe fn IsObjectBoilerplateDescription(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsObjectBoilerplateDescription_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsObjectBoilerplateDescription_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsObjectBoilerplateDescription(map_object)
}

#[inline(always)]
pub unsafe fn IsObjectTemplateInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsObjectTemplateInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsObjectTemplateInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsObjectTemplateInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsOddball(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsOddball_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsOddball_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsOddball(map_object)
}

#[inline(always)]
pub unsafe fn IsOrderedHashMap(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsOrderedHashMap(map_object)
}

#[inline(always)]
pub unsafe fn IsOrderedHashSet(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsOrderedHashSet_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsOrderedHashSet_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsOrderedHashSet(map_object)
}

#[inline(always)]
pub unsafe fn IsOrderedNameDictionary(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsOrderedNameDictionary(map_object)
}

#[inline(always)]
pub unsafe fn IsPreparseData(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPreparseData(map_object)
}

#[inline(always)]
pub unsafe fn IsPrimitiveHeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPrimitiveHeapObject(map_object)
}

#[inline(always)]
pub unsafe fn IsPromiseCapability(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPromiseCapability_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPromiseCapability_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPromiseCapability(map_object)
}

#[inline(always)]
pub unsafe fn IsPromiseFulfillReactionJobTask(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPromiseFulfillReactionJobTask(map_object)
}

#[inline(always)]
pub unsafe fn IsPromiseReaction(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPromiseReaction_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPromiseReaction_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPromiseReaction(map_object)
}

#[inline(always)]
pub unsafe fn IsPromiseReactionJobTask(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPromiseReactionJobTask_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPromiseReactionJobTask_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPromiseReactionJobTask(map_object)
}

#[inline(always)]
pub unsafe fn IsPromiseRejectReactionJobTask(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPromiseRejectReactionJobTask(map_object)
}

#[inline(always)]
pub unsafe fn IsPromiseResolveThenableJobTask(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPromiseResolveThenableJobTask_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPromiseResolveThenableJobTask_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPromiseResolveThenableJobTask(map_object)
}

#[inline(always)]
pub unsafe fn IsPropertyArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPropertyArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPropertyArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPropertyArray(map_object)
}

#[inline(always)]
pub unsafe fn IsPropertyCell(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPropertyCell_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPropertyCell_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPropertyCell(map_object)
}

#[inline(always)]
pub unsafe fn IsPropertyDictionary(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPropertyDictionary_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPropertyDictionary_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPropertyDictionary(map_object)
}

#[inline(always)]
pub unsafe fn IsPrototypeInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPrototypeInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPrototypeInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPrototypeInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsPrototypeSharedClosureInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsPrototypeSharedClosureInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsPrototypeSharedClosureInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsPrototypeSharedClosureInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsRegExpBoilerplateDescription(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsRegExpBoilerplateDescription_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsRegExpBoilerplateDescription_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsRegExpBoilerplateDescription(map_object)
}

#[inline(always)]
pub unsafe fn IsRegExpData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsRegExpData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsRegExpData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsRegExpData(map_object)
}

#[inline(always)]
pub unsafe fn IsRegExpDataWrapper(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsRegExpDataWrapper_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsRegExpDataWrapper_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsRegExpDataWrapper(map_object)
}

#[inline(always)]
pub unsafe fn IsScopeInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsScopeInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsScopeInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsScopeInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsScript(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsScript_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsScript_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsScript(map_object)
}

#[inline(always)]
pub unsafe fn IsScriptContextTable(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsScriptContextTable_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsScriptContextTable_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsScriptContextTable(map_object)
}

#[inline(always)]
pub unsafe fn IsSeqOneByteString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsSeqOneByteString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsSeqOneByteString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSeqOneByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsSeqString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsSeqString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsSeqString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSeqString(map_object)
}

#[inline(always)]
pub unsafe fn IsSeqTwoByteString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsSeqTwoByteString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsSeqTwoByteString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSeqTwoByteString(map_object)
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsSharedFunctionInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsSharedFunctionInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSharedFunctionInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsSlicedString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsSlicedString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsSlicedString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSlicedString(map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashMap(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSmallOrderedHashMap(map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedHashSet(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSmallOrderedHashSet(map_object)
}

#[inline(always)]
pub unsafe fn IsSmallOrderedNameDictionary(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSmallOrderedNameDictionary(map_object)
}

#[inline(always)]
pub unsafe fn IsSourceTextModule(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsSourceTextModule_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsSourceTextModule_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSourceTextModule(map_object)
}

#[inline(always)]
pub unsafe fn IsStackTraceInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsStackTraceInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsStackTraceInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsStackTraceInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsStoreHandler(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsStoreHandler_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsStoreHandler_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsStoreHandler(map_object)
}

#[inline(always)]
pub unsafe fn IsString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsString(map_object)
}

#[inline(always)]
pub unsafe fn IsSymbol(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsSymbol_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsSymbol_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSymbol(map_object)
}

#[inline(always)]
pub unsafe fn IsSyntheticModule(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsSyntheticModule(map_object)
}

#[inline(always)]
pub unsafe fn IsTemplateInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsTemplateInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsTemplateInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsTemplateInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsTemplateObjectDescription(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsTemplateObjectDescription_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsTemplateObjectDescription_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsTemplateObjectDescription(map_object)
}

#[inline(always)]
pub unsafe fn IsThinString(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsThinString_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsThinString_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsThinString(map_object)
}

#[inline]
pub unsafe fn IsThinString_Tagged_HeapObject_AcquireLoadTag(obj: Tagged_HeapObject, p2: AcquireLoadTag) -> bool {
    let map_object = HeapObject::map_AcquireLoadTag(obj.op_arrow(), kAcquireLoad);
    crate::src::objects::instance_type::IsThinString(map_object)
}

#[inline(always)]
pub unsafe fn IsTransitionArray(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsTransitionArray(map_object)
}

#[inline(always)]
pub unsafe fn IsTrustedByteArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsTrustedByteArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsTrustedByteArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsTrustedByteArray(map_object)
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsTrustedFixedArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsTrustedFixedArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsTrustedFixedArray(map_object)
}

#[inline(always)]
pub unsafe fn IsTrustedObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsTrustedObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsTrustedObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsTrustedObject(map_object)
}

#[inline(always)]
pub unsafe fn IsTuple2(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsTuple2_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsTuple2_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsTuple2(map_object)
}

#[inline(always)]
pub unsafe fn IsTypedArrayConstructor(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsTypedArrayConstructor(map_object)
}

#[inline(always)]
pub unsafe fn IsUncompiledData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsUncompiledData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsUncompiledData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsUncompiledData(map_object)
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsUncompiledDataWithPreparseData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsUncompiledDataWithPreparseData(map_object)
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithPreparseDataAndJob(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsUncompiledDataWithPreparseDataAndJob(map_object)
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsUncompiledDataWithoutPreparseData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsUncompiledDataWithoutPreparseData(map_object)
}

#[inline(always)]
pub unsafe fn IsUncompiledDataWithoutPreparseDataWithJob(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsUncompiledDataWithoutPreparseDataWithJob(map_object)
}

#[inline(always)]
pub unsafe fn IsUninitializedHeapNumber(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsUninitializedHeapNumber_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsUninitializedHeapNumber_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsUninitializedHeapNumber(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmArray(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmCapiFunctionData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmCapiFunctionData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmCapiFunctionData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmCapiFunctionData(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmContinuationObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmContinuationObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmContinuationObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmContinuationObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmCustomMap(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmCustomMap_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmCustomMap_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmCustomMap(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmCustomMapWrapper(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmCustomMapWrapper_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmCustomMapWrapper_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmCustomMapWrapper(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmDispatchTable(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmDispatchTable(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmExceptionPackage(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmExceptionPackage_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmExceptionPackage_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmExceptionPackage(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmExceptionTag(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmExceptionTag_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmExceptionTag_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmExceptionTag(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmExportedFunctionData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmExportedFunctionData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmExportedFunctionData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmExportedFunctionData(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmFuncRef(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmFuncRef_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmFuncRef_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmFuncRef(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmFunctionData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmFunctionData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmFunctionData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmFunctionData(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmGlobalObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmGlobalObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmGlobalObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmGlobalObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmImportData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmImportData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmImportData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmImportData(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmInstanceObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmInstanceObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmInstanceObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmInstanceObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmMemoryObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmMemoryObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmMemoryObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmMemoryObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmModuleObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmModuleObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmModuleObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmModuleObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmResumeData(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmResumeData_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmResumeData_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmResumeData(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmStringViewIter(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmStringViewIter_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmStringViewIter_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmStringViewIter(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmStruct(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmStruct_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmStruct_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmStruct(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmSuspendingObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmSuspendingObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmSuspendingObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmSuspendingObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmTableObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmTableObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmTableObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmTableObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmTagObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmTagObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmTagObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmTagObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmTrustedInstanceData(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmTrustedInstanceData(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmTypeInfo(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmTypeInfo_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmTypeInfo_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmTypeInfo(map_object)
}

#[inline(always)]
pub unsafe fn IsWasmValueObject(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWasmValueObject_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWasmValueObject_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWasmValueObject(map_object)
}

#[inline(always)]
pub unsafe fn IsWeakArrayList(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWeakArrayList_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWeakArrayList_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWeakArrayList(map_object)
}

#[inline(always)]
pub unsafe fn IsWeakCell(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWeakCell(map_object)
}

#[inline(always)]
pub unsafe fn IsWeakFixedArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWeakFixedArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWeakFixedArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWeakFixedArray(map_object)
}

#[inline(always)]
pub unsafe fn IsWeakHomomorphicFixedArray(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsWeakHomomorphicFixedArray_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsWeakHomomorphicFixedArray_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    let map_object = HeapObject::map(obj.op_arrow());
    crate::src::objects::instance_type::IsWeakHomomorphicFixedArray(map_object)
}

#[inline(always)]
pub unsafe fn IsDependentCode(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsDependentCode_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsDependentCode_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    IsWeakArrayList_Tagged_HeapObject(obj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_ByteArray {
    pub _empty: u8,
}

impl CastTraits_ByteArray {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsByteArray(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsByteArray_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_ExternalOneByteString {
    pub _empty: u8,
}

impl CastTraits_ExternalOneByteString {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsExternalOneByteString_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_ExternalString {
    pub _empty: u8,
}

impl CastTraits_ExternalString {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsExternalString_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_FixedArray {
    pub _empty: u8,
}

impl CastTraits_FixedArray {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsFixedArray(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool {
        IsFixedArray_Tagged_HeapObject(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_FreeSpace {
    pub _empty: u8,
}

impl CastTraits_FreeSpace {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsFreeSpace(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_HeapNumber {
    pub _empty: u8,
}

impl CastTraits_HeapNumber {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsHeapNumber(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool {
        IsHeapNumber_Tagged_HeapObject(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_InternalizedString {
    pub _empty: u8,
}

impl CastTraits_InternalizedString {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsInternalizedString(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool {
        IsInternalizedString_Tagged_HeapObject(value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_JSProxy {
    pub _empty: u8,
}

impl CastTraits_JSProxy {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsJSProxy_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Map {
    pub _empty: u8,
}

impl CastTraits_Map {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsMap(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsMap_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Name {
    pub _empty: u8,
}

impl CastTraits_Name {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsName_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_ScopeInfo {
    pub _empty: u8,
}

impl CastTraits_ScopeInfo {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsScopeInfo(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsScopeInfo_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_SeqOneByteString {
    pub _empty: u8,
}

impl CastTraits_SeqOneByteString {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsSeqOneByteString_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_SlicedString {
    pub _empty: u8,
}

impl CastTraits_SlicedString {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsSlicedString(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_String_ {
    pub _empty: u8,
}

impl CastTraits_String_ {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsString(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsString_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Symbol {
    pub _empty: u8,
}

impl CastTraits_Symbol {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsSymbol(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsSymbol_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_ThinString {
    pub _empty: u8,
}

impl CastTraits_ThinString {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsThinString_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_AccessorPair {
    pub _empty: u8,
}

impl CastTraits_AccessorPair {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsAccessorPair(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_ArrayBoilerplateDescription {
    pub _empty: u8,
}

impl CastTraits_ArrayBoilerplateDescription {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsArrayBoilerplateDescription_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_PrototypeInfo {
    pub _empty: u8,
}

impl CastTraits_PrototypeInfo {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsPrototypeInfo(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_PrototypeSharedClosureInfo {
    pub _empty: u8,
}

impl CastTraits_PrototypeSharedClosureInfo {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsPrototypeSharedClosureInfo(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_RegExpDataWrapper {
    pub _empty: u8,
}

impl CastTraits_RegExpDataWrapper {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsRegExpDataWrapper_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Script {
    pub _empty: u8,
}

impl CastTraits_Script {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsScript(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsScript_Tagged_HeapObject(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_Tuple2 {
    pub _empty: u8,
}

impl CastTraits_Tuple2 {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_Object) -> bool { IsTuple2(value) }

    #[inline]
    pub unsafe fn AllowFrom_Tagged_HeapObject(value: Tagged_HeapObject) -> bool { IsTuple2_Tagged_HeapObject(value) }
}

#[inline]
pub unsafe fn IsJSError_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsJSError_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn op_eq(obj: *const HeapObject, ptr: TaggedImpl<1, usize>) -> bool {
    Tagged_HeapObject::new_HeapObject_ptr(obj).base.op_eq::<1>(ptr)
}

#[inline]
pub unsafe fn op_eq_TaggedImpl_1_usize(ptr: TaggedImpl<1, usize>, obj: *const HeapObject) -> bool {
    ptr.op_eq::<1>(Tagged_HeapObject::new_HeapObject_ptr(obj).base)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationWitness {
    pub object_: Tagged_HeapObject,
    pub roots_: ReadOnlyRoots,
    pub write_barrier_mode_: WriteBarrierMode,
}

impl AllocationWitness {
    #[inline]
    pub unsafe fn object(this: *const Self) -> *mut HeapObject { (*this).object_.op_deref() }

    #[inline]
    pub unsafe fn roots(this: *const Self) -> ReadOnlyRoots { (*this).roots_ }

    #[inline]
    pub unsafe fn write_barrier_mode(this: *const Self) -> WriteBarrierMode { (*this).write_barrier_mode_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObject {
    pub map_: TaggedMember<Map>,
}

impl HeapObject {
    /// Converts an address to a HeapObject pointer.
    #[inline]
    pub unsafe fn FromAddress(address: usize) -> Tagged_HeapObject {
        Tagged_HeapObject::new_usize(address.wrapping_add(kHeapObjectTag as usize))
    }

    /// Returns the address of this HeapObject.
    #[inline]
    pub unsafe fn address(this: *const Self) -> usize { this as usize }

    /// Compatibility with old code expecting HeapObject to be a tagged wrapper.
    /// TODO(leszeks): Remove this.
    #[inline]
    pub unsafe fn ptr(this: *const Self) -> usize { Self::address(this).wrapping_add(kHeapObjectTag as usize) }

    #[inline]
    pub unsafe fn ReadField<T: Copy>(this: *const Self, offset: usize) -> T {
        ReadMaybeUnalignedValue::<T>(Self::field_address(this, offset))
    }

    #[inline]
    pub unsafe fn WriteField<T: Copy>(this: *const Self, offset: usize, value: T) {
        WriteMaybeUnalignedValue::<T>(Self::field_address(this, offset), value);
    }

    /// Static overwrites of TaggedImpl's IsSmi/IsHeapObject, to avoid conflicts
    /// with IsSmi(Tagged<HeapObject>) inside HeapObject subclasses' methods.
    pub unsafe fn IsSmi<T: Copy>(obj: internal_Tagged_351e1<T, Tagged_Object>) -> bool { IsSmi_Tagged_Object(obj.base) }

    #[inline]
    pub unsafe fn field_address(this: *const Self, offset: usize) -> usize { Self::address(this).wrapping_add(offset) }
}

pub type HeapObject_VerificationMode = i32;
pub mod heap_object_verification_mode {
    pub const kSafeMapTransition: i32 = 0;
    pub const kPotentialLayoutChange: i32 = 1;
}

pub type HeapObject_EmitWriteBarrier = i32;
pub mod heap_object_emit_write_barrier {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}

impl HeapObject {
    #[inline]
    pub unsafe fn op_new(size: usize, witness: *const AllocationWitness) -> *mut rt::c_void {
        AllocationWitness::object(witness) as *mut rt::c_void
    }
}

const _: () = assert!(offset_of!(HeapObject, map_) == Internals::kHeapObjectMapOffset as usize);

impl HeapObject {
    pub unsafe fn IsSmi_Object(obj: Tagged_Object) -> bool { IsSmi_Tagged_Object(obj) }

    pub unsafe fn IsSmi_MaybeObject(obj: Tagged_MaybeObject) -> bool { IsSmi_0_usize(obj.base) }

    pub unsafe fn IsHeapObject_Object(obj: Tagged_Object) -> bool { IsHeapObject(obj) }

    pub unsafe fn IsHeapObject_0a81(obj: internal_Tagged_351e1<Union_Smi_b316, Tagged_Object>) -> bool {
        IsHeapObject(obj.base)
    }
}

impl Tagged_HeapObject {
    /// Define Tagged<HeapObject> now that HeapObject exists.
    #[inline(always)]
    pub unsafe fn op_deref(self) -> *mut HeapObject { self.ToRawPtr() }

    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut HeapObject { self.ToRawPtr() }

    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut HeapObject { self.address() as *mut HeapObject }
}

pub const TAG: usize = 1;

/// The part of an address that all objects of the cage share.
pub const CAGE: usize = !0xffff_ffff;

// Offsets of fields.
pub const TYPE_AND_BITS: usize = core::mem::offset_of!(Map, instance_type_);

pub const BIT_FIELD_3: usize = core::mem::offset_of!(Map, bit_field3_);

pub const PROTOTYPE: usize = core::mem::offset_of!(Map, prototype_);

pub const DESCRIPTORS: usize = core::mem::offset_of!(Map, instance_descriptors_);

pub const ENTRIES: usize = core::mem::offset_of!(DescriptorArray, flexible_array_member_data_);

pub const PROPERTIES: usize = core::mem::offset_of!(JSReceiver, properties_or_hash_);

pub const ELEMENTS: usize = core::mem::offset_of!(JSObject, elements_);

pub const LENGTH: usize = core::mem::offset_of!(FixedArrayBase, length_);

/// The first element of an array.
pub const FIRST: usize = size_of::<FixedArrayBase>();

// Of Map::Bits3, and the kind of elements above the two other bits of Map::Bits2.
pub const DESCRIPTORS_SHIFT: u32 = 10;

pub const DESCRIPTORS_MASK: u32 = 1023;

pub const IS_DICTIONARY_MAP: u32 = 1 << 21;

pub const KIND_SHIFT: u32 = 26;

const kChecked: () =
    assert!(size_of::<HeapObject>() == 4 && core::mem::offset_of!(Map, bit_field2_) == TYPE_AND_BITS + 3);

/// The 4 bytes at an offset of an object.
#[inline(always)]
pub unsafe fn word(object: usize, offset: usize) -> u32 {
    *(object.wrapping_add(offset).wrapping_sub(TAG) as *const u32)
}

/// The object that a field names.
#[inline(always)]
pub unsafe fn object_at(object: usize, offset: usize) -> usize {
    (object & CAGE).wrapping_add(word(object, offset) as usize)
}

/// The instance type of an object. A `word` there also has the first two fields of bits of its map.
#[inline(always)]
pub unsafe fn type_of(object: usize) -> u32 {
    *(object_at(object, 0).wrapping_add(TYPE_AND_BITS - TAG) as *const u16) as u32
}

/// The object of a handle, whatever its type is.
#[inline(always)]
pub unsafe fn object_of<Handle: Copy>(handle: Handle) -> usize { *rt::bit_cast::<Handle, *const usize>(handle) }
