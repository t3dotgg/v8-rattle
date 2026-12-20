// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-inl.h, src/objects/map.cc, src/objects/map.h

use crate::instance_types;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::min::min_i32;
use crate::lib::__atomic::atomic::{__atomic_base_u8_0, atomic_u8};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::string::string;
use crate::src::base::hashing::Hasher;
use crate::src::base::logging::{CmpEQImpl_i32_i32, CmpLEImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::numerics::safe_conversions::checked_cast_u8_CheckOnFailure_i32;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::assert_scope::{AllowJSObjectModification, DisallowDeoptimization, DisallowGarbageCollection};
use crate::src::common::globals::{
    AcquireLoadTag, ConcurrencyMode, ExtendedMapKind, IsConcurrent, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag,
    StoreOrigin, allocation_type, concurrency_mode, extended_map_kind, kAcquireLoad, kMaxUInt8, kRelaxedLoad,
    kRelaxedStore, kReleaseStore, kTaggedSize, kTaggedSizeLog2, store_origin,
};
use crate::src::copies::base::flags::Flags_DependencyGroup_u32;
use crate::src::copies::base::logging::{
    CmpEQImpl_5af9, CmpGEImpl_InstanceType_InstanceType, CmpLEImpl_u32_i32, CmpLEImpl_u32_u32, CmpLTImpl_u32_i32,
};
use crate::src::copies::base::macros::IsAligned_i32_i32;
use crate::src::copies::lib::__atomic::atomic::{
    __atomic_base_Bits1_0, __atomic_base_Bits3_0, __atomic_base_BitsEx_0, __atomic_base_u16_0, atomic_Bits1,
    atomic_Bits3, atomic_BitsEx, atomic_u16,
};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_4630d;
use crate::src::copies::lib::__optional::optional::{
    optional_InstanceType, optional_Tagged_JSFunction, optional_Tagged_Map,
};
use crate::src::copies::lib::span::span_DirectHandle_Map;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_AccessorPair, DirectHandle_DescriptorArray, DirectHandle_FieldType, DirectHandle_HeapObject,
    DirectHandle_JSPrototype, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NormalizedMapCache, DirectHandle_Object, DirectHandle_PrototypeInfo, DirectHandle_Symbol,
    DirectHandle_WeakFixedArray, Handle_Map, Handle_Union_Smi_Cell, direct_handle_DescriptorArray, direct_handle_Map,
    direct_handle_Object, direct_handle_PrototypeInfo_Tagged_PrototypeInfo, handle_Cell, handle_Map, handle_Smi,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_Map, MaybeDirectHandle_Name, MaybeHandle_Map, MaybeObjectDirectHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::bit_field_group::{
    BitFieldGroup_Bits1_u8, BitFieldGroup_Bits2_u8, BitFieldGroup_Bits3_u32, BitFieldGroup_BitsEx_u8,
};
use crate::src::objects::casting::{
    Cast_6bac, Cast_83d1, Cast_9b86, Cast_AccessorPair_Object_DirectHandle, Cast_Cell_Object_Tagged,
    Cast_DependentCode_Object_Tagged, Cast_DescriptorArray_3c5d, Cast_FieldType_HeapObject_Tagged,
    Cast_FieldType_MaybeObject_Tagged, Cast_HeapObject_Object_Tagged, Cast_JSFunction_Object_Tagged,
    Cast_JSInterceptorMap_Map_Tagged, Cast_JSObject_79e8, Cast_JSObject_JSReceiver_DirectHandle,
    Cast_JSPrototype_HeapObject_Tagged, Cast_JSReceiver_HeapObject_Tagged, Cast_JSReceiver_Object_Tagged,
    Cast_Map_HeapObject_Tagged, Cast_Map_Object_Tagged, Cast_Map_e0dc, Cast_NativeContext_Object_Tagged,
    Cast_NumberDictionary_Object_Tagged, Cast_PrototypeInfo_7e68, Cast_PrototypeInfo_Object_Tagged,
    Cast_WasmCustomMap_Map_DirectHandle, Cast_WasmTypeInfo_Object_Tagged, Cast_WeakFixedArray_HeapObject_Tagged,
    Cast_d283, Is_Map_Union_DependentCode_Map, TryCast_2ccd, TryCast_HeapObject_Object_Tagged,
    UncheckedCast_ExtendedMap_Map, UncheckedCast_ExtendedMap_Map_Tagged_Map, UncheckedCast_JSPrototype_HeapObject,
    UncheckedCast_Map_HeapObject_Tagged_HeapObject,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::Context;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, FAST_SLOPPY_ARGUMENTS_ELEMENTS, FAST_STRING_WRAPPER_ELEMENTS,
    GetNextTransitionElementsKind, HOLEY_ELEMENTS, HOLEY_FROZEN_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS,
    HOLEY_SEALED_ELEMENTS, IsAnyNonextensibleElementsKind, IsDictionaryElementsKind, IsFastElementsKind,
    IsFastPackedElementsKind, IsFrozenElementsKind, IsMoreGeneralElementsKindTransition, IsNonextensibleElementsKind,
    IsSealedElementsKind, IsSloppyArgumentsElementsKind, IsSlowArgumentsElementsKind, IsStringWrapperElementsKind,
    IsTerminalElementsKind, IsTransitionElementsKind, IsTransitionableFastElementsKind, IsTypedArrayElementsKind,
    IsTypedArrayOrRabGsabTypedArrayElementsKind, IsWasmArrayElementsKind, PACKED_ELEMENTS, PACKED_FROZEN_ELEMENTS,
    PACKED_NONEXTENSIBLE_ELEMENTS, PACKED_SEALED_ELEMENTS, SLOW_SLOPPY_ARGUMENTS_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS, TERMINAL_FAST_ELEMENTS_KIND, kElementsKindCount,
};
use crate::src::objects::field_type::{FieldType, IsAny, IsClass};
use crate::src::objects::fixed_array::{TaggedArrayBase_WeakFixedArray_MaybeObject, WeakFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsDependentCode, IsMap, IsMap_Tagged_HeapObject, IsNativeContext, IsPrototypeInfo,
    IsWeakFixedArray_Tagged_HeapObject, op_eq_TaggedImpl_1_usize,
};
use crate::src::objects::instance_type::{
    InstanceType, IsAnyWasmObjectMap, IsJSApiObject_InstanceType, IsJSObjectMap, IsJSObject_InstanceType,
    IsJSReceiverMap, IsMaybeReadOnlyJSObject_InstanceType, IsShortcutCandidate, kConsStringTag, kExternalStringTag,
    kOneByteStringTag, kSeqStringTag, kSlicedStringTag, kStringEncodingMask, kStringRepresentationMask, kThinStringTag,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::maybe_object::kClearedWeakValue;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{
    IsAnyObjectThatCanBeTrackedAsPrototype, IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject,
};
use crate::src::objects::objects::{
    ACCESSOR_GETTER, ACCESSOR_SETTER, CLEAR_INOBJECT_PROPERTIES, INSERT_TRANSITION, IsCustomElementsReceiverMap,
    IsSpecialReceiverMap, KEEP_INOBJECT_PROPERTIES, OMIT_TRANSITION, Object, PROPERTY_TRANSITION, PROTOTYPE_TRANSITION,
    PropertyNormalizationMode, SIMPLE_PROPERTY_TRANSITION, SKIP_WRITE_BARRIER, SPECIAL_TRANSITION, TransitionFlag,
    TransitionKindFlag, UPDATE_WRITE_BARRIER, WriteBarrierMode,
};
use crate::src::objects::oddball_predicates::{
    IsNull, IsNull_Tagged_HeapObject, IsUndefined, IsUndefined_Tagged_HeapObject, IsUninitializedHole,
};
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::{
    ENUMERABLE_STRINGS, FROZEN, FieldStorageLocation, IsGeneralizableTo_PropertyConstness, ONLY_ENUMERABLE,
    PropertyAttributes, PropertyConstness, PropertyDetails, Representation, SEALED, kInvalidEnumCacheSentinel,
    kMaxNumberOfDescriptors, property_constness, property_kind, property_location,
};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    MakeWeak_Map, MakeWeak_NativeContext, Tagged_9f24, Tagged_Cell, Tagged_ClearedWeakValue, Tagged_Context,
    Tagged_DependentCode, Tagged_DescriptorArray, Tagged_FieldType, Tagged_FixedArrayBase, Tagged_HeapObject,
    Tagged_JSPrototype, Tagged_Map, Tagged_MaybeObject, Tagged_NativeContext, Tagged_Object, Tagged_PrototypeInfo,
    Tagged_PrototypeSharedClosureInfo, Tagged_Smi, Tagged_Symbol, Tagged_Union_DependentCode_Map,
    Tagged_Union_DescriptorArray_WasmStruct, Tagged_Union_Smi_Cell, Tagged_WasmStruct, Tagged_WasmTypeInfo,
    Tagged_b0e7, Tagged_faf3,
};
use crate::src::objects::tagged_field::{
    TaggedMember_3aa6, TaggedMember_JSPrototype, TaggedMember_Object, TaggedMember_Union_DependentCode_Map,
    TaggedMember_Union_DescriptorArray_WasmStruct, TaggedMember_Union_Smi_Cell,
};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::utils::memcopy::CopyTagged;
use crate::src::wasm::wasm_objects::WasmCustomMap;

impl Map {
    #[inline]
    pub unsafe fn instance_descriptors(this: *const Self) -> Tagged_DescriptorArray {
        let value = Cast_DescriptorArray_3c5d((*this).instance_descriptors_.load(), SourceLocation::CurrentIfDebug());
        value
    }

    #[inline]
    pub unsafe fn set_custom_descriptor(this: *mut Self, value: Tagged_WasmStruct, mode: WriteBarrierMode) {
        TaggedMember_Union_DescriptorArray_WasmStruct::store(
            &raw mut (*this).instance_descriptors_,
            this as *mut HeapObject,
            Tagged_Union_DescriptorArray_WasmStruct::new_WasmStruct(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn instance_descriptors_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_DescriptorArray {
        Cast_DescriptorArray_3c5d(
            TaggedMember_Union_DescriptorArray_WasmStruct::Acquire_Load(&raw const (*this).instance_descriptors_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_instance_descriptors(
        this: *mut Self,
        value: Tagged_DescriptorArray,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_DescriptorArray_WasmStruct::Release_Store(
            &raw mut (*this).instance_descriptors_,
            this as *mut HeapObject,
            Tagged_Union_DescriptorArray_WasmStruct::new_DescriptorArray(value),
            mode,
        );
    }

    // `raw_transitions` is a reinterpret-load of the shared
    // `transitions_or_prototype_info_` slot. The returned value may be any
    // member of the full field union (transitions or prototype info);
    // consumers dispatch on the runtime type (see
    // TransitionsAccessor::GetEncoding). The `prototype_info` accessors are
    // a separate narrower view restricted by is_prototype_map() /
    // IsAnyWasmObjectMap() DCHECKs at the call site.
    #[inline]
    pub unsafe fn raw_transitions(this: *const Self) -> Tagged_9f24 { (*this).transitions_or_prototype_info_.load() }

    #[inline]
    pub unsafe fn set_raw_transitions(this: *mut Self, value: Tagged_9f24, mode: WriteBarrierMode) {
        TaggedMember_3aa6::store(&raw mut (*this).transitions_or_prototype_info_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn raw_transitions_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_9f24 {
        TaggedMember_3aa6::Acquire_Load(&raw const (*this).transitions_or_prototype_info_)
    }

    #[inline]
    pub unsafe fn set_raw_transitions_ReleaseStoreTag(
        this: *mut Self,
        value: Tagged_9f24,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_3aa6::Release_Store(
            &raw mut (*this).transitions_or_prototype_info_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype(this: *const Self) -> Tagged_JSPrototype { (*this).prototype_.load() }

    #[inline]
    pub unsafe fn set_prototype(this: *mut Self, value: Tagged_JSPrototype, mode: WriteBarrierMode) {
        TaggedMember_JSPrototype::store(&raw mut (*this).prototype_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn prototype_info(this: *const Self) -> Tagged_b0e7 {
        Cast_6bac((*this).transitions_or_prototype_info_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn prototype_info_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_b0e7 {
        Cast_6bac(
            TaggedMember_3aa6::Acquire_Load(&raw const (*this).transitions_or_prototype_info_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_prototype_info(this: *mut Self, value: Tagged_b0e7, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        TaggedMember_3aa6::Release_Store(
            &raw mut (*this).transitions_or_prototype_info_,
            this as *mut HeapObject,
            Tagged_9f24::new_1170(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn init_prototype_and_constructor_or_back_pointer(this: *mut Self, roots: ReadOnlyRoots) {
        let null = roots.null_value().base.base;
        TaggedMember_Object::store(
            &raw mut (*this).constructor_or_back_pointer_or_native_context_,
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(null.base),
            SKIP_WRITE_BARRIER,
        );
        TaggedMember_JSPrototype::store(
            &raw mut (*this).prototype_,
            this as *mut HeapObject,
            Cast_JSPrototype_HeapObject_Tagged(null, SourceLocation::CurrentIfDebug()),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn init_prototype_and_constructor_or_back_pointer_during_bootstrap(
        this: *mut Self,
        roots: ReadOnlyRoots,
    ) {
        let null = roots.null_value().base.base;
        TaggedMember_Object::store(
            &raw mut (*this).constructor_or_back_pointer_or_native_context_,
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(null.base),
            SKIP_WRITE_BARRIER,
        );
        // UncheckedCast because Cast<JSPrototype>'s IsNull check goes through
        // GetReadOnlyRoots() which is not yet usable during early RO-heap
        // initialization.
        TaggedMember_JSPrototype::store(
            &raw mut (*this).prototype_,
            this as *mut HeapObject,
            UncheckedCast_JSPrototype_HeapObject(null),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn is_extended_map(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get_BitField_bool_6_1_u8()
    }

    #[inline]
    pub unsafe fn set_is_extended_map(this: *mut Self, value: bool) {
        Self::set_relaxed_bit_field(this, Self::relaxed_bit_field(this).base.with_BitField_bool_6_1_u8(value));
    }

    #[inline]
    pub unsafe fn is_callable(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get_BitField_bool_0_1_u8()
    }

    #[inline]
    pub unsafe fn set_is_callable(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_0_1_u8(value));
    }

    #[inline]
    pub unsafe fn has_named_interceptor(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get_BitField_bool_2_1_u8()
    }

    #[inline]
    pub unsafe fn set_has_named_interceptor(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_2_1_u8(value));
    }

    #[inline]
    pub unsafe fn has_indexed_interceptor(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get_BitField_bool_4_1_u8()
    }

    #[inline]
    pub unsafe fn set_has_indexed_interceptor(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_4_1_u8(value));
    }

    #[inline]
    pub unsafe fn is_undetectable(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get_BitField_bool_1_1_u8()
    }

    #[inline]
    pub unsafe fn set_is_undetectable(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_1_1_u8(value));
    }

    #[inline]
    pub unsafe fn is_access_check_needed(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get_BitField_bool_3_1_u8()
    }

    #[inline]
    pub unsafe fn set_is_access_check_needed(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_3_1_u8(value));
    }

    #[inline]
    pub unsafe fn is_constructor(this: *const Self) -> bool {
        Self::relaxed_bit_field(this).base.get_BitField_bool_5_1_u8()
    }

    #[inline]
    pub unsafe fn set_is_constructor(this: *mut Self, value: bool) {
        Self::set_bit_field(this, Self::bit_field(this).base.with_BitField_bool_5_1_u8(value));
    }

    #[inline]
    pub unsafe fn new_target_is_base(this: *const Self) -> bool {
        Self::bit_field2(this).base.get_BitField_bool_0_1_u8()
    }

    #[inline]
    pub unsafe fn set_new_target_is_base(this: *mut Self, value: bool) {
        Self::set_bit_field2(this, Self::bit_field2(this).base.with_BitField_bool_0_1_u8(value));
    }

    #[inline]
    pub unsafe fn is_immutable_proto(this: *const Self) -> bool {
        Self::bit_field2(this).base.get_BitField_bool_1_1_u8()
    }

    #[inline]
    pub unsafe fn set_is_immutable_proto(this: *mut Self, value: bool) {
        Self::set_bit_field2(this, Self::bit_field2(this).base.with_BitField_bool_1_1_u8(value));
    }

    #[inline]
    pub unsafe fn owns_descriptors(this: *const Self) -> bool {
        Self::relaxed_bit_field3(this).base.get_BitField_bool_22_1()
    }

    #[inline]
    pub unsafe fn set_owns_descriptors(this: *mut Self, value: bool) {
        Self::set_relaxed_bit_field3(this, Self::relaxed_bit_field3(this).base.with_BitField_bool_22_1(value));
    }

    #[inline]
    pub unsafe fn is_deprecated(this: *const Self) -> bool {
        Self::release_acquire_bit_field3(this).base.get_BitField_bool_24_1()
    }

    #[inline]
    pub unsafe fn set_is_deprecated(this: *mut Self, value: bool) {
        Self::set_release_acquire_bit_field3(
            this,
            Self::release_acquire_bit_field3(this).base.with_BitField_bool_24_1(value),
        );
    }

    #[inline]
    pub unsafe fn is_in_retained_map_list(this: *const Self) -> bool {
        Self::relaxed_bit_field3(this).base.get_BitField_bool_23_1()
    }

    #[inline]
    pub unsafe fn set_is_in_retained_map_list(this: *mut Self, value: bool) {
        Self::set_relaxed_bit_field3(this, Self::relaxed_bit_field3(this).base.with_BitField_bool_23_1(value));
    }

    #[inline]
    pub unsafe fn is_prototype_map(this: *const Self) -> bool {
        Self::release_acquire_bit_field3(this).base.get_BitField_bool_20_1()
    }

    #[inline]
    pub unsafe fn set_is_prototype_map(this: *mut Self, value: bool) {
        Self::set_release_acquire_bit_field3(
            this,
            Self::release_acquire_bit_field3(this).base.with_BitField_bool_20_1(value),
        );
    }

    #[inline]
    pub unsafe fn is_migration_target(this: *const Self) -> bool {
        Self::relaxed_bit_field3(this).base.get_BitField_bool_26_1()
    }

    #[inline]
    pub unsafe fn set_is_migration_target(this: *mut Self, value: bool) {
        Self::set_relaxed_bit_field3(this, Self::relaxed_bit_field3(this).base.with_BitField_bool_26_1(value));
    }

    #[inline]
    pub unsafe fn is_extensible(this: *const Self) -> bool {
        Self::relaxed_bit_field3(this).base.get_BitField_bool_27_1()
    }

    #[inline]
    pub unsafe fn set_is_extensible(this: *mut Self, value: bool) {
        Self::set_bit_field3(this, Self::bit_field3(this).base.with_BitField_bool_27_1(value));
    }

    #[inline]
    pub unsafe fn may_have_interesting_properties(this: *const Self) -> bool {
        Self::bit_field3(this).base.get_BitField_bool_28_1()
    }

    #[inline]
    pub unsafe fn set_may_have_interesting_properties(this: *mut Self, value: bool) {
        Self::set_bit_field3(this, Self::bit_field3(this).base.with_BitField_bool_28_1(value));
    }

    #[inline]
    pub unsafe fn construction_counter(this: *const Self) -> i32 {
        Self::relaxed_bit_field3(this).base.get_BitField_i32_29_3()
    }

    #[inline]
    pub unsafe fn set_construction_counter(this: *mut Self, value: i32) {
        Self::set_relaxed_bit_field3(this, Self::relaxed_bit_field3(this).base.with_BitField_i32_29_3(value));
    }
}

#[inline]
pub unsafe fn IsMetaMap(map: Tagged_Map) -> bool {
    HeapObject::map(map.op_arrow() as *const HeapObject).base.base.op_eq_1_usize(map.base.base)
}

#[inline(always)]
pub unsafe fn IsMetaMap_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    if !IsMap_Tagged_HeapObject(obj) {
        return false;
    }
    IsMetaMap(UncheckedCast_Map_HeapObject_Tagged_HeapObject(obj))
}

#[inline]
pub unsafe fn IsMetaMap_HeapObject_ptr(obj: *const HeapObject) -> bool {
    IsMetaMap_Tagged_HeapObject(Tagged_HeapObject::new_HeapObject_ptr(obj))
}

#[inline]
pub unsafe fn IsExtendedMap(map: Tagged_Map) -> bool { Map::is_extended_map(map.op_arrow()) }

#[inline(always)]
pub unsafe fn IsExtendedMap_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    if !IsMap_Tagged_HeapObject(obj) {
        return false;
    }
    IsExtendedMap(UncheckedCast_Map_HeapObject_Tagged_HeapObject(obj))
}

#[inline]
pub unsafe fn IsJSInterceptorMap(map: Tagged_Map) -> bool {
    IsExtendedMap(map)
        && ExtendedMap::map_kind(UncheckedCast_ExtendedMap_Map_Tagged_Map(map).op_arrow())
            == extended_map_kind::kJSInterceptorMap
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_ExtendedMap {
    pub _empty: u8,
}

impl CastTraits_ExtendedMap {
    #[inline]
    pub unsafe fn AllowFrom(value: Tagged_HeapObject) -> bool { IsExtendedMap_Tagged_HeapObject(value) }
}

impl Map {
    // static
    #[inline]
    pub unsafe fn IsMostGeneralFieldType(representation: Representation, field_type: Tagged_FieldType) -> bool {
        !representation.IsHeapObject() || IsAny(field_type)
    }

    // static
    #[inline]
    pub unsafe fn CanHaveFastTransitionableElementsKind_InstanceType(instance_type: InstanceType) -> bool {
        instance_type == instance_types::JS_ARRAY_TYPE
            || instance_type == instance_types::JS_PRIMITIVE_WRAPPER_TYPE
            || instance_type == instance_types::JS_ARGUMENTS_OBJECT_TYPE
    }

    #[inline]
    pub unsafe fn CanHaveFastTransitionableElementsKind(this: *const Self) -> bool {
        Self::CanHaveFastTransitionableElementsKind_InstanceType(Self::instance_type(this))
    }

    #[inline]
    pub unsafe fn IsDetached(this: *const Self, isolate: *mut Isolate) -> bool {
        if Self::is_prototype_map(this) {
            return true;
        }
        Self::instance_type(this) == instance_types::JS_OBJECT_TYPE
            && Self::NumberOfOwnDescriptors(this) > 0
            && IsUndefined_Tagged_HeapObject(Self::GetBackPointer(this))
    }

    // static
    #[inline]
    pub unsafe fn GeneralizeIfCanHaveTransitionableFastElementsKind(
        isolate: *mut Isolate,
        instance_type: InstanceType,
        representation: *mut Representation,
        field_type: *mut DirectHandle_FieldType,
    ) {
        if Self::CanHaveFastTransitionableElementsKind_InstanceType(instance_type) {
            // We don't support propagation of field generalization through elements
            // kind transitions because they are inserted into the transition tree
            // before field transitions. In order to avoid complexity of handling
            // such a case we ensure that all maps with transitionable elements kinds
            // have the most general field representation and type.
            *field_type = FieldType::Any_Isolate_ptr(isolate);
            *representation = Representation::Tagged();
        }
    }

    #[inline]
    pub unsafe fn Normalize(
        isolate: *mut Isolate,
        fast_map: DirectHandle_Map,
        mode: PropertyNormalizationMode,
        reason: *const i8,
    ) -> Handle_Map {
        let kUseCache: bool = true;
        Self::Normalize_ElementsKind(
            isolate,
            fast_map,
            Self::elements_kind(fast_map.op_arrow().op_arrow().op_arrow()),
            DirectHandle_JSPrototype::new(),
            mode,
            kUseCache,
            reason,
        )
    }

    #[inline]
    pub unsafe fn TooManyFastProperties(this: *const Self, store_origin: StoreOrigin) -> bool {
        if Self::UnusedPropertyFields(this) != 0 {
            return false;
        }
        if store_origin != store_origin::kMaybeKeyed {
            return false;
        }
        if Self::is_prototype_map(this) {
            return false;
        }
        let limit: i32 = (*v8_flags.p()).fast_properties_soft_limit.value().max(Self::GetInObjectProperties(this));
        let external: i32 =
            Self::NumberOfFields(this, concurrency_mode::kSynchronous).wrapping_sub(Self::GetInObjectProperties(this));
        external > limit
    }

    #[inline]
    pub unsafe fn GetLastDescriptorDetails(this: *const Self) -> PropertyDetails {
        DescriptorArray::GetDetails(Self::instance_descriptors(this).op_arrow(), Self::LastAdded(this))
    }

    #[inline]
    pub unsafe fn LastAdded(this: *const Self) -> InternalIndex {
        let number_of_own_descriptors = Self::NumberOfOwnDescriptors(this);
        InternalIndex::new(number_of_own_descriptors.wrapping_sub(1) as usize)
    }

    // TODO(375937549): Convert to uint32_t.
    #[inline]
    pub unsafe fn NumberOfOwnDescriptors(this: *const Self) -> i32 {
        Self::release_acquire_bit_field3(this).number_of_own_descriptors()
    }

    #[inline]
    pub unsafe fn SetNumberOfOwnDescriptors(this: *mut Self, number: i32) {
        let _cmp = CmpLEImpl_u32_u32(number as u32, kMaxNumberOfDescriptors as u32);
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(number) <= static_cast<unsigned>(kMaxNumberOfDescriptors)");
        Self::set_release_acquire_bit_field3(this, Self::bit_field3(this).with_number_of_own_descriptors(number));
    }

    #[inline]
    pub unsafe fn IterateOwnDescriptors(this: *const Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::NumberOfOwnDescriptors(this) as usize)
    }

    #[inline]
    pub unsafe fn EnumLength(this: *const Self) -> i32 { Self::bit_field3(this).enum_length() }

    #[inline]
    pub unsafe fn SetEnumLength(this: *mut Self, length: i32) {
        if length != kInvalidEnumCacheSentinel {
            let _cmp = CmpLEImpl_u32_u32(length as u32, kMaxNumberOfDescriptors as u32);
            rt::check!(
                _cmp,
                V8_Fatal,
                c"static_cast<unsigned>(length) <= static_cast<unsigned>(kMaxNumberOfDescriptors)"
            );
        }
        Self::set_relaxed_bit_field3(this, Self::bit_field3(this).with_enum_length(length));
    }

    #[inline]
    pub unsafe fn GetInitialElements(this: *const Self) -> Tagged_FixedArrayBase {
        let mut result = Tagged_FixedArrayBase::new();
        if Self::has_fast_elements(this)
            || Self::has_fast_string_wrapper_elements(this)
            || Self::has_any_nonextensible_elements(this)
        {
            Tagged_FixedArrayBase::op_assign_ReadOnly_FixedArray(
                &raw mut result,
                GetReadOnlyRoots().empty_fixed_array(),
            );
        } else if Self::has_typed_array_or_rab_gsab_typed_array_elements(this) {
            Tagged_FixedArrayBase::op_assign_ReadOnly_ByteArray(&raw mut result, GetReadOnlyRoots().empty_byte_array());
        } else if Self::has_dictionary_elements(this) {
            Tagged_FixedArrayBase::op_assign_ReadOnly_NumberDictionary(
                &raw mut result,
                GetReadOnlyRoots().empty_slow_element_dictionary(),
            );
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        result
    }

    #[inline]
    pub unsafe fn visitor_id(this: *const Self) -> VisitorId {
        __atomic_base_u8_0::load(&raw const (*this).visitor_id_.base.base, memory_order_relaxed) as VisitorId
    }

    #[inline]
    pub unsafe fn set_visitor_id(this: *mut Self, id: VisitorId) {
        let _cmp = CmpLTImpl_u32_i32(id, 256);
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(id) < 256");
        __atomic_base_u8_0::store(&raw mut (*this).visitor_id_.base.base, id as u8, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn instance_size_in_words(this: *const Self) -> i32 {
        __atomic_base_u8_0::load(&raw const (*this).instance_size_in_words_.base.base, memory_order_relaxed) as i32
    }

    #[inline]
    pub unsafe fn instance_size_in_words_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> i32 {
        __atomic_base_u8_0::load(&raw const (*this).instance_size_in_words_.base.base, memory_order_acquire) as i32
    }

    #[inline]
    pub unsafe fn set_instance_size_in_words(this: *mut Self, value: i32) {
        __atomic_base_u8_0::store(
            &raw mut (*this).instance_size_in_words_.base.base,
            value as u8,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn set_instance_size_in_words_ReleaseStoreTag(this: *mut Self, value: i32, p2: ReleaseStoreTag) {
        __atomic_base_u8_0::store(
            &raw mut (*this).instance_size_in_words_.base.base,
            value as u8,
            memory_order_release,
        );
    }

    #[inline]
    pub unsafe fn instance_size(this: *const Self) -> i32 {
        Self::instance_size_in_words(this).wrapping_shl(kTaggedSizeLog2 as u32)
    }

    #[inline]
    pub unsafe fn instance_size_AcquireLoadTag(this: *const Self, tag: AcquireLoadTag) -> i32 {
        Self::instance_size_in_words_AcquireLoadTag(this, tag).wrapping_shl(kTaggedSizeLog2 as u32)
    }

    // static
    #[inline(always)]
    pub unsafe fn InstanceSizeInWordsFromBytes(size_in_bytes: i32) -> i32 {
        rt::check!(IsAligned_i32_i32(size_in_bytes, kTaggedSize), V8_Fatal, c"IsAligned(size_in_bytes, kTaggedSize)");
        let size_in_words: i32 = size_in_bytes.wrapping_shr(kTaggedSizeLog2 as u32);
        let _cmp = CmpLEImpl_u32_i32(size_in_words as u32, kMaxUInt8);
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(size_in_words) <= kMaxUInt8");
        size_in_words
    }

    #[inline]
    pub unsafe fn set_instance_size(this: *mut Self, size_in_bytes: i32) {
        Self::set_instance_size_in_words(this, Self::InstanceSizeInWordsFromBytes(size_in_bytes));
    }

    #[inline]
    pub unsafe fn set_instance_size_ReleaseStoreTag(this: *mut Self, size_in_bytes: i32, tag: ReleaseStoreTag) {
        Self::set_instance_size_in_words_ReleaseStoreTag(this, Self::InstanceSizeInWordsFromBytes(size_in_bytes), tag);
    }

    #[inline]
    pub unsafe fn inobject_properties_start_or_constructor_function_index(this: *const Self) -> u8 {
        // TODO(solanes, v8:7790, v8:11353): Make this and the setter non-atomic
        // when TSAN sees the map's store synchronization.
        __atomic_base_u8_0::load(
            &raw const (*this).inobject_properties_start_or_constructor_function_index_.base.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_inobject_properties_start_or_constructor_function_index(this: *mut Self, value: u8) {
        __atomic_base_u8_0::store(
            &raw mut (*this).inobject_properties_start_or_constructor_function_index_.base.base,
            value,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn GetInObjectPropertiesStartInWords(this: *const Self) -> u8 {
        Self::inobject_properties_start_or_constructor_function_index(this)
    }

    #[inline]
    pub unsafe fn SetInObjectPropertiesStartInWords(this: *mut Self, value: u8) {
        rt::check!(IsJSObjectMap(Tagged_Map::new_Map_ptr(this)), V8_Fatal, c"IsJSObjectMap(this)");
        Self::set_inobject_properties_start_or_constructor_function_index(this, value);
    }

    #[inline]
    pub unsafe fn SetInObjectPropertiesStartInWords_i32(this: *mut Self, value: i32) {
        Self::SetInObjectPropertiesStartInWords(this, checked_cast_u8_CheckOnFailure_i32(value));
    }

    #[inline]
    pub unsafe fn HasOutOfObjectProperties(this: *const Self) -> bool {
        let ret_: bool = Self::used_or_unused_instance_size_in_words(this) < JSObject::kFieldsAdded;
        ret_
    }

    #[inline]
    pub unsafe fn GetInObjectProperties(this: *const Self) -> i32 {
        Self::instance_size_in_words(this).wrapping_sub(Self::GetInObjectPropertiesStartInWords(this) as i32)
    }

    #[inline]
    pub unsafe fn GetConstructorFunctionIndex(this: *const Self) -> i32 {
        Self::inobject_properties_start_or_constructor_function_index(this) as i32
    }

    #[inline]
    pub unsafe fn SetConstructorFunctionIndex(this: *mut Self, value: i32) {
        rt::check!(IsPrimitiveMap(Tagged_Map::new_Map_ptr(this)), V8_Fatal, c"IsPrimitiveMap(this)");
        Self::set_inobject_properties_start_or_constructor_function_index(this, value as u8);
    }

    #[inline]
    pub unsafe fn GetInObjectPropertyOffset(this: *const Self, index: i32) -> i32 {
        (Self::GetInObjectPropertiesStartInWords(this) as i32).wrapping_add(index).wrapping_mul(kTaggedSize)
    }

    #[inline]
    pub unsafe fn set_instance_type(this: *mut Self, value: InstanceType) {
        __atomic_base_u16_0::store(&raw mut (*this).instance_type_.base.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 {
        if Self::is_extended_map(this) {
            // This is an extended map, figure out its size from the extended map kind.
            let self_ = UncheckedCast_ExtendedMap_Map(this);
            return ExtendedMap::map_size(self_.op_arrow());
        }
        // This is either a meta map or a regular map. Currently they have the same
        // size.
        Self::kSize
    }

    #[inline]
    pub unsafe fn UnusedPropertyFields(this: *const Self) -> i32 {
        let value = Self::used_or_unused_instance_size_in_words(this);
        let mut unused: i32 = 0;
        if value >= JSObject::kFieldsAdded {
            unused = Self::instance_size_in_words(this).wrapping_sub(value);
        } else {
            // For out of object properties "used_or_unused_instance_size_in_words"
            // byte encodes the slack in the property array.
            unused = value;
        }
        unused
    }

    #[inline]
    pub unsafe fn UnusedInObjectProperties(this: *const Self) -> i32 {
        let value = Self::used_or_unused_instance_size_in_words(this);
        if value >= JSObject::kFieldsAdded {
            return Self::instance_size_in_words(this).wrapping_sub(value);
        }
        0
    }

    #[inline]
    pub unsafe fn used_or_unused_instance_size_in_words(this: *const Self) -> i32 {
        __atomic_base_u8_0::load(
            &raw const (*this).used_or_unused_instance_size_in_words_.base.base,
            memory_order_relaxed,
        ) as i32
    }

    #[inline]
    pub unsafe fn set_used_or_unused_instance_size_in_words(this: *mut Self, value: i32) {
        let _cmp = CmpLEImpl_u32_i32(value as u32, 255);
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(value) <= 255");
        __atomic_base_u8_0::store(
            &raw mut (*this).used_or_unused_instance_size_in_words_.base.base,
            value as u8,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn UsedInstanceSize(this: *const Self) -> i32 {
        let words = Self::used_or_unused_instance_size_in_words(this);
        if words < JSObject::kFieldsAdded {
            // All in-object properties are used and the words is tracking the slack
            // in the property array.
            return Self::instance_size(this);
        }
        words.wrapping_mul(kTaggedSize)
    }

    #[inline]
    pub unsafe fn SetInObjectUnusedPropertyFields(this: *mut Self, value: i32) {
        if !IsJSObjectMap(Tagged_Map::new_Map_ptr(this)) {
            let _cmp = CmpEQImpl_i32_i32(0, value);
            rt::check!(_cmp, V8_Fatal, c"0 == value");
            Self::set_used_or_unused_instance_size_in_words(this, 0);
            return;
        }
        let _cmp = CmpLEImpl_i32_i32(0, value);
        rt::check!(_cmp, V8_Fatal, c"0 <= value");
        let used_inobject_properties: i32 = Self::GetInObjectProperties(this).wrapping_sub(value);
        Self::set_used_or_unused_instance_size_in_words(
            this,
            Self::GetInObjectPropertyOffset(this, used_inobject_properties) / kTaggedSize,
        );
    }

    #[inline]
    pub unsafe fn SetOutOfObjectUnusedPropertyFields(this: *mut Self, value: i32) {
        let _cmp = CmpLTImpl_u32_i32(value as u32, JSObject::kFieldsAdded);
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(value) < JSObject::kFieldsAdded");
        // For out of object properties "used_instance_size_in_words" byte encodes
        // the slack in the property array.
        Self::set_used_or_unused_instance_size_in_words(this, value);
    }

    #[inline]
    pub unsafe fn CopyUnusedPropertyFields(this: *mut Self, map: Tagged_Map) {
        Self::set_used_or_unused_instance_size_in_words(
            this,
            Self::used_or_unused_instance_size_in_words(map.op_arrow()),
        );
    }

    #[inline]
    pub unsafe fn AccountAddedPropertyField(this: *mut Self) {
        // Update used instance size and unused property fields number.
        let value = Self::used_or_unused_instance_size_in_words(this);
        if value >= JSObject::kFieldsAdded {
            if value == Self::instance_size_in_words(this) {
                Self::AccountAddedOutOfObjectPropertyField(this, 0);
            } else {
                // The property is added in-object, so simply increment the counter.
                Self::set_used_or_unused_instance_size_in_words(this, value.wrapping_add(1));
            }
        } else {
            Self::AccountAddedOutOfObjectPropertyField(this, value);
        }
    }

    #[inline]
    pub unsafe fn AccountAddedOutOfObjectPropertyField(this: *mut Self, mut unused_in_property_array: i32) {
        unused_in_property_array = unused_in_property_array.wrapping_sub(1);
        if unused_in_property_array < 0 {
            unused_in_property_array = unused_in_property_array.wrapping_add(JSObject::kFieldsAdded);
        }
        let _cmp = CmpLTImpl_u32_i32(unused_in_property_array as u32, JSObject::kFieldsAdded);
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(unused_in_property_array) < JSObject::kFieldsAdded");
        Self::set_used_or_unused_instance_size_in_words(this, unused_in_property_array);
    }

    #[inline]
    pub unsafe fn WasmByte1(this: *const Self) -> u8 {
        Self::inobject_properties_start_or_constructor_function_index(this)
    }

    #[inline]
    pub unsafe fn WasmByte2(this: *const Self) -> u8 { Self::used_or_unused_instance_size_in_words(this) as u8 }

    #[inline]
    pub unsafe fn SetWasmByte1(this: *mut Self, value: u8) {
        rt::check!(IsAnyWasmObjectMap(Tagged_Map::new_Map_ptr(this)), V8_Fatal, c"IsAnyWasmObjectMap(this)");
        Self::set_inobject_properties_start_or_constructor_function_index(this, value);
    }

    #[inline]
    pub unsafe fn SetWasmByte2(this: *mut Self, value: u8) {
        rt::check!(IsAnyWasmObjectMap(Tagged_Map::new_Map_ptr(this)), V8_Fatal, c"IsAnyWasmObjectMap(this)");
        Self::set_used_or_unused_instance_size_in_words(this, value as i32);
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> Map_Bits1 {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::relaxed_bit_field(this)
    }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: Map_Bits1) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::set_relaxed_bit_field(this, value);
    }

    #[inline]
    pub unsafe fn relaxed_bit_field(this: *const Self) -> Map_Bits1 {
        __atomic_base_Bits1_0::load(&raw const (*this).bit_field_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_relaxed_bit_field(this: *mut Self, value: Map_Bits1) {
        __atomic_base_Bits1_0::store(&raw mut (*this).bit_field_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn bit_field2(this: *const Self) -> Map_Bits2 { (*this).bit_field2_ }

    #[inline]
    pub unsafe fn set_bit_field2(this: *mut Self, value: Map_Bits2) { (*this).bit_field2_ = value; }

    #[inline]
    pub unsafe fn bit_field3(this: *const Self) -> Map_Bits3 {
        // TODO(solanes, v8:7790, v8:11353): Make this and the setter non-atomic
        // when TSAN sees the map's store synchronization.
        Self::relaxed_bit_field3(this)
    }

    #[inline]
    pub unsafe fn set_bit_field3(this: *mut Self, value: Map_Bits3) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::set_relaxed_bit_field3(this, value);
    }

    #[inline]
    pub unsafe fn relaxed_bit_field3(this: *const Self) -> Map_Bits3 {
        __atomic_base_Bits3_0::load(&raw const (*this).bit_field3_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_relaxed_bit_field3(this: *mut Self, value: Map_Bits3) {
        __atomic_base_Bits3_0::store(&raw mut (*this).bit_field3_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn release_acquire_bit_field3(this: *const Self) -> Map_Bits3 {
        __atomic_base_Bits3_0::load(&raw const (*this).bit_field3_.base, memory_order_acquire)
    }

    #[inline]
    pub unsafe fn set_release_acquire_bit_field3(this: *mut Self, value: Map_Bits3) {
        __atomic_base_Bits3_0::store(&raw mut (*this).bit_field3_.base, value, memory_order_release);
    }

    #[inline]
    pub unsafe fn is_abandoned_prototype_map(this: *const Self) -> bool {
        Self::is_prototype_map(this) && !Self::owns_descriptors(this)
    }

    #[inline]
    pub unsafe fn should_be_fast_prototype_map(this: *const Self) -> bool {
        if !Self::has_prototype_info(this) {
            return false;
        }
        PrototypeInfo::should_be_fast_map(
            Cast_PrototypeInfo_7e68(Self::prototype_info(this), SourceLocation::CurrentIfDebug()).op_arrow(),
        )
    }

    #[inline]
    pub unsafe fn has_prototype_info(this: *const Self) -> bool { IsPrototypeInfo(Self::prototype_info(this).base) }

    #[inline]
    pub unsafe fn TryGetPrototypeInfo(this: *const Self, result: *mut Tagged_PrototypeInfo) -> bool {
        let maybe_proto_info = Self::prototype_info(this).base;
        if !IsPrototypeInfo(maybe_proto_info) {
            return false;
        }
        *result = Cast_PrototypeInfo_Object_Tagged(maybe_proto_info, SourceLocation::CurrentIfDebug());
        true
    }

    #[inline]
    pub unsafe fn TryGetPrototypeSharedClosureInfo(
        this: *const Self,
        result: *mut Tagged_PrototypeSharedClosureInfo,
    ) -> bool {
        if !Self::is_prototype_map(this) {
            return false;
        }
        let mut proto_info = Tagged_PrototypeInfo::new();
        if Self::TryGetPrototypeInfo(this, &raw mut proto_info) {
            let maybe_proto_shared_closure_info = Tagged_Object::new_TaggedImpl_1_usize(
                PrototypeInfo::prototype_shared_closure_info(proto_info.op_arrow()).base.base,
            );
            if TryCast_2ccd(maybe_proto_shared_closure_info, result) {
                return true;
            }
        } else {
            let maybe_proto_shared_closure_info = Self::prototype_info(this).base;
            if TryCast_2ccd(maybe_proto_shared_closure_info, result) {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn SetPrototypeSharedClosureInfo(this: *mut Self, closure_infos: Tagged_PrototypeSharedClosureInfo) {
        let mut proto_info = Tagged_PrototypeInfo::new();
        if Self::TryGetPrototypeInfo(this, &raw mut proto_info) {
            PrototypeInfo::set_prototype_shared_closure_info(
                proto_info.op_arrow(),
                Tagged_faf3::new_PrototypeSharedClosureInfo(closure_infos),
                UPDATE_WRITE_BARRIER,
            );
        } else {
            Self::set_prototype_info(
                this,
                Tagged_b0e7::new_PrototypeSharedClosureInfo(closure_infos),
                kReleaseStore,
                UPDATE_WRITE_BARRIER,
            );
        }
    }

    // static
    #[inline]
    pub unsafe fn TryGetValidityCellHolderMap(
        map: Tagged_Map,
        isolate: *mut Isolate,
        out_validity_cell_holder_map: *mut Tagged_Map,
    ) -> bool {
        if Self::is_prototype_map(map.op_arrow()) {
            // For prototype maps we can use their validity cell for guarding changes.
            *out_validity_cell_holder_map = map;
            return true;
        }
        // For non-prototype maps we use prototype's map's validity cell.
        let maybe_prototype = Tagged_Object::new_TaggedImpl_1_usize(
            Self::prototype(Self::GetPrototypeChainRootMap(map.op_arrow(), isolate).op_arrow()).base.base,
        );
        if !IsAnyObjectThatCanBeTrackedAsPrototype(maybe_prototype) {
            return false;
        }
        *out_validity_cell_holder_map = HeapObject::map(
            Cast_JSReceiver_Object_Tagged(maybe_prototype, SourceLocation::CurrentIfDebug()).op_arrow()
                as *const HeapObject,
        );
        true
    }

    #[inline]
    pub unsafe fn set_elements_kind(this: *mut Self, elements_kind: ElementsKind) {
        let _cmp = CmpLTImpl_i32_i32(elements_kind as i32, kElementsKindCount);
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(elements_kind) < kElementsKindCount");
        Self::set_bit_field2(this, Self::bit_field2(this).with_elements_kind(elements_kind));
    }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { Self::bit_field2(this).elements_kind() }

    #[inline]
    pub unsafe fn has_fast_elements(this: *const Self) -> bool { IsFastElementsKind(Self::elements_kind(this)) }

    #[inline]
    pub unsafe fn has_fast_packed_elements(this: *const Self) -> bool {
        IsFastPackedElementsKind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_sloppy_arguments_elements(this: *const Self) -> bool {
        IsSloppyArgumentsElementsKind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_fast_string_wrapper_elements(this: *const Self) -> bool {
        Self::elements_kind(this) == FAST_STRING_WRAPPER_ELEMENTS
    }

    #[inline]
    pub unsafe fn has_typed_array_or_rab_gsab_typed_array_elements(this: *const Self) -> bool {
        IsTypedArrayOrRabGsabTypedArrayElementsKind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_any_typed_array_or_wasm_array_elements(this: *const Self) -> bool {
        let kind = Self::elements_kind(this);
        IsTypedArrayOrRabGsabTypedArrayElementsKind(kind) || IsWasmArrayElementsKind(kind)
    }

    #[inline]
    pub unsafe fn has_dictionary_elements(this: *const Self) -> bool {
        IsDictionaryElementsKind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_any_nonextensible_elements(this: *const Self) -> bool {
        IsAnyNonextensibleElementsKind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_nonextensible_elements(this: *const Self) -> bool {
        IsNonextensibleElementsKind(Self::elements_kind(this))
    }

    #[inline]
    pub unsafe fn has_sealed_elements(this: *const Self) -> bool { IsSealedElementsKind(Self::elements_kind(this)) }

    #[inline]
    pub unsafe fn has_frozen_elements(this: *const Self) -> bool { IsFrozenElementsKind(Self::elements_kind(this)) }

    #[inline]
    pub unsafe fn set_is_dictionary_map(this: *mut Self, value: bool) {
        Self::set_bit_field3(this, Self::bit_field3(this).with_is_dictionary_map(value).with_is_unstable(value));
    }

    #[inline]
    pub unsafe fn is_dictionary_map(this: *const Self) -> bool { Self::relaxed_bit_field3(this).is_dictionary_map() }

    #[inline]
    pub unsafe fn mark_unstable(this: *mut Self) {
        Self::set_release_acquire_bit_field3(this, Self::bit_field3(this).with_is_unstable(true));
    }

    #[inline]
    pub unsafe fn is_stable(this: *const Self) -> bool { !Self::release_acquire_bit_field3(this).is_unstable() }

    #[inline]
    pub unsafe fn CanBeDeprecated(this: *const Self) -> bool {
        let mut range_1 = Self::IterateOwnDescriptors(this);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let details = DescriptorArray::GetDetails(
                Self::instance_descriptors_AcquireLoadTag(this, kAcquireLoad).op_arrow(),
                i,
            );
            if details.representation().MightCauseMapDeprecation() {
                return true;
            }
            if details.kind() == property_kind::kData && details.location() == property_location::kDescriptor {
                return true;
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        false
    }

    #[inline]
    pub unsafe fn NotifyLeafMapLayoutChange(this: *mut Self, isolate: *mut Isolate) {
        if Self::is_stable(this) {
            Self::mark_unstable(this);
            DependentCode::DeoptimizeDependencyGroups_Map(
                isolate,
                Tagged_Map::new_Map_ptr(this),
                Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kPrototypeCheckGroup),
            );
        }
    }

    #[inline]
    pub unsafe fn CanTransition(this: *const Self) -> bool {
        // Only JSObject and subtypes have map transitions and back pointers.
        let type_ = Self::instance_type(this);
        IsJSObject_InstanceType(type_) && !IsMaybeReadOnlyJSObject_InstanceType(type_)
    }
}

#[inline]
pub unsafe fn IsBooleanMap(map: Tagged_Map) -> bool {
    map.base.base.op_eq_1_usize(GetReadOnlyRoots().boolean_map().base.base.base)
}

#[inline]
pub unsafe fn IsNullOrUndefinedMap(map: Tagged_Map) -> bool {
    let roots = GetReadOnlyRoots();
    map.base.base.op_eq_1_usize(roots.null_map().base.base.base)
        || map.base.base.op_eq_1_usize(roots.undefined_map().base.base.base)
}

#[inline]
pub unsafe fn IsPrimitiveMap(map: Tagged_Map) -> bool {
    Map::instance_type(map.op_arrow()) <= instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE
}

#[inline(always)]
pub unsafe fn IsPrimitive(obj: Tagged_Object) -> bool {
    if obj.base.IsSmi() {
        return true;
    }
    IsPrimitiveMap(HeapObject::map(Cast_HeapObject_Object_Tagged(obj, SourceLocation::CurrentIfDebug()).op_arrow()))
}

impl Map {
    #[inline]
    pub unsafe fn UpdateDescriptors(
        this: *mut Self,
        descriptors: Tagged_DescriptorArray,
        number_of_own_descriptors: i32,
    ) {
        Self::SetInstanceDescriptors(this, descriptors, number_of_own_descriptors, UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn InitializeDescriptors(this: *mut Self, descriptors: Tagged_DescriptorArray) {
        Self::SetInstanceDescriptors(
            this,
            descriptors,
            DescriptorArray::number_of_descriptors(descriptors.op_arrow()) as i32,
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn AppendDescriptor(this: *mut Self, isolate: *mut Isolate, desc: *mut Descriptor) {
        let descriptors = Self::instance_descriptors(this);
        let number_of_own_descriptors = Self::NumberOfOwnDescriptors(this);
        // The following two operations need to happen before the marking write
        // barrier.
        DescriptorArray::Append(descriptors.op_arrow(), desc);
        Self::SetNumberOfOwnDescriptors(this, number_of_own_descriptors.wrapping_add(1));
        // Properly mark the map if the {desc} is an "interesting symbol".
        if Name::IsInteresting(Descriptor::GetKey(desc).op_arrow().op_arrow().op_arrow(), isolate) {
            Self::set_may_have_interesting_properties(this, true);
        }
        let details = Descriptor::GetDetails(desc);
        if details.location() == property_location::kField {
            Self::AccountAddedPropertyField(this);
        }
    }

    // static
    #[inline(always)]
    pub unsafe fn ConcurrentIsHeapObjectWithMap(object: Tagged_Object, meta_map: Tagged_Map) -> bool {
        if !HeapObject::IsHeapObject_Object(object) {
            return false;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        HeapObject::map(heap_object.op_arrow()).base.base.op_eq_1_usize(meta_map.base.base)
    }

    #[inline]
    pub unsafe fn GetBackPointer(this: *const Self) -> Tagged_HeapObject {
        let mut back_pointer = Tagged_Map::new();
        if Self::TryGetBackPointer(this, &raw mut back_pointer) {
            return back_pointer.base;
        }
        GetReadOnlyRoots().undefined_value().base.base
    }

    #[inline]
    pub unsafe fn TryGetBackPointer(this: *const Self, back_pointer: *mut Tagged_Map) -> bool {
        let object = Self::constructor_or_back_pointer_RelaxedLoadTag(this, kRelaxedLoad);
        // We don't expect maps from another native context in the transition tree,
        // so just compare object's map against current map's meta map.
        let meta_map = HeapObject::map(this as *const HeapObject);
        if Self::ConcurrentIsHeapObjectWithMap(object, meta_map) {
            *back_pointer = Cast_Map_Object_Tagged(object, SourceLocation::CurrentIfDebug());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn SetBackPointer(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) {
        let _cmp =
            CmpGEImpl_InstanceType_InstanceType(Self::instance_type(this), instance_types::FIRST_JS_RECEIVER_TYPE);
        rt::check!(_cmp, V8_Fatal, c"instance_type() >= FIRST_JS_RECEIVER_TYPE");
        rt::check!(IsMap_Tagged_HeapObject(value), V8_Fatal, c"IsMap(value)");
        rt::check!(
            IsUndefined_Tagged_HeapObject(Self::GetBackPointer(this)),
            V8_Fatal,
            c"IsUndefined(GetBackPointer())"
        );
        let _cmp = CmpEQImpl_5af9(
            Self::GetConstructorRaw(Cast_Map_HeapObject_Tagged(value, SourceLocation::CurrentIfDebug()).op_arrow()),
            Self::constructor_or_back_pointer(this),
        );
        rt::check!(_cmp, V8_Fatal, c"Cast<Map>(value)->GetConstructorRaw() == constructor_or_back_pointer()");
        Self::set_constructor_or_back_pointer(this, Tagged_Object::new_TaggedImpl_1_usize(value.base), mode);
    }

    // static
    #[inline]
    pub unsafe fn ElementsTransitionMap(this: *mut Self, isolate: *mut Isolate, cmode: ConcurrencyMode) -> Tagged_Map {
        TransitionsAccessor::SearchSpecial(
            &mut TransitionsAccessor::new(isolate, Tagged_Map::new_Map_ptr(this), IsConcurrent(cmode)),
            Tagged_Symbol::new_ReadOnly_Symbol(ReadOnlyRoots::new_Isolate_ptr(isolate).elements_transition_symbol()),
        )
    }

    #[inline]
    pub unsafe fn dependent_code(this: *const Self) -> Tagged_DependentCode {
        let value = Tagged_Object::new_TaggedImpl_1_usize((*this).dependent_code_.load().base.base);
        if !IsDependentCode(value) {
            return DependentCode::empty_dependent_code(&GetReadOnlyRoots());
        }
        Cast_DependentCode_Object_Tagged(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn set_dependent_code(this: *mut Self, value: Tagged_DependentCode, mode: WriteBarrierMode) {
        TaggedMember_Union_DependentCode_Map::store(
            &raw mut (*this).dependent_code_,
            this as *mut HeapObject,
            Tagged_Union_DependentCode_Map::new_DependentCode(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn immediate_supertype_map(this: *const Self) -> Tagged_Map {
        // dependent_code_ slot is reused for the supertype map on Wasm maps.
        Cast_Map_e0dc((*this).dependent_code_.load(), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn has_immediate_supertype_map(this: *const Self) -> bool {
        Is_Map_Union_DependentCode_Map((*this).dependent_code_.load())
    }

    #[inline]
    pub unsafe fn set_immediate_supertype_map(this: *mut Self, value: Tagged_Map, mode: WriteBarrierMode) {
        TaggedMember_Union_DependentCode_Map::store(
            &raw mut (*this).dependent_code_,
            this as *mut HeapObject,
            Tagged_Union_DependentCode_Map::new_Map(value),
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_validity_cell(this: *const Self, p1: RelaxedLoadTag) -> Tagged_Union_Smi_Cell {
        TaggedMember_Union_Smi_Cell::Relaxed_Load(&raw const (*this).prototype_validity_cell_)
    }

    #[inline]
    pub unsafe fn set_prototype_validity_cell(
        this: *mut Self,
        value: Tagged_Union_Smi_Cell,
        p2: RelaxedStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_Cell::Relaxed_Store(
            &raw mut (*this).prototype_validity_cell_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn constructor_or_back_pointer(this: *const Self) -> Tagged_Object {
        let value: Tagged_Object = (*this).constructor_or_back_pointer_or_native_context_.load();
        value
    }

    #[inline]
    pub unsafe fn set_constructor_or_back_pointer(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(
            &raw mut (*this).constructor_or_back_pointer_or_native_context_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn constructor_or_back_pointer_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> Tagged_Object {
        let value =
            TaggedMember_Object::Relaxed_Load(&raw const (*this).constructor_or_back_pointer_or_native_context_);
        value
    }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> Tagged_NativeContext {
        Cast_NativeContext_Object_Tagged(
            (*this).constructor_or_back_pointer_or_native_context_.load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_native_context(this: *mut Self, value: Tagged_NativeContext, mode: WriteBarrierMode) {
        TaggedMember_Object::store(
            &raw mut (*this).constructor_or_back_pointer_or_native_context_,
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn native_context_or_null(this: *const Self) -> Tagged_Object {
        let value: Tagged_Object = (*this).constructor_or_back_pointer_or_native_context_.load();
        value
    }

    // Unlike native_context_or_null() this getter allows the value to be
    // equal to Smi::uninitialized_deserialization_value().
    #[inline]
    pub unsafe fn raw_native_context_or_null(this: *const Self) -> Tagged_Object {
        let value: Tagged_Object = (*this).constructor_or_back_pointer_or_native_context_.load();
        value
    }

    #[inline]
    pub unsafe fn wasm_type_info(this: *const Self) -> Tagged_WasmTypeInfo {
        Cast_WasmTypeInfo_Object_Tagged(
            (*this).constructor_or_back_pointer_or_native_context_.load(),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn set_wasm_type_info(this: *mut Self, value: Tagged_WasmTypeInfo, mode: WriteBarrierMode) {
        TaggedMember_Object::store(
            &raw mut (*this).constructor_or_back_pointer_or_native_context_,
            this as *mut HeapObject,
            Tagged_Object::new_TaggedImpl_1_usize(value.base.base),
            mode,
        );
    }

    #[inline]
    pub unsafe fn IsPrototypeValidityCellValid(this: *const Self) -> bool {
        let validity_cell = Self::prototype_validity_cell(this, kRelaxedLoad).base;
        if validity_cell.base.op_eq_1_usize(Self::kNoValidityCellSentinel.base) {
            // Smi validity cells should always be considered valid.
            return true;
        }
        Cell::maybe_value(Cast_Cell_Object_Tagged(validity_cell, SourceLocation::CurrentIfDebug()).op_arrow())
            .base
            .op_ne_0_usize(Self::kPrototypeChainInvalid.base)
    }

    #[inline]
    pub unsafe fn BelongsToSameNativeContextAs(this: *const Self, context: Tagged_Context) -> bool {
        let context_meta_map =
            HeapObject::map(HeapObject::map(context.op_arrow() as *const HeapObject).op_arrow() as *const HeapObject);
        let this_meta_map = HeapObject::map(this as *const HeapObject);
        this_meta_map.base.base.op_eq_1_usize(context_meta_map.base.base)
    }

    #[inline]
    pub unsafe fn GetConstructorRaw(this: *const Self) -> Tagged_Object {
        let mut maybe_constructor = Self::constructor_or_back_pointer(this);
        // Follow any back pointers.
        // We don't expect maps from another native context in the transition tree,
        // so just compare object's map against current map's meta map.
        let meta_map = HeapObject::map(this as *const HeapObject);
        while Self::ConcurrentIsHeapObjectWithMap(maybe_constructor, meta_map) {
            maybe_constructor = Self::constructor_or_back_pointer(
                Cast_Map_Object_Tagged(maybe_constructor, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
        }
        maybe_constructor
    }

    #[inline]
    pub unsafe fn GetConstructor(this: *const Self) -> Tagged_Object { Self::GetConstructorRaw(this) }

    #[inline]
    pub unsafe fn SetConstructor(this: *mut Self, constructor: Tagged_Object, mode: WriteBarrierMode) {
        rt::check!(!IsMap(Self::constructor_or_back_pointer(this)), V8_Fatal, c"!IsMap(constructor_or_back_pointer())");
        Self::set_constructor_or_back_pointer(this, constructor, mode);
    }

    #[inline]
    pub unsafe fn CopyInitialMap(isolate: *mut Isolate, map: DirectHandle_Map) -> Handle_Map {
        Self::CopyInitialMap_i32(
            isolate,
            map,
            Self::instance_size(map.op_arrow().op_arrow().op_arrow()),
            Self::GetInObjectProperties(map.op_arrow().op_arrow().op_arrow()),
            Self::UnusedPropertyFields(map.op_arrow().op_arrow().op_arrow()),
        )
    }

    #[inline]
    pub unsafe fn IsInobjectSlackTrackingInProgress(this: *const Self) -> bool {
        Self::construction_counter(this) != Self::kNoSlackTracking
    }

    #[inline]
    pub unsafe fn InobjectSlackTrackingStep(this: *mut Self, isolate: *mut Isolate) {
        if !Self::IsInobjectSlackTrackingInProgress(this) {
            return;
        }
        let counter = Self::construction_counter(this);
        if counter == Self::kSlackTrackingCounterEnd {
            // The last decrement must happen under the map_updater_access mutex,
            // together with the instance size changes.
            MapUpdater::CompleteInobjectSlackTracking(isolate, Tagged_Map::new_Map_ptr(this));
        } else {
            Self::set_construction_counter(this, counter.wrapping_sub(1));
        }
    }

    #[inline]
    pub unsafe fn SlackForArraySize(old_size: i32, size_limit: i32) -> i32 {
        let max_slack: i32 = size_limit.wrapping_sub(old_size);
        let _cmp = CmpLEImpl_i32_i32(0, max_slack);
        rt::check!(_cmp, V8_Fatal, c"0 <= max_slack");
        if old_size < 4 {
            return 1;
        }
        max_slack.min(old_size / 4)
    }

    #[inline]
    pub unsafe fn InstanceSizeFromSlack(this: *const Self, slack: i32) -> i32 {
        Self::instance_size(this).wrapping_sub(slack.wrapping_mul(kTaggedSize))
    }
}

#[inline]
pub unsafe fn ExtendedMapSizeForKind(kind: ExtendedMapKind) -> i32 {
    match kind {
        extended_map_kind::kJSInterceptorMap => return size_of::<JSInterceptorMap>() as i32,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl ExtendedMap {
    #[inline]
    pub unsafe fn relaxed_bit_field_ex(this: *const Self) -> ExtendedMap_BitsEx {
        __atomic_base_BitsEx_0::load(&raw const (*this).bit_field_ex_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_relaxed_bit_field_ex(this: *mut Self, value: ExtendedMap_BitsEx) {
        __atomic_base_BitsEx_0::store(&raw mut (*this).bit_field_ex_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn bit_field_ex(this: *const Self) -> ExtendedMap_BitsEx {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::relaxed_bit_field_ex(this)
    }

    #[inline]
    pub unsafe fn set_bit_field_ex(this: *mut Self, value: ExtendedMap_BitsEx) {
        // TODO(solanes, v8:7790, v8:11353): Make this non-atomic when TSAN sees the
        // map's store synchronization.
        Self::set_relaxed_bit_field_ex(this, value);
    }

    #[inline]
    pub unsafe fn map_kind(this: *const Self) -> ExtendedMapKind { Self::relaxed_bit_field_ex(this).map_kind() }

    #[inline]
    pub unsafe fn map_size_in_words(this: *const Self) -> u8 { Self::relaxed_bit_field_ex(this).map_size_in_words() }

    #[inline]
    pub unsafe fn map_size(this: *const Self) -> i32 {
        (Self::map_size_in_words(this) as i32).wrapping_shl(kTaggedSizeLog2 as u32)
    }

    #[inline]
    pub unsafe fn set_map_kind_and_size(this: *mut Self, kind: ExtendedMapKind, size_in_bytes: i32) {
        let size_in_words: i32 = size_in_bytes.wrapping_shr(kTaggedSizeLog2 as u32);
        let _cmp = CmpLEImpl_u32_i32(size_in_words as u32, kMaxUInt8);
        rt::check!(_cmp, V8_Fatal, c"static_cast<unsigned>(size_in_words) <= kMaxUInt8");
        Self::set_relaxed_bit_field_ex(
            this,
            ExtendedMap_BitsEx::new().with_map_kind(kind).with_map_size_in_words(size_in_words as u8),
        );
    }
}

impl NormalizedMapCache {
    #[inline]
    pub unsafe fn GetIndex(isolate: *mut Isolate, map: Tagged_Map, prototype: Tagged_HeapObject) -> i32 {
        (Map::Hash(map.op_arrow(), isolate, prototype) as u32 % Self::kEntries) as i32
    }
}

#[inline(always)]
pub unsafe fn IsNormalizedMapCache(obj: Tagged_Object) -> bool {
    let mut ho = Tagged_HeapObject::new();
    TryCast_HeapObject_Object_Tagged(obj, &raw mut ho) && IsNormalizedMapCache_Tagged_HeapObject(ho)
}

#[inline(always)]
pub unsafe fn IsNormalizedMapCache_Tagged_HeapObject(obj: Tagged_HeapObject) -> bool {
    if !IsWeakFixedArray_Tagged_HeapObject(obj) {
        return false;
    }
    if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*Cast_WeakFixedArray_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
    )) != NormalizedMapCache::kEntries
    {
        return false;
    }
    true
}

impl Map {
    pub unsafe fn GetPrototypeChainRootMap(this: *const Self, isolate: *mut Isolate) -> Tagged_Map {
        if IsJSReceiverMap(Tagged_Map::new_Map_ptr(this)) {
            return Tagged_Map::new_Map_ptr(this);
        }
        let constructor_function_index = Self::GetConstructorFunctionIndex(this);
        if constructor_function_index != Self::kNoConstructorFunctionIndex {
            let native_context =
                Tagged_Context::new_NativeContext(Context::native_context(Isolate::context(isolate).op_arrow()));
            let constructor_function = Cast_JSFunction_Object_Tagged(
                Context::GetNoCell(native_context.op_arrow(), constructor_function_index),
                SourceLocation::CurrentIfDebug(),
            );
            return JSFunction::initial_map(constructor_function.op_arrow());
        }
        HeapObject::map(
            &raw const (*ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.op_arrow()).base.base.base,
        )
    }

    // static
    pub unsafe fn GetConstructorFunction(
        map: Tagged_Map,
        native_context: Tagged_Context,
    ) -> optional_Tagged_JSFunction {
        if IsPrimitiveMap(map) {
            let constructor_function_index = Self::GetConstructorFunctionIndex(map.op_arrow());
            if constructor_function_index != Self::kNoConstructorFunctionIndex {
                return optional_Tagged_JSFunction::new_Tagged_JSFunction_0(Cast_JSFunction_Object_Tagged(
                    Context::GetNoCell(native_context.op_arrow(), constructor_function_index),
                    SourceLocation::CurrentIfDebug(),
                ));
            }
        }
        optional_Tagged_JSFunction::new()
    }

    // LINT.IfChange(get_visitor_id)
    pub unsafe fn GetVisitorId(map: Tagged_Map) -> VisitorId {
        let instance_type = Self::instance_type(map.op_arrow()) as i32;
        if instance_type < instance_types::FIRST_NONSTRING_TYPE as i32 {
            match instance_type as u32 & kStringRepresentationMask {
                kSeqStringTag => {
                    if (instance_type as u32 & kStringEncodingMask) == kOneByteStringTag {
                        return kVisitSeqOneByteString;
                    } else {
                        return kVisitSeqTwoByteString;
                    }
                }
                kConsStringTag => {
                    if IsShortcutCandidate(instance_type) {
                        return kVisitShortcutCandidate;
                    } else {
                        return kVisitConsString;
                    }
                }
                kSlicedStringTag => return kVisitSlicedString,
                kExternalStringTag => return kVisitExternalString,
                kThinStringTag => return kVisitThinString,
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        if IsJSApiObject_InstanceType(Self::instance_type(map.op_arrow())) {
            return kVisitJSApiObject;
        }
        match instance_type as InstanceType {
            instance_types::FILLER_TYPE => return kVisitFiller,
            instance_types::FREE_SPACE_TYPE => return kVisitFreeSpace,
            instance_types::EMBEDDER_DATA_ARRAY_TYPE => return kVisitEmbedderDataArray,
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE
            | instance_types::REGISTERED_SYMBOL_TABLE_TYPE
            | instance_types::HASH_TABLE_TYPE
            | instance_types::ORDERED_HASH_MAP_TYPE
            | instance_types::ORDERED_HASH_SET_TYPE
            | instance_types::ORDERED_NAME_DICTIONARY_TYPE
            | instance_types::NAME_DICTIONARY_TYPE
            | instance_types::SIMPLE_NAME_DICTIONARY_TYPE
            | instance_types::GLOBAL_DICTIONARY_TYPE
            | instance_types::NUMBER_DICTIONARY_TYPE
            | instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE => return kVisitFixedArray,
            instance_types::AWAIT_CONTEXT_TYPE
            | instance_types::BLOCK_CONTEXT_TYPE
            | instance_types::CATCH_CONTEXT_TYPE
            | instance_types::DEBUG_EVALUATE_CONTEXT_TYPE
            | instance_types::EVAL_CONTEXT_TYPE
            | instance_types::FUNCTION_CONTEXT_TYPE
            | instance_types::MODULE_CONTEXT_TYPE
            | instance_types::SCRIPT_CONTEXT_TYPE
            | instance_types::WITH_CONTEXT_TYPE => return kVisitContext,
            instance_types::NATIVE_CONTEXT_TYPE => return kVisitNativeContext,
            instance_types::CONTEXT_CELL_TYPE => return kVisitContextCell,
            instance_types::EPHEMERON_HASH_TABLE_TYPE => return kVisitEphemeronHashTable,
            instance_types::PROPERTY_ARRAY_TYPE => return kVisitPropertyArray,
            instance_types::SCOPE_INFO_TYPE => return kVisitScopeInfo,
            instance_types::DESCRIPTOR_ARRAY_TYPE => return kVisitDescriptorArray,
            instance_types::FEEDBACK_CELL_TYPE => return kVisitFeedbackCell,
            instance_types::FEEDBACK_METADATA_TYPE => return kVisitFeedbackMetadata,
            instance_types::FEEDBACK_VECTOR_TYPE => return kVisitFeedbackVector,
            instance_types::ODDBALL_TYPE => return kVisitOddball,
            instance_types::HOLE_TYPE => return kVisitHole,
            instance_types::MAP_TYPE => return kVisitMap,
            instance_types::CELL_TYPE => return kVisitCell,
            instance_types::PROPERTY_CELL_TYPE => return kVisitPropertyCell,
            instance_types::MEGA_DOM_HANDLER_TYPE => return kVisitMegaDomHandler,
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE => return kVisitOnHeapBasicBlockProfilerData,
            instance_types::SORT_STATE_TYPE => return kVisitSortState,
            instance_types::WASM_FAST_API_CALL_DATA_TYPE => return kVisitWasmFastApiCallData,
            instance_types::WASM_STRING_VIEW_ITER_TYPE => return kVisitWasmStringViewIter,
            instance_types::TURBOFAN_BITSET_TYPE_TYPE => return kVisitTurbofanBitsetType,
            instance_types::TURBOFAN_UNION_TYPE_TYPE => return kVisitTurbofanUnionType,
            instance_types::TURBOFAN_RANGE_TYPE_TYPE => return kVisitTurbofanRangeType,
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE => return kVisitTurbofanHeapConstantType,
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE => return kVisitTurbofanOtherNumberConstantType,
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE => return kVisitTurboshaftWord32RangeType,
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE => return kVisitTurboshaftWord32SetType,
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE => return kVisitTurboshaftWord64RangeType,
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE => return kVisitTurboshaftWord64SetType,
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE => return kVisitTurboshaftFloat64RangeType,
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE => return kVisitTurboshaftFloat64SetType,
            instance_types::TRANSITION_ARRAY_TYPE => return kVisitTransitionArray,
            instance_types::JS_WEAK_MAP_TYPE | instance_types::JS_WEAK_SET_TYPE => return kVisitJSWeakCollection,
            instance_types::ACCESSOR_INFO_TYPE => return kVisitAccessorInfo,
            instance_types::INTERCEPTOR_INFO_TYPE => return kVisitInterceptorInfo,
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE => return kVisitFunctionTemplateInfo,
            instance_types::OBJECT_TEMPLATE_INFO_TYPE | instance_types::DICTIONARY_TEMPLATE_INFO_TYPE => {
                return kVisitStruct;
            }
            instance_types::SYMBOL_TYPE => return kVisitSymbol,
            instance_types::JS_ARRAY_BUFFER_TYPE => return kVisitJSArrayBuffer,
            instance_types::JS_DATA_VIEW_TYPE | instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE => {
                return kVisitJSDataViewOrRabGsabDataView;
            }
            instance_types::JS_EXTERNAL_OBJECT_TYPE => return kVisitJSExternalObject,
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE
            | instance_types::JS_FUNCTION_TYPE
            | instance_types::JS_CLASS_CONSTRUCTOR_TYPE
            | instance_types::JS_PROMISE_CONSTRUCTOR_TYPE
            | instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE
            | instance_types::JS_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE
            | instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE => return kVisitJSFunction,
            instance_types::JS_TYPED_ARRAY_TYPE => return kVisitJSTypedArray,
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE => return kVisitJSTypedArray,
            instance_types::DOUBLE_STRING_CACHE_TYPE => return kVisitDoubleStringCache,
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE => return kVisitSmallOrderedHashMap,
            instance_types::SMALL_ORDERED_HASH_SET_TYPE => return kVisitSmallOrderedHashSet,
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE => return kVisitSmallOrderedNameDictionary,
            instance_types::SWISS_NAME_DICTIONARY_TYPE => return kVisitSwissNameDictionary,
            instance_types::SHARED_FUNCTION_INFO_TYPE => return kVisitSharedFunctionInfo,
            instance_types::PREPARSE_DATA_TYPE => return kVisitPreparseData,
            instance_types::COVERAGE_INFO_TYPE => return kVisitCoverageInfo,
            instance_types::JS_PROMISE_TYPE => {
                let has_raw_data_fields: bool = JSObject::GetEmbedderFieldCount_Tagged_Map(map) > 0;
                return if has_raw_data_fields { kVisitJSObject } else { kVisitJSObjectFast };
            }
            instance_types::JS_ARGUMENTS_OBJECT_TYPE
            | instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_ARRAY_ITERATOR_TYPE
            | instance_types::JS_ARRAY_TYPE
            | instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE
            | instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE
            | instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE
            | instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE
            | instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE
            | instance_types::JS_DISPOSABLE_STACK_BASE_TYPE
            | instance_types::JS_ERROR_TYPE
            | instance_types::JS_GENERATOR_OBJECT_TYPE
            | instance_types::JS_ITERATOR_FILTER_HELPER_TYPE
            | instance_types::JS_ITERATOR_MAP_HELPER_TYPE
            | instance_types::JS_ITERATOR_TAKE_HELPER_TYPE
            | instance_types::JS_ITERATOR_DROP_HELPER_TYPE
            | instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE
            | instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE
            | instance_types::JS_ITERATOR_ZIP_HELPER_TYPE
            | instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE
            | instance_types::JS_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_MAP_KEY_ITERATOR_TYPE
            | instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_MAP_TYPE
            | instance_types::JS_MAP_VALUE_ITERATOR_TYPE
            | instance_types::JS_MESSAGE_OBJECT_TYPE
            | instance_types::JS_MODULE_NAMESPACE_TYPE
            | instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
            | instance_types::JS_OBJECT_PROTOTYPE_TYPE
            | instance_types::JS_OBJECT_TYPE
            | instance_types::JS_PRIMITIVE_WRAPPER_TYPE
            | instance_types::JS_PROMISE_PROTOTYPE_TYPE
            | instance_types::JS_REG_EXP_PROTOTYPE_TYPE
            | instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE
            | instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE
            | instance_types::JS_SET_PROTOTYPE_TYPE
            | instance_types::JS_SET_TYPE
            | instance_types::JS_SET_VALUE_ITERATOR_TYPE
            | instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE
            | instance_types::JS_SHADOW_REALM_TYPE
            | instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE
            | instance_types::JS_STRING_ITERATOR_TYPE
            | instance_types::JS_TEMPORAL_DURATION_TYPE
            | instance_types::JS_TEMPORAL_INSTANT_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE
            | instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE
            | instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE
            | instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE
            | instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE
            | instance_types::JS_RAW_JSON_TYPE
            | instance_types::JS_V8_BREAK_ITERATOR_TYPE
            | instance_types::JS_COLLATOR_TYPE
            | instance_types::JS_DATE_TIME_FORMAT_TYPE
            | instance_types::JS_DISPLAY_NAMES_TYPE
            | instance_types::JS_DURATION_FORMAT_TYPE
            | instance_types::JS_LIST_FORMAT_TYPE
            | instance_types::JS_LOCALE_TYPE
            | instance_types::JS_NUMBER_FORMAT_TYPE
            | instance_types::JS_PLURAL_RULES_TYPE
            | instance_types::JS_RELATIVE_TIME_FORMAT_TYPE
            | instance_types::JS_SEGMENT_ITERATOR_TYPE
            | instance_types::JS_SEGMENTER_TYPE
            | instance_types::JS_SEGMENTS_TYPE
            | instance_types::WASM_EXCEPTION_PACKAGE_TYPE
            | instance_types::WASM_MODULE_OBJECT_TYPE
            | instance_types::WASM_VALUE_OBJECT_TYPE
            | instance_types::JS_BOUND_FUNCTION_TYPE
            | instance_types::JS_WRAPPED_FUNCTION_TYPE => {
                let _cmp = CmpEQImpl_i32_i32(0, JSObject::GetEmbedderFieldCount_Tagged_Map(map));
                rt::check!(_cmp, V8_Fatal, c"0 == JSObject::GetEmbedderFieldCount(map)");
                return kVisitJSObjectFast;
            }
            instance_types::JS_REG_EXP_TYPE => return kVisitJSRegExp,
            instance_types::JS_GLOBAL_PROXY_TYPE => return kVisitJSGlobalProxy,
            instance_types::JS_API_OBJECT_TYPE
            | instance_types::JS_GLOBAL_OBJECT_TYPE
            | instance_types::JS_SPECIAL_API_OBJECT_TYPE => return kVisitJSApiObject,
            instance_types::CPP_GCMANAGED_BASE_TYPE => return kVisitCppGCManagedBase,
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE => return kVisitCppHeapExternalObject,
            instance_types::JS_DATE_TYPE => return kVisitJSDate,
            instance_types::JS_WEAK_REF_TYPE => return kVisitJSWeakRef,
            instance_types::JS_PROXY_TYPE => return kVisitJSProxy,
            instance_types::WEAK_CELL_TYPE => return kVisitWeakCell,
            instance_types::JS_FINALIZATION_REGISTRY_TYPE => return kVisitJSFinalizationRegistry,
            instance_types::HEAP_NUMBER_TYPE => return kVisitHeapNumber,
            instance_types::HASH_SEED_WRAPPER_TYPE => return kVisitHashSeedWrapper,
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE => return kVisitUninitializedHeapNumber,
            instance_types::FOREIGN_TYPE => return kVisitForeign,
            instance_types::BIGINT_TYPE => return kVisitBigInt,
            instance_types::ALLOCATION_SITE_TYPE => return kVisitAllocationSite,
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE
            | instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE
            | instance_types::CALLABLE_TASK_TYPE
            | instance_types::CALLBACK_TASK_TYPE
            | instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE
            | instance_types::ASYNC_RESUME_TASK_TYPE
            | instance_types::ACCESS_CHECK_INFO_TYPE
            | instance_types::ACCESSOR_PAIR_TYPE
            | instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE
            | instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE
            | instance_types::ASYNC_GENERATOR_REQUEST_TYPE
            | instance_types::BREAK_POINT_TYPE
            | instance_types::BREAK_POINT_INFO_TYPE
            | instance_types::CLASS_BOILERPLATE_TYPE
            | instance_types::CLASS_POSITIONS_TYPE
            | instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE
            | instance_types::ENUM_CACHE_TYPE
            | instance_types::ERROR_STACK_DATA_TYPE
            | instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE
            | instance_types::MODULE_REQUEST_TYPE
            | instance_types::PROMISE_CAPABILITY_TYPE
            | instance_types::PROMISE_REACTION_TYPE
            | instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE
            | instance_types::SCRIPT_TYPE
            | instance_types::SCRIPT_OR_MODULE_TYPE
            | instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE
            | instance_types::STACK_FRAME_INFO_TYPE
            | instance_types::STACK_TRACE_INFO_TYPE
            | instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE
            | instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE
            | instance_types::TUPLE2_TYPE
            | instance_types::WASM_EXCEPTION_TAG_TYPE => return kVisitStruct,
            instance_types::PROTOTYPE_INFO_TYPE => return kVisitPrototypeInfo,
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE => return kVisitPrototypeSharedClosureInfo,
            instance_types::CALL_SITE_INFO_TYPE => return kVisitCallSiteInfo,
            instance_types::BYTECODE_WRAPPER_TYPE => return kVisitBytecodeWrapper,
            instance_types::CODE_WRAPPER_TYPE => return kVisitCodeWrapper,
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE => return kVisitRegExpBoilerplateDescription,
            instance_types::REG_EXP_DATA_WRAPPER_TYPE => return kVisitRegExpDataWrapper,
            instance_types::LOAD_HANDLER_TYPE | instance_types::STORE_HANDLER_TYPE => return kVisitDataHandler,
            instance_types::SOURCE_TEXT_MODULE_TYPE => return kVisitSourceTextModule,
            instance_types::SYNTHETIC_MODULE_TYPE => return kVisitSyntheticModule,
            instance_types::WASM_ARRAY_TYPE => return kVisitWasmArray,
            instance_types::WASM_CUSTOM_MAP_TYPE => return kVisitWasmCustomMap,
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE => return kVisitJSObject,
            instance_types::WASM_FUNC_REF_TYPE => return kVisitWasmFuncRef,
            instance_types::WASM_GLOBAL_OBJECT_TYPE => return kVisitWasmGlobalObject,
            instance_types::WASM_INSTANCE_OBJECT_TYPE => return kVisitWasmInstanceObject,
            instance_types::WASM_MEMORY_OBJECT_TYPE => return kVisitWasmMemoryObject,
            instance_types::WASM_NULL_TYPE => return kVisitWasmNull,
            instance_types::WASM_RESUME_DATA_TYPE => return kVisitWasmResumeData,
            instance_types::WASM_STRUCT_TYPE => return kVisitWasmStruct,
            instance_types::WASM_CONTINUATION_OBJECT_TYPE => return kVisitWasmContinuationObject,
            instance_types::WASM_STACK_OBJECT_TYPE => return kVisitWasmStackObject,
            instance_types::WASM_SUSPENDING_OBJECT_TYPE => return kVisitWasmSuspendingObject,
            instance_types::WASM_TABLE_OBJECT_TYPE => return kVisitWasmTableObject,
            instance_types::WASM_TAG_OBJECT_TYPE => return kVisitWasmTagObject,
            instance_types::WASM_TYPE_INFO_TYPE => return kVisitWasmTypeInfo,
            instance_types::ARRAY_LIST_TYPE => return kVisitArrayList,
            instance_types::BYTE_ARRAY_TYPE => return kVisitByteArray,
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE => return kVisitClosureFeedbackCellArray,
            instance_types::FIXED_ARRAY_TYPE => return kVisitFixedArray,
            instance_types::FIXED_DOUBLE_ARRAY_TYPE => return kVisitFixedDoubleArray,
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE => return kVisitObjectBoilerplateDescription,
            instance_types::REG_EXP_MATCH_INFO_TYPE => return kVisitRegExpMatchInfo,
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE => return kVisitScriptContextTable,
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE => return kVisitSloppyArgumentsElements,
            instance_types::WEAK_ARRAY_LIST_TYPE => return kVisitWeakArrayList,
            instance_types::WEAK_FIXED_ARRAY_TYPE => return kVisitWeakFixedArray,
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE => return kVisitWeakHomomorphicFixedArray,
            instance_types::BYTECODE_ARRAY_TYPE => return kVisitBytecodeArray,
            instance_types::CODE_TYPE => return kVisitCode,
            instance_types::DEBUG_INFO_TYPE => return kVisitDebugInfo,
            instance_types::INSTRUCTION_STREAM_TYPE => return kVisitInstructionStream,
            instance_types::INTERPRETER_DATA_TYPE => return kVisitInterpreterData,
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE => return kVisitUncompiledDataWithPreparseData,
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE => {
                return kVisitUncompiledDataWithoutPreparseData;
            }
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE => {
                return kVisitUncompiledDataWithPreparseDataAndJob;
            }
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE => {
                return kVisitUncompiledDataWithoutPreparseDataWithJob;
            }
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE => return kVisitSharedFunctionInfoWrapper,
            instance_types::PROTECTED_FIXED_ARRAY_TYPE => return kVisitProtectedFixedArray,
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE => return kVisitProtectedWeakFixedArray,
            instance_types::TRUSTED_BYTE_ARRAY_TYPE => return kVisitTrustedByteArray,
            instance_types::TRUSTED_FIXED_ARRAY_TYPE => return kVisitTrustedFixedArray,
            instance_types::TRUSTED_FOREIGN_TYPE => return kVisitTrustedForeign,
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE => return kVisitTrustedWeakFixedArray,
            instance_types::ATOM_REG_EXP_DATA_TYPE => return kVisitAtomRegExpData,
            instance_types::IR_REG_EXP_DATA_TYPE => return kVisitIrRegExpData,
            instance_types::REG_EXP_DATA_TYPE => return kVisitRegExpData,
            instance_types::WASM_IMPORT_DATA_TYPE => return kVisitWasmImportData,
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE => return kVisitWasmCapiFunctionData,
            instance_types::WASM_DISPATCH_TABLE_TYPE => return kVisitWasmDispatchTable,
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE => return kVisitWasmDispatchTableForImports,
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE => return kVisitWasmExportedFunctionData,
            instance_types::WASM_INTERNAL_FUNCTION_TYPE => return kVisitWasmInternalFunction,
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE => return kVisitWasmTrustedInstanceData,
            instance_types::WASM_SUSPENDER_OBJECT_TYPE => return kVisitWasmSuspenderObject,
            _ => {}
        }
        rt::local!(name, string);
        crate::src::objects::objects::ToString(name, Self::instance_type(map.op_arrow()));
        let _name = rt::guard(name);
        V8_Fatal(
            c"Instance type %s (code %d) not mapped to VisitorId.".as_ptr(),
            rt::va!(string::c_str(name), instance_type),
        )
    }

    // static
    pub unsafe fn WrapFieldType(type_: DirectHandle_FieldType) -> MaybeObjectDirectHandle {
        if IsClass(type_.op_deref()) {
            return MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_Map_DirectHandle_Map(
                FieldType::AsClass_DirectHandle_FieldType(type_),
            ));
        }
        MaybeObjectDirectHandle::new_DirectHandle_Object(DirectHandle_Object::new_FieldType(type_))
    }

    // static
    pub unsafe fn UnwrapFieldType(wrapped_type: Tagged_MaybeObject) -> Tagged_FieldType {
        let mut heap_object = Tagged_HeapObject::new();
        if wrapped_type.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            return Cast_FieldType_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
        }
        Cast_FieldType_MaybeObject_Tagged(wrapped_type, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn CopyWithField(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        name: DirectHandle_Name,
        mut type_: DirectHandle_FieldType,
        attributes: PropertyAttributes,
        mut constness: PropertyConstness,
        mut representation: Representation,
        flag: TransitionFlag,
    ) -> MaybeHandle_Map {
        // Ensure the descriptor array does not get too big.
        if Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()) >= kMaxNumberOfDescriptors {
            return MaybeHandle_Map::new();
        }
        // Compute the new offset for new field.
        let offset = Self::NextFreeFieldStorageLocation(map.op_arrow().op_arrow().op_arrow());
        if Self::instance_type(map.op_arrow().op_arrow().op_arrow()) == instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE
        {
            constness = property_constness::kMutable;
            representation = Representation::Tagged();
            type_ = FieldType::Any_Isolate_ptr(isolate);
        } else {
            Self::GeneralizeIfCanHaveTransitionableFastElementsKind(
                isolate,
                Self::instance_type(map.op_arrow().op_arrow().op_arrow()),
                &raw mut representation,
                &raw mut type_,
            );
        }
        let wrapped_type = Self::WrapFieldType(type_);
        let mut d = Descriptor::DataField_DirectHandle_Name_FieldStorageLocation_Property(
            name,
            offset,
            attributes,
            constness,
            representation,
            &raw const wrapped_type,
        );
        MaybeHandle_Map::new_Map(Self::CopyAddDescriptor(isolate, map, &raw mut d, flag))
    }

    pub unsafe fn CopyWithConstant(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        name: DirectHandle_Name,
        constant: DirectHandle_Object,
        attributes: PropertyAttributes,
        flag: TransitionFlag,
    ) -> MaybeHandle_Map {
        // Ensure the descriptor array does not get too big.
        if Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()) >= kMaxNumberOfDescriptors {
            return MaybeHandle_Map::new();
        }
        let representation = Object::OptimalRepresentation(constant.op_deref());
        let type_ = Object::OptimalType(constant.op_deref(), isolate, representation);
        Self::CopyWithField(isolate, map, name, type_, attributes, property_constness::kConst, representation, flag)
    }

    pub unsafe fn InstancesNeedRewriting(this: *const Self, target: Tagged_Map, cmode: ConcurrencyMode) -> bool {
        let target_number_of_fields = Self::NumberOfFields(target.op_arrow(), cmode);
        let target_inobject = Self::GetInObjectProperties(target.op_arrow());
        let target_unused = Self::UnusedPropertyFields(target.op_arrow());
        let mut old_number_of_fields: i32 = 0;
        Self::InstancesNeedRewriting_i32(
            this,
            target,
            target_number_of_fields,
            target_inobject,
            target_unused,
            &raw mut old_number_of_fields,
            cmode,
        )
    }

    pub unsafe fn InstancesNeedRewriting_i32(
        this: *const Self,
        target: Tagged_Map,
        target_number_of_fields: i32,
        target_inobject: i32,
        target_unused: i32,
        old_number_of_fields: *mut i32,
        cmode: ConcurrencyMode,
    ) -> bool {
        // If fields were added (or removed), rewrite the instance.
        *old_number_of_fields = Self::NumberOfFields(this, cmode);
        if target_number_of_fields != *old_number_of_fields {
            return true;
        }
        // If smi descriptors were replaced by double descriptors, rewrite.
        let old_desc: Tagged_DescriptorArray = if IsConcurrent(cmode) {
            Self::instance_descriptors_AcquireLoadTag(this, kAcquireLoad)
        } else {
            Self::instance_descriptors(this)
        };
        let new_desc: Tagged_DescriptorArray = if IsConcurrent(cmode) {
            Self::instance_descriptors_AcquireLoadTag(target.op_arrow(), kAcquireLoad)
        } else {
            Self::instance_descriptors(target.op_arrow())
        };
        let mut range_1 = Self::IterateOwnDescriptors(this);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            if DescriptorArray::GetDetails(new_desc.op_arrow(), i).representation().IsDouble()
                != DescriptorArray::GetDetails(old_desc.op_arrow(), i).representation().IsDouble()
            {
                return true;
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // If no fields were added, and no inobject properties were removed, setting
        // the map is sufficient.
        if target_inobject == Self::GetInObjectProperties(this) {
            return false;
        }
        if target_number_of_fields <= target_inobject {
            return false;
        }
        // Otherwise, properties will need to be moved to the backing store.
        true
    }

    pub unsafe fn NumberOfFields(this: *const Self, cmode: ConcurrencyMode) -> i32 {
        let descriptors: Tagged_DescriptorArray = if IsConcurrent(cmode) {
            Self::instance_descriptors_AcquireLoadTag(this, kAcquireLoad)
        } else {
            Self::instance_descriptors(this)
        };
        let mut result: i32 = 0;
        let mut range_1 = Self::IterateOwnDescriptors(this);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            if DescriptorArray::GetDetails(descriptors.op_arrow(), i).location() == property_location::kField {
                result = result.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        result
    }

    pub unsafe fn GetFieldCounts(this: *const Self) -> Map_FieldCounts {
        let descriptors = Self::instance_descriptors(this);
        let mut mutable_count: i32 = 0;
        let mut const_count: i32 = 0;
        let mut range_1 = Self::IterateOwnDescriptors(this);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let details = DescriptorArray::GetDetails(descriptors.op_arrow(), i);
            if details.location() == property_location::kField {
                match details.constness() {
                    property_constness::kMutable => {
                        mutable_count = mutable_count.wrapping_add(1);
                    }
                    property_constness::kConst => {
                        const_count = const_count.wrapping_add(1);
                    }
                    _ => {}
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Map_FieldCounts::new(mutable_count, const_count)
    }

    pub unsafe fn DeprecateTransitionTree(this: *mut Self, isolate: *mut Isolate) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        Self::DeprecateTransitionTreeImpl(this, isolate);
    }

    pub unsafe fn DeprecateTransitionTreeImpl(this: *mut Self, mut isolate: *mut Isolate) {
        if Self::is_deprecated(this) {
            return;
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let mut transitions = TransitionsAccessor::new(isolate, Tagged_Map::new_Map_ptr(this), false);
        TransitionsAccessor::ForEachTransition_Lambda_mutrtcvoid(
            &raw mut transitions,
            &raw mut no_gc,
            Map_DeprecateTransitionTreeImpl_Lambda { isolate: &raw mut isolate },
            std::ptr::null_mut::<rt::c_void>(),
        );
        Self::set_is_deprecated(this, true);
        if (*v8_flags.p()).log_maps.to_bool() {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent_DisallowGarbageCollection_ref(
                    Isolate::v8_file_logger(isolate),
                    &raw mut no_gc,
                    c"Deprecate".as_ptr(),
                    Tagged_Map::new_Map_ptr(this),
                    Tagged_Map::new(),
                    std::ptr::null::<i8>(),
                    Tagged_HeapObject::new(),
                );
            }
        }
        DependentCode::DeoptimizeDependencyGroups_Map(
            isolate,
            Tagged_Map::new_Map_ptr(this),
            Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kTransitionGroup),
        );
        Self::NotifyLeafMapLayoutChange(this, isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_DeprecateTransitionTreeImpl_Lambda {
    pub isolate: *mut *mut Isolate,
}

impl Map_DeprecateTransitionTreeImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged_Map) {
        Map::DeprecateTransitionTreeImpl(map.op_arrow(), *(*this).isolate);
    }
}

impl Map {
    // Installs |new_descriptors| over the current instance_descriptors to ensure
    // proper sharing of descriptor arrays.
    pub unsafe fn ReplaceDescriptors(this: *mut Self, isolate: *mut Isolate, new_descriptors: Tagged_DescriptorArray) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        // Don't overwrite the empty descriptor array, initial map's descriptors, or
        // special transition map's descriptors (such as an elements kind transition
        // or integrity level transition).
        let nof = Self::NumberOfOwnDescriptors(this);
        let back_pointer = Tagged_Object::new_TaggedImpl_1_usize(Self::GetBackPointer(this).base);
        if nof == 0
            || IsUndefined(back_pointer)
            || Self::NumberOfOwnDescriptors(
                Cast_Map_Object_Tagged(back_pointer, SourceLocation::CurrentIfDebug()).op_arrow(),
            ) == nof
        {
            return;
        }
        let to_replace = Self::instance_descriptors(this);
        // Replace descriptors by new_descriptors in all maps that share it. The old
        // descriptors will not be trimmed in the mark-compactor, we need to mark
        // all its elements.
        let mut current = Tagged_Map::new_Map_ptr(this);
        while Self::instance_descriptors(current.op_arrow()).base.base.op_eq_1_usize(to_replace.base.base) {
            let mut next = Tagged_Map::new();
            if !Self::TryGetBackPointer(current.op_arrow(), &raw mut next) {
                break;
            }
            Self::SetEnumLength(current.op_arrow(), kInvalidEnumCacheSentinel);
            Self::UpdateDescriptors(
                current.op_arrow(),
                new_descriptors,
                Self::NumberOfOwnDescriptors(current.op_arrow()),
            );
            current = next;
        }
        Self::set_owns_descriptors(this, false);
    }

    pub unsafe fn FindRootMap(this: *const Self) -> Tagged_Map {
        let mut result = Tagged_Map::new_Map_ptr(this);
        loop {
            let mut parent = Tagged_Map::new();
            if !Self::TryGetBackPointer(result.op_arrow(), &raw mut parent) {
                return result;
            }
            result = parent;
        }
    }

    pub unsafe fn FindFieldOwner(this: *const Self, descriptor: InternalIndex) -> Tagged_Map {
        let mut result = Tagged_Map::new_Map_ptr(this);
        loop {
            let mut parent = Tagged_Map::new();
            if !Self::TryGetBackPointer(result.op_arrow(), &raw mut parent) {
                break;
            }
            if Self::NumberOfOwnDescriptors(parent.op_arrow()) <= descriptor.as_int() {
                break;
            }
            result = parent;
        }
        result
    }
}

pub unsafe fn SearchMigrationTarget(isolate: *mut Isolate, old_map: Tagged_Map) -> Tagged_Map {
    let mut target = old_map;
    loop {
        target = TransitionsAccessor::GetMigrationTarget(&mut TransitionsAccessor::new(isolate, target, false));
        if !(!target.base.is_null() && Map::is_deprecated(target.op_arrow())) {
            break;
        }
    }
    if target.base.is_null() {
        return Tagged_Map::new();
    }
    target
}

impl Map {
    // static
    pub unsafe fn TryUpdate(isolate: *mut Isolate, old_map: Handle_Map) -> MaybeHandle_Map {
        rt::local!(no_deoptimization, DisallowDeoptimization);
        DisallowDeoptimization::ctor_Isolate_ptr(no_deoptimization, isolate);
        let _no_deoptimization = rt::guard(no_deoptimization);
        if !Self::is_deprecated(old_map.op_arrow().op_arrow()) {
            return MaybeHandle_Map::new_Map(old_map);
        }
        if FlagValues::fast_map_update.to_bool() {
            let target_map = SearchMigrationTarget(isolate, old_map.op_deref());
            if !target_map.base.is_null() {
                return MaybeHandle_Map::new_Map(handle_Map(target_map, isolate));
            }
        }
        let mut new_map = MapUpdater::TryUpdateNoLock(isolate, old_map.op_deref(), concurrency_mode::kSynchronous);
        if !new_map.base.base.base.base.base.has_value() {
            return MaybeHandle_Map::new();
        }
        if FlagValues::fast_map_update.to_bool() {
            TransitionsAccessor::SetMigrationTarget(
                isolate,
                DirectHandle_Map::new_Map(old_map),
                *optional_Tagged_Map::op_deref(&raw mut new_map),
            );
        }
        MaybeHandle_Map::new_Map(handle_Map(*optional_Tagged_Map::op_deref(&raw mut new_map), isolate))
    }

    pub unsafe fn TryReplayPropertyTransitions(
        this: *mut Self,
        isolate: *mut Isolate,
        old_map: Tagged_Map,
        cmode: ConcurrencyMode,
    ) -> Tagged_Map {
        let root_nof = Self::NumberOfOwnDescriptors(this);
        let old_nof = Self::NumberOfOwnDescriptors(old_map.op_arrow());
        // TODO(jgruber,chromium:1239009): The main thread should use non-atomic
        // reads, but this currently leads to odd behavior (see the linked bug).
        // Investigate and fix this properly. Also below and in called functions.
        let old_descriptors = Self::instance_descriptors_AcquireLoadTag(old_map.op_arrow(), kAcquireLoad);
        let mut new_map = Tagged_Map::new_Map_ptr(this);
        let mut range_1 = InternalIndex_Range::new_usize(root_nof as usize, old_nof as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let old_details = DescriptorArray::GetDetails(old_descriptors.op_arrow(), i);
            let transition = TransitionsAccessor::SearchTransition(
                &mut TransitionsAccessor::new(isolate, new_map, IsConcurrent(cmode)),
                DescriptorArray::GetKey(old_descriptors.op_arrow(), i),
                old_details.kind(),
                old_details.attributes(),
            );
            if transition.base.is_null() {
                return Tagged_Map::new();
            }
            new_map = transition;
            let new_descriptors = Self::instance_descriptors_AcquireLoadTag(new_map.op_arrow(), kAcquireLoad);
            let new_details = DescriptorArray::GetDetails(new_descriptors.op_arrow(), i);
            if !IsGeneralizableTo_PropertyConstness(old_details.constness(), new_details.constness()) {
                return Tagged_Map::new();
            }
            if !Representation::fits_into(&old_details.representation(), new_details.representation()) {
                return Tagged_Map::new();
            }
            if new_details.location() == property_location::kField {
                if new_details.kind() == property_kind::kData {
                    let new_type = DescriptorArray::GetFieldType(new_descriptors.op_arrow(), i);
                    let old_type = DescriptorArray::GetFieldType(old_descriptors.op_arrow(), i);
                    if !FieldType::NowIs(old_type, new_type) {
                        return Tagged_Map::new();
                    }
                } else {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            } else if old_details.location() == property_location::kField
                || DescriptorArray::GetStrongValue(old_descriptors.op_arrow(), i)
                    .base
                    .op_ne_1_usize(DescriptorArray::GetStrongValue(new_descriptors.op_arrow(), i).base)
            {
                return Tagged_Map::new();
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        if Self::NumberOfOwnDescriptors(new_map.op_arrow()) != old_nof {
            return Tagged_Map::new();
        }
        new_map
    }

    // static
    pub unsafe fn Update(isolate: *mut Isolate, map: DirectHandle_Map) -> DirectHandle_Map {
        if !Self::is_deprecated(map.op_arrow().op_arrow().op_arrow()) {
            return map;
        }
        if FlagValues::fast_map_update.to_bool() {
            let target_map = SearchMigrationTarget(isolate, map.op_deref());
            if !target_map.base.is_null() {
                return DirectHandle_Map::new_Tagged_Map_Isolate_ptr(target_map, isolate);
            }
        }
        {
            rt::local!(t_1, MapUpdater);
            MapUpdater::ctor(t_1, isolate, map);
            DirectHandle_Map::new_Map(MapUpdater::Update(t_1))
        }
    }

    pub unsafe fn EnsureDescriptorSlack(isolate: *mut Isolate, map: DirectHandle_Map, slack: i32) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        rt::check!(Self::owns_descriptors(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->owns_descriptors()");
        let descriptors = DirectHandle_DescriptorArray::new(
            Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let old_size = Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        if slack <= DescriptorArray::number_of_slack_descriptors(descriptors.op_arrow().op_arrow().op_arrow()) as i32 {
            return;
        }
        // Since this map owns the descriptor array and we are going to replace the
        // old descriptor array with a new one, we can reuse the previous lookup
        // table and remove it from the old descriptor array.
        let new_descriptors = DescriptorArray::CopyUpTo(isolate, descriptors, old_size, slack, true);
        if old_size == 0 {
            Self::UpdateDescriptors(
                map.op_arrow().op_arrow().op_arrow(),
                new_descriptors.op_deref(),
                Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
            );
            return;
        }
        // If the source descriptors had an enum cache we copy it. This ensures
        // that the maps to which we push the new descriptor array back can rely
        // on a cache always being available once it is set. If the map has more
        // enumerated descriptors than available in the original cache, the cache
        // will be lazily replaced by the extended cache when needed.
        DescriptorArray::CopyEnumCacheFrom(new_descriptors.op_arrow().op_arrow().op_arrow(), descriptors.op_deref());
        // Update the descriptors from {map} (inclusive) until the initial map
        // (exclusive). In the case that {map} is the initial map, update it.
        Self::UpdateDescriptors(
            map.op_arrow().op_arrow().op_arrow(),
            new_descriptors.op_deref(),
            Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
        );
        let mut next =
            Tagged_Object::new_TaggedImpl_1_usize(Self::GetBackPointer(map.op_arrow().op_arrow().op_arrow()).base);
        if IsUndefined(next) {
            return;
        }
        let mut current = Cast_Map_Object_Tagged(next, SourceLocation::CurrentIfDebug());
        while Self::instance_descriptors(current.op_arrow()).base.base.op_eq_1_usize(descriptors.op_deref().base.base) {
            Tagged_Object::op_assign(&raw mut next, Self::GetBackPointer(current.op_arrow()).base);
            rt::check!(!IsUndefined(next), V8_Fatal, c"!IsUndefined(next)");
            Self::UpdateDescriptors(
                current.op_arrow(),
                new_descriptors.op_deref(),
                Self::NumberOfOwnDescriptors(current.op_arrow()),
            );
            current = Cast_Map_Object_Tagged(next, SourceLocation::CurrentIfDebug());
        }
    }

    // static
    pub unsafe fn GetObjectCreateMap(isolate: *mut Isolate, prototype: DirectHandle_JSPrototype) -> DirectHandle_Map {
        let mut map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            JSFunction::initial_map(
                Context::object_function(Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context)
                    .op_arrow(),
            ),
            isolate,
        );
        if Self::prototype(map.op_arrow().op_arrow().op_arrow()).base.base.op_eq_1_usize(prototype.op_deref().base.base)
        {
            return map;
        }
        if IsNull_Tagged_HeapObject(prototype.op_deref().base) {
            return DirectHandle_Map::new_Map(Isolate::slow_object_with_null_prototype_map(isolate));
        }
        if IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(prototype.op_deref().base) {
            let js_prototype = Cast_JSObject_79e8(prototype, SourceLocation::CurrentIfDebug());
            if !Self::is_prototype_map(
                HeapObject::map(&raw const (*js_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ) {
                JSObject::OptimizeAsPrototype(js_prototype, true);
            }
            if Self::BelongsToSameNativeContextAs(
                HeapObject::map(&raw const (*js_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                Isolate::context(isolate),
            ) {
                let info = Self::GetOrCreatePrototypeInfo_DirectHandle_JSReceiver(
                    DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(js_prototype),
                    isolate,
                );
                // TODO(verwaest): Use inobject slack tracking for this map.
                let mut map_obj = Tagged_HeapObject::new();
                if PrototypeInfo::ObjectCreateMap_Tagged_Context(
                    info.op_arrow().op_arrow().op_arrow(),
                    Isolate::context(isolate),
                )
                .base
                .GetHeapObjectIfWeak(&raw mut map_obj)
                {
                    map = direct_handle_Map(
                        Cast_Map_HeapObject_Tagged(map_obj, SourceLocation::CurrentIfDebug()),
                        isolate,
                    );
                } else {
                    map = DirectHandle_Map::new_Map(Self::CopyInitialMap(isolate, map));
                    Self::SetPrototype(isolate, map, prototype, true);
                    PrototypeInfo::SetObjectCreateMap(info, map, isolate);
                }
                return map;
            }
        }
        DirectHandle_Map::new_Map(Self::TransitionRootMapToPrototypeForNewObject(isolate, map, prototype))
    }

    // static
    pub unsafe fn GetDerivedMap(
        isolate: *mut Isolate,
        from: DirectHandle_Map,
        prototype: DirectHandle_JSReceiver,
    ) -> Handle_Map {
        if IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(prototype.op_deref().base) {
            let js_prototype = Cast_JSObject_JSReceiver_DirectHandle(prototype, SourceLocation::CurrentIfDebug());
            if !Self::is_prototype_map(
                HeapObject::map(&raw const (*js_prototype.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ) {
                JSObject::OptimizeAsPrototype(js_prototype, true);
            }
            let info = Self::GetOrCreatePrototypeInfo_DirectHandle_JSReceiver(
                DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(js_prototype),
                isolate,
            );
            let mut map_obj = Tagged_HeapObject::new();
            let mut map = Handle_Map::new();
            if PrototypeInfo::GetDerivedMap(info.op_arrow().op_arrow().op_arrow(), from)
                .base
                .GetHeapObjectIfWeak(&raw mut map_obj)
            {
                map = handle_Map(Cast_Map_HeapObject_Tagged(map_obj, SourceLocation::CurrentIfDebug()), isolate);
            } else {
                map = Self::CopyInitialMap(isolate, from);
                Self::set_new_target_is_base(map.op_arrow().op_arrow(), false);
                if Self::prototype(map.op_arrow().op_arrow()).base.base.op_ne_1_usize(prototype.op_deref().base.base) {
                    Self::SetPrototype(
                        isolate,
                        DirectHandle_Map::new_Map(map),
                        DirectHandle_JSPrototype::new_JSReceiver(prototype),
                        true,
                    );
                }
                PrototypeInfo::AddDerivedMap(info, DirectHandle_Map::new_Map(map), isolate);
            }
            return map;
        }
        if Self::prototype(from.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_eq_1_usize(prototype.op_deref().base.base)
        {
            return handle_Map(from.op_deref(), isolate);
        }
        // The TransitionToPrototype map will not have new_target_is_base reset. But
        // we don't need it to for proxies.
        Self::TransitionRootMapToPrototypeForNewObject(
            isolate,
            from,
            DirectHandle_JSPrototype::new_JSReceiver(prototype),
        )
    }
}

pub unsafe fn ContainsMap(maps: span_DirectHandle_Map, map: Tagged_Map) -> bool {
    for current in rt::values(maps.begin().__i_, maps.end().__i_) {
        if !current.is_null() && current.op_deref().base.base.op_eq_1_usize(map.base.base) {
            return true;
        }
    }
    false
}

pub unsafe fn HasElementsKind(maps: span_DirectHandle_Map, elements_kind: ElementsKind) -> bool {
    for current in rt::values(maps.begin().__i_, maps.end().__i_) {
        if !current.is_null() && Map::elements_kind(current.op_arrow().op_arrow().op_arrow()) == elements_kind {
            return true;
        }
    }
    false
}

impl Map {
    pub unsafe fn FindElementsKindTransitionedMap(
        this: *mut Self,
        isolate: *mut Isolate,
        candidates: span_DirectHandle_Map,
        cmode: ConcurrencyMode,
    ) -> Tagged_Map {
        if Self::IsDetached(this, isolate) {
            return Tagged_Map::new();
        }
        let kind = Self::elements_kind(this);
        let mut is_packed = IsFastPackedElementsKind(kind);
        let mut transition = Tagged_Map::new();
        if IsTransitionableFastElementsKind(kind) {
            // Check the state of the root map.
            let mut root_map = Self::FindRootMap(this);
            if !Self::EquivalentToForElementsKindTransition(this, root_map, cmode) {
                return Tagged_Map::new();
            }
            root_map = Self::LookupElementsTransitionMap(root_map.op_arrow(), isolate, kind, cmode);
            // Starting from the next existing elements kind transition try to
            // replay the property transitions that does not involve instance rewriting
            // (ElementsTransitionAndStoreStub does not support that).
            root_map = Self::ElementsTransitionMap(root_map.op_arrow(), isolate, cmode);
            while !root_map.base.is_null() && Self::has_fast_elements(root_map.op_arrow()) {
                'next: {
                    // If root_map's elements kind doesn't match any of the elements kind in
                    // the candidates there is no need to do any additional work.
                    if !HasElementsKind(candidates, Self::elements_kind(root_map.op_arrow())) {
                        break 'next;
                    }
                    let current = Self::TryReplayPropertyTransitions(
                        root_map.op_arrow(),
                        isolate,
                        Tagged_Map::new_Map_ptr(this),
                        cmode,
                    );
                    if current.base.is_null() {
                        break 'next;
                    }
                    if Self::InstancesNeedRewriting(this, current, cmode) {
                        break 'next;
                    }
                    let current_is_packed = IsFastPackedElementsKind(Self::elements_kind(current.op_arrow()));
                    if ContainsMap(candidates, current) && (is_packed || !current_is_packed) {
                        transition = current;
                        is_packed = is_packed && current_is_packed;
                    }
                }
                root_map = Self::ElementsTransitionMap(root_map.op_arrow(), isolate, cmode);
            }
        }
        transition
    }
}

pub unsafe fn FindClosestElementsTransition(
    isolate: *mut Isolate,
    map: Tagged_Map,
    to_kind: ElementsKind,
    cmode: ConcurrencyMode,
) -> Tagged_Map {
    let mut current_map = map;
    let mut kind = Map::elements_kind(map.op_arrow());
    while kind != to_kind {
        let next_map = Map::ElementsTransitionMap(current_map.op_arrow(), isolate, cmode);
        if next_map.base.is_null() {
            return current_map;
        }
        kind = Map::elements_kind(next_map.op_arrow());
        current_map = next_map;
    }
    current_map
}

impl Map {
    pub unsafe fn LookupElementsTransitionMap(
        this: *mut Self,
        isolate: *mut Isolate,
        to_kind: ElementsKind,
        cmode: ConcurrencyMode,
    ) -> Tagged_Map {
        let to_map = FindClosestElementsTransition(isolate, Tagged_Map::new_Map_ptr(this), to_kind, cmode);
        if Self::elements_kind(to_map.op_arrow()) == to_kind {
            return to_map;
        }
        Tagged_Map::new()
    }

    pub unsafe fn IsMapInArrayPrototypeChain(this: *const Self, isolate: *mut Isolate) -> bool {
        let type_ = Self::instance_type(this);
        if type_ == instance_types::JS_OBJECT_PROTOTYPE_TYPE {
            return true;
        }
        if type_ == instance_types::JS_ARRAY_TYPE {
            // Keep in sync with Isolate::IsInCreationContext.
            let metamap = HeapObject::map(this as *const HeapObject);
            // Filter out native-context independent objects.
            if metamap.base.base.op_eq_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).meta_map().base.base.base) {
                return false;
            }
            let native_context = Self::native_context(metamap.op_arrow());
            return op_eq_TaggedImpl_1_usize(
                HeapObject::map(
                    &raw const (*Context::initial_array_prototype(native_context.op_arrow() as *const Context)
                        .op_arrow())
                    .base
                    .base,
                )
                .base
                .base,
                this as *const HeapObject,
            );
        }
        false
    }

    pub unsafe fn TransitionElementsTo(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        to_kind: ElementsKind,
    ) -> DirectHandle_Map {
        let from_kind = Self::elements_kind(map.op_arrow().op_arrow().op_arrow());
        if from_kind == to_kind {
            return map;
        }
        let native_context =
            Tagged_Context::new_NativeContext(Context::native_context(Isolate::context(isolate).op_arrow()));
        if from_kind == FAST_SLOPPY_ARGUMENTS_ELEMENTS {
            if map
                .op_deref()
                .base
                .base
                .op_eq_1_usize(Context::fast_aliased_arguments_map(native_context.op_arrow()).base.base)
            {
                return direct_handle_Map(Context::slow_aliased_arguments_map(native_context.op_arrow()), isolate);
            }
        } else if from_kind == SLOW_SLOPPY_ARGUMENTS_ELEMENTS {
            if map
                .op_deref()
                .base
                .base
                .op_eq_1_usize(Context::slow_aliased_arguments_map(native_context.op_arrow()).base.base)
            {
                return direct_handle_Map(Context::fast_aliased_arguments_map(native_context.op_arrow()), isolate);
            }
        } else if IsFastElementsKind(from_kind) && IsFastElementsKind(to_kind) {
            // Reuse map transitions for JSArrays.
            if Context::GetInitialJSArrayMap(native_context.op_arrow(), from_kind)
                .base
                .base
                .op_eq_1_usize(map.op_deref().base.base)
            {
                let maybe_transitioned_map =
                    Context::GetNoCell(native_context.op_arrow(), Context::ArrayMapIndex(to_kind));
                if IsMap(maybe_transitioned_map) {
                    return direct_handle_Map(
                        Cast_Map_Object_Tagged(maybe_transitioned_map, SourceLocation::CurrentIfDebug()),
                        isolate,
                    );
                }
            }
        }
        let mut allow_store_transition = IsTransitionElementsKind(from_kind);
        // Only store fast element maps in ascending generality.
        if IsFastElementsKind(to_kind) {
            allow_store_transition = allow_store_transition
                && IsTransitionableFastElementsKind(from_kind)
                && IsMoreGeneralElementsKindTransition(from_kind, to_kind);
        }
        if !allow_store_transition {
            return DirectHandle_Map::new_Map(Self::CopyAsElementsKind(isolate, map, to_kind, OMIT_TRANSITION));
        }
        {
            rt::local!(t_1, MapUpdater);
            MapUpdater::ctor(t_1, isolate, map);
            MapUpdater::ReconfigureElementsKind(t_1, to_kind)
        }
    }
}

pub unsafe fn AddMissingElementsTransitions(
    isolate: *mut Isolate,
    map: Handle_Map,
    to_kind: ElementsKind,
) -> Handle_Map {
    let mut current_map = map;
    let mut kind = Map::elements_kind(map.op_arrow().op_arrow());
    let mut flag: TransitionFlag = 0;
    if Map::IsDetached(map.op_arrow().op_arrow(), isolate) {
        flag = OMIT_TRANSITION;
    } else {
        flag = INSERT_TRANSITION;
        if IsFastElementsKind(kind) {
            while kind != to_kind && !IsTerminalElementsKind(kind) {
                kind = GetNextTransitionElementsKind(kind);
                current_map = Map::CopyAsElementsKind(isolate, DirectHandle_Map::new_Map(current_map), kind, flag);
            }
        }
    }
    // In case we are exiting the fast elements kind system, just add the map in
    // the end.
    if kind != to_kind {
        current_map = Map::CopyAsElementsKind(isolate, DirectHandle_Map::new_Map(current_map), to_kind, flag);
    }
    current_map
}

impl Map {
    // static
    pub unsafe fn TryAsElementsKind(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        kind: ElementsKind,
        cmode: ConcurrencyMode,
    ) -> optional_Tagged_Map {
        let closest_map = FindClosestElementsTransition(isolate, map.op_deref(), kind, cmode);
        if Self::elements_kind(closest_map.op_arrow()) != kind {
            return optional_Tagged_Map::new();
        }
        optional_Tagged_Map::new_Tagged_Map_0(closest_map)
    }

    // static
    pub unsafe fn AsElementsKind(isolate: *mut Isolate, map: DirectHandle_Map, kind: ElementsKind) -> Handle_Map {
        let closest_map = Handle_Map::new_Tagged_Map_Isolate_ptr(
            FindClosestElementsTransition(isolate, map.op_deref(), kind, concurrency_mode::kSynchronous),
            isolate,
        );
        if Self::elements_kind(closest_map.op_arrow().op_arrow()) == kind {
            return closest_map;
        }
        AddMissingElementsTransitions(isolate, closest_map, kind)
    }

    pub unsafe fn NumberOfEnumerableProperties(this: *const Self) -> i32 {
        let mut result: i32 = 0;
        let descs = Self::instance_descriptors_AcquireLoadTag(this, kAcquireLoad);
        let mut range_1 = Self::IterateOwnDescriptors(this);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            if (DescriptorArray::GetDetails(descs.op_arrow(), i).attributes() as i32 & ONLY_ENUMERABLE as i32) == 0
                && !Object::FilterKey(
                    Tagged_Object::new_TaggedImpl_1_usize(DescriptorArray::GetKey(descs.op_arrow(), i).base.base),
                    ENUMERABLE_STRINGS,
                )
            {
                result = result.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        result
    }

    pub unsafe fn NextFreeFieldStorageLocation(this: *const Self) -> FieldStorageLocation {
        let number_of_own_descriptors = Self::NumberOfOwnDescriptors(this);
        let descs = Self::instance_descriptors_AcquireLoadTag(this, kAcquireLoad);
        // Search properties backwards to find the last field.
        let mut i: i32 = number_of_own_descriptors.wrapping_sub(1);
        while i >= 0 {
            let details = DescriptorArray::GetDetails(descs.op_arrow(), InternalIndex::new(i as usize));
            if details.location() == property_location::kField {
                return details
                    .storage_location()
                    .Next(Self::instance_size_in_words(this), details.field_width_in_words());
            }
            i = i.wrapping_sub(1);
        }
        // We didn't find a field, so this must be the first field in the object.
        FieldStorageLocation::First(Self::GetInObjectPropertiesStartInWords(this), Self::instance_size_in_words(this))
    }

    pub unsafe fn OnlyHasSimpleProperties(this: *const Self) -> bool {
        // Wrapped string elements aren't explicitly stored in the elements backing
        // store, but are loaded indirectly from the underlying string.
        !IsStringWrapperElementsKind(Self::elements_kind(this))
            && !IsSpecialReceiverMap(Tagged_Map::new_Map_ptr(this))
            && !Self::is_dictionary_map(this)
    }

    pub unsafe fn ShouldCheckForReadOnlyElementsInPrototypeChain(this: *mut Self, isolate: *mut Isolate) -> bool {
        // If this map has TypedArray elements kind, we won't look at the prototype
        // chain, so we can return early.
        if IsTypedArrayElementsKind(Self::elements_kind(this)) {
            return false;
        }
        let mut iter = PrototypeIterator::new(isolate, Tagged_Map::new_Map_ptr(this), PrototypeIterator::END_AT_NULL);
        while !PrototypeIterator::IsAtEnd(&raw const iter) {
            // Be conservative, don't look into any JSReceivers that may have custom
            // elements. For example, into JSProxies, String wrappers (which have have
            // non-configurable, non-writable elements), API objects, etc.
            if IsCustomElementsReceiverMap(HeapObject::map(
                PrototypeIterator::GetCurrent_JSPrototype(&raw const iter).base.op_arrow(),
            )) {
                return true;
            }
            let current = PrototypeIterator::GetCurrent_JSObject(&raw const iter);
            let elements_kind = JSObject::GetElementsKind(current.op_arrow());
            // If this prototype has TypedArray elements kind, we won't look any further
            // in the prototype chain, so we can return early.
            if IsTypedArrayElementsKind(elements_kind) {
                return false;
            }
            if IsFrozenElementsKind(elements_kind) {
                return true;
            }
            if IsDictionaryElementsKind(elements_kind)
                && NumberDictionary::requires_slow_elements(JSObject::element_dictionary(current.op_arrow()).op_arrow())
            {
                return true;
            }
            if IsSlowArgumentsElementsKind(elements_kind) {
                let elements = Cast_d283(JSObject::elements(current.op_arrow()), SourceLocation::CurrentIfDebug());
                let arguments = Tagged_Object::new_TaggedImpl_1_usize(
                    SloppyArgumentsElements::arguments(elements.op_arrow()).base.base,
                );
                if NumberDictionary::requires_slow_elements(
                    Cast_NumberDictionary_Object_Tagged(arguments, SourceLocation::CurrentIfDebug()).op_arrow(),
                ) {
                    return true;
                }
            }
            PrototypeIterator::Advance(&raw mut iter);
        }
        false
    }

    pub unsafe fn RawCopy(
        isolate: *mut Isolate,
        src_handle: DirectHandle_Map,
        instance_size: i32,
        inobject_properties: i32,
    ) -> Handle_Map {
        let map_size = Self::AllocatedSize(src_handle.op_arrow().op_arrow().op_arrow());
        let result = Factory::NewMap(
            Isolate::factory(isolate),
            DirectHandle_HeapObject::new_Map(src_handle),
            map_size,
            Self::instance_type(src_handle.op_arrow().op_arrow().op_arrow()),
            instance_size,
            TERMINAL_FAST_ELEMENTS_KIND,
            inobject_properties,
            allocation_type::kMap,
        );
        // We have to set the bitfields before any potential GCs could happen because
        // heap verification might fail otherwise.
        let src: Tagged_Map = src_handle.op_deref();
        let raw: Tagged_Map = result.op_deref();
        Self::set_constructor_or_back_pointer(
            raw.op_arrow(),
            Self::GetConstructorRaw(src.op_arrow()),
            UPDATE_WRITE_BARRIER,
        );
        Self::set_bit_field(raw.op_arrow(), Self::bit_field(src.op_arrow()));
        Self::set_bit_field2(raw.op_arrow(), Self::bit_field2(src.op_arrow()));
        let mut bits3: Map_Bits3 = Self::bit_field3(src.op_arrow())
            .with_owns_descriptors(true)
            .with_number_of_own_descriptors(0)
            .with_enum_length(kInvalidEnumCacheSentinel)
            .with_is_deprecated(false)
            .with_is_in_retained_map_list(false);
        if !bits3.is_dictionary_map() {
            bits3 = bits3.with_is_unstable(false);
        }
        // Same as bit_field comment above.
        Self::set_bit_field3(raw.op_arrow(), bits3);
        if (*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            let mut infos = Tagged_PrototypeSharedClosureInfo::new();
            if Self::TryGetPrototypeSharedClosureInfo(src_handle.op_arrow().op_arrow().op_arrow(), &raw mut infos) {
                Self::SetPrototypeSharedClosureInfo(raw.op_arrow(), infos);
            }
        }
        if Self::is_extended_map(raw.op_arrow()) {
            let src_addr: usize =
                HeapObject::address(src.op_arrow() as *const HeapObject).wrapping_add(Self::kSize as usize);
            let raw_addr: usize =
                HeapObject::address(raw.op_arrow() as *const HeapObject).wrapping_add(Self::kSize as usize);
            let mut count: i32 = map_size.wrapping_sub(Self::kSize) / kTaggedSize;
            // Copy bit_field_ex_ along with other raw bitfields and padding
            // (within one kTaggedSize), followed by other tagged fields.
            CopyTagged(raw_addr, src_addr, count as u32);
            count = count.wrapping_sub(1);
            if count != 0 {
                // Trigger write barrier for the remaining tagged fields.
                let slot = CompressedObjectSlot::new(raw_addr.wrapping_add(kTaggedSize as usize));
                WriteBarrier::ForRange_CompressedObjectSlot(
                    Isolate::heap(isolate),
                    raw.base,
                    slot,
                    slot.base.op_add(count as u32),
                );
            }
        }
        let prototype = DirectHandle_JSPrototype::new_Tagged_JSPrototype(
            Self::prototype(src_handle.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        Self::SetPrototype(isolate, DirectHandle_Map::new_Map(result), prototype, true);
        result
    }

    pub unsafe fn internal_Normalize_Isolate_ptr_DirectHandle_Map_InstanceType_Eleme_e465b(
        isolate: *mut Isolate,
        fast_map: DirectHandle_Map,
        new_instance_type: InstanceType,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle_JSPrototype,
        mode: PropertyNormalizationMode,
        mut use_cache: bool,
        reason: *const i8,
    ) -> Handle_Map {
        let meta_map = HeapObject::map(fast_map.op_arrow().op_arrow().op_arrow() as *const HeapObject);
        if Self::is_prototype_map(fast_map.op_arrow().op_arrow().op_arrow()) {
            use_cache = false;
        }
        if Self::instance_type(fast_map.op_arrow().op_arrow().op_arrow()) != new_instance_type {
            use_cache = false;
        }
        let mut cache = DirectHandle_NormalizedMapCache::new();
        if use_cache {
            let maybe_native_context = Self::native_context_or_null(meta_map.op_arrow());
            let normalized_map_cache = Context::normalized_map_cache(
                Cast_NativeContext_Object_Tagged(maybe_native_context, SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const Context,
            );
            use_cache = !IsUndefined(normalized_map_cache);
            if use_cache {
                cache =
                    Cast_9b86(direct_handle_Object(normalized_map_cache, isolate), SourceLocation::CurrentIfDebug());
            }
        }
        let mut new_map = Handle_Map::new();
        if use_cache
            && NormalizedMapCache::Get(
                cache.op_arrow().op_arrow().op_arrow(),
                isolate,
                fast_map,
                new_elements_kind,
                (if new_prototype.is_null() {
                    Self::prototype(fast_map.op_arrow().op_arrow().op_arrow())
                } else {
                    new_prototype.op_deref()
                })
                .base,
                mode,
            )
            .ToHandle_Map(&raw mut new_map)
        {
            if (*v8_flags.p()).log_maps.to_bool() {
                if (*v8_flags.p()).log.to_bool() {
                    V8FileLogger::MapEvent(
                        Isolate::v8_file_logger(isolate),
                        c"NormalizeCached".as_ptr(),
                        fast_map,
                        DirectHandle_Map::new_Map(new_map),
                        reason,
                        DirectHandle_HeapObject::new(),
                    );
                }
            }
        } else {
            new_map = Self::CopyNormalized(isolate, fast_map, mode);
            Self::set_instance_type(new_map.op_arrow().op_arrow(), new_instance_type);
            Self::set_elements_kind(new_map.op_arrow().op_arrow(), new_elements_kind);
            if !new_prototype.is_null() {
                Self::SetPrototype(isolate, DirectHandle_Map::new_Map(new_map), new_prototype, true);
            }
            if use_cache {
                NormalizedMapCache::Set(
                    cache.op_arrow().op_arrow().op_arrow(),
                    isolate,
                    fast_map,
                    DirectHandle_Map::new_Map(new_map),
                );
            }
            if (*v8_flags.p()).log_maps.to_bool() {
                if (*v8_flags.p()).log.to_bool() {
                    V8FileLogger::MapEvent(
                        Isolate::v8_file_logger(isolate),
                        c"Normalize".as_ptr(),
                        fast_map,
                        DirectHandle_Map::new_Map(new_map),
                        reason,
                        DirectHandle_HeapObject::new(),
                    );
                }
            }
        }
        Self::NotifyLeafMapLayoutChange(fast_map.op_arrow().op_arrow().op_arrow(), isolate);
        new_map
    }

    pub unsafe fn CopyNormalized(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        mode: PropertyNormalizationMode,
    ) -> Handle_Map {
        let mut new_instance_size = Self::instance_size(map.op_arrow().op_arrow().op_arrow());
        if mode == CLEAR_INOBJECT_PROPERTIES {
            new_instance_size = new_instance_size.wrapping_sub(
                Self::GetInObjectProperties(map.op_arrow().op_arrow().op_arrow()).wrapping_mul(kTaggedSize),
            );
        }
        let result = Self::RawCopy(
            isolate,
            map,
            new_instance_size,
            if mode == CLEAR_INOBJECT_PROPERTIES {
                0
            } else {
                Self::GetInObjectProperties(map.op_arrow().op_arrow().op_arrow())
            },
        );
        let raw: Tagged_Map = result.op_deref();
        // Clear the unused_property_fields explicitly as this field should not
        // be accessed for normalized maps.
        Self::SetInObjectUnusedPropertyFields(raw.op_arrow(), 0);
        Self::set_is_dictionary_map(raw.op_arrow(), true);
        Self::set_is_migration_target(raw.op_arrow(), false);
        Self::set_may_have_interesting_properties(raw.op_arrow(), true);
        Self::set_construction_counter(raw.op_arrow(), Self::kNoSlackTracking);
        result
    }

    // static
    pub unsafe fn TransitionToImmutableProto(isolate: *mut Isolate, map: DirectHandle_Map) -> DirectHandle_Map {
        let new_map =
            DirectHandle_Map::new_Map(Self::Copy_(isolate, map, c"ImmutablePrototype".as_ptr(), SPECIAL_TRANSITION));
        Self::set_is_immutable_proto(new_map.op_arrow().op_arrow().op_arrow(), true);
        new_map
    }

    // static
    pub unsafe fn CopyInitialMapNormalized(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        mode: PropertyNormalizationMode,
    ) -> DirectHandle_Map {
        DirectHandle_Map::new_Map(Self::CopyNormalized(isolate, map, mode))
    }

    // static
    pub unsafe fn CopyInitialMap_i32(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        instance_size: i32,
        inobject_properties: i32,
        unused_property_fields: i32,
    ) -> Handle_Map {
        let result = Self::RawCopy(isolate, map, instance_size, inobject_properties);
        // Please note instance_type and instance_size are set when allocated.
        Self::SetInObjectUnusedPropertyFields(result.op_arrow().op_arrow(), unused_property_fields);
        let number_of_own_descriptors = Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        if number_of_own_descriptors > 0 {
            // The copy will use the same descriptors array without ownership.
            let descriptors = Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow());
            Self::set_owns_descriptors(result.op_arrow().op_arrow(), false);
            Self::UpdateDescriptors(result.op_arrow().op_arrow(), descriptors, number_of_own_descriptors);
        }
        result
    }

    pub unsafe fn CopyDropDescriptors(isolate: *mut Isolate, map: DirectHandle_Map) -> Handle_Map {
        let result = Self::RawCopy(
            isolate,
            map,
            Self::instance_size(map.op_arrow().op_arrow().op_arrow()),
            if IsJSObjectMap(map.op_deref()) {
                Self::GetInObjectProperties(map.op_arrow().op_arrow().op_arrow())
            } else {
                0
            },
        );
        // Please note instance_type and instance_size are set when allocated.
        if IsJSObjectMap(map.op_deref()) {
            Self::CopyUnusedPropertyFields(result.op_arrow().op_arrow(), map.op_deref());
        }
        Self::NotifyLeafMapLayoutChange(map.op_arrow().op_arrow().op_arrow(), isolate);
        result
    }

    pub unsafe fn ShareDescriptor(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        mut descriptors: DirectHandle_DescriptorArray,
        descriptor: *mut Descriptor,
    ) -> Handle_Map {
        let result = Self::CopyDropDescriptors(isolate, map);
        let name = Descriptor::GetKey(descriptor);
        // Properly mark the {result} if the {name} is an "interesting symbol".
        if Name::IsInteresting(name.op_arrow().op_arrow().op_arrow(), isolate) {
            Self::set_may_have_interesting_properties(result.op_arrow().op_arrow(), true);
        }
        // Ensure there's space for the new descriptor in the shared descriptor array.
        if DescriptorArray::number_of_slack_descriptors(descriptors.op_arrow().op_arrow().op_arrow()) == 0 {
            let old_size = DescriptorArray::number_of_descriptors(descriptors.op_arrow().op_arrow().op_arrow()) as i32;
            if old_size == 0 {
                descriptors = DirectHandle_DescriptorArray::new_DescriptorArray(DescriptorArray::Allocate_Isolate(
                    isolate,
                    0,
                    1,
                    allocation_type::kYoung,
                ));
            } else {
                let slack = Self::SlackForArraySize(old_size, kMaxNumberOfDescriptors);
                Self::EnsureDescriptorSlack(isolate, map, slack);
                descriptors = direct_handle_DescriptorArray(
                    Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
            }
        }
        DescriptorArray::Append(descriptors.op_arrow().op_arrow().op_arrow(), descriptor);
        Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        // Account for the field before publishing the transition.
        if Descriptor::GetDetails(descriptor).location() == property_location::kField {
            Self::AccountAddedPropertyField(result.op_arrow().op_arrow());
        }
        Self::ConnectTransition(
            isolate,
            map,
            DirectHandle_Map::new_Map(result),
            name,
            SIMPLE_PROPERTY_TRANSITION,
            false,
        );
        result
    }

    pub unsafe fn ConnectTransition(
        isolate: *mut Isolate,
        parent: DirectHandle_Map,
        child: DirectHandle_Map,
        name: DirectHandle_Name,
        transition_kind: TransitionKindFlag,
        force_connect: bool,
    ) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        if !IsUndefined_Tagged_HeapObject(Self::GetBackPointer(parent.op_arrow().op_arrow().op_arrow())) {
            Self::set_owns_descriptors(parent.op_arrow().op_arrow().op_arrow(), false);
        } else if !Self::IsDetached(parent.op_arrow().op_arrow().op_arrow(), isolate) {
        }
        if Self::IsDetached(parent.op_arrow().op_arrow().op_arrow(), isolate) && !force_connect {
            if (*v8_flags.p()).log_maps.to_bool() {
                if (*v8_flags.p()).log.to_bool() {
                    V8FileLogger::MapEvent(
                        Isolate::v8_file_logger(isolate),
                        c"Transition".as_ptr(),
                        parent,
                        child,
                        c"prototype".as_ptr(),
                        DirectHandle_HeapObject::new_Name(name),
                    );
                }
            }
        } else {
            TransitionsAccessor::Insert(isolate, parent, name, child, transition_kind);
            if (*v8_flags.p()).log_maps.to_bool() {
                if (*v8_flags.p()).log.to_bool() {
                    V8FileLogger::MapEvent(
                        Isolate::v8_file_logger(isolate),
                        c"Transition".as_ptr(),
                        parent,
                        child,
                        rt::EMPTY.as_ptr(),
                        DirectHandle_HeapObject::new_Name(name),
                    );
                }
            }
        }
    }

    pub unsafe fn CopyReplaceDescriptors(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptors: DirectHandle_DescriptorArray,
        flag: TransitionFlag,
        maybe_name: MaybeDirectHandle_Name,
        reason: *const i8,
        transition_kind: TransitionKindFlag,
    ) -> Handle_Map {
        rt::check!(flag != INSERT_TRANSITION || (transition_kind == PROPERTY_TRANSITION || transition_kind == SIMPLE_PROPERTY_TRANSITION), V8_Fatal, c"flag == INSERT_TRANSITION implies transition_kind == PROPERTY_TRANSITION || transition_kind == SIMPLE_PROPERTY_TRANSITION");
        Self::internal_CopyReplaceDescriptors_Lambda_Isolate_ptr_DirectHandle_Map_DirectHandle_Descr_3add9(
            isolate,
            map,
            descriptors,
            flag,
            &Map_CopyReplaceDescriptors_Lambda { _empty: 0 },
            maybe_name,
            reason,
            transition_kind,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_CopyReplaceDescriptors_Lambda {
    pub _empty: u8,
}

impl Map {
    pub unsafe fn internal_CopyReplaceDescriptors_Lambda_Isolate_ptr_DirectHandle_Map_DirectHandle_Descr_3add9(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptors: DirectHandle_DescriptorArray,
        flag: TransitionFlag,
        InitMap: *const Map_CopyReplaceDescriptors_Lambda,
        maybe_name: MaybeDirectHandle_Name,
        reason: *const i8,
        transition_kind: TransitionKindFlag,
    ) -> Handle_Map {
        let result = Self::CopyDropDescriptors(isolate, map);
        let mut is_connected: bool = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = DirectHandle_Name::new();
        if maybe_name.ToHandle_Name(&raw mut name)
            && Name::IsInteresting(name.op_arrow().op_arrow().op_arrow(), isolate)
        {
            Self::set_may_have_interesting_properties(result.op_arrow().op_arrow(), true);
        }
        let mut insert_transition: bool = false;
        if Self::is_prototype_map(map.op_arrow().op_arrow().op_arrow()) {
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        } else if flag == INSERT_TRANSITION && TransitionsAccessor::CanHaveMoreTransitions(isolate, map) {
            insert_transition = true;
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
            is_connected = true;
        } else if transition_kind == PROTOTYPE_TRANSITION || Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) {
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        } else {
            DescriptorArray::GeneralizeAllFields(descriptors.op_arrow().op_arrow().op_arrow());
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        }
        if insert_transition {
            Self::ConnectTransition(isolate, map, DirectHandle_Map::new_Map(result), name, transition_kind, false);
        }
        if (*v8_flags.p()).log_maps.to_bool() && !is_connected {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(isolate),
                    c"ReplaceDescriptors".as_ptr(),
                    map,
                    DirectHandle_Map::new_Map(result),
                    reason,
                    if maybe_name.is_null() {
                        DirectHandle_HeapObject::new()
                    } else {
                        DirectHandle_HeapObject::new_Name(name)
                    },
                );
            }
        }
        result
    }

    pub unsafe fn internal_CopyReplaceDescriptors_Lambda_Isolate_ptr_DirectHandle_Map_DirectHandle_Descr_de611(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptors: DirectHandle_DescriptorArray,
        flag: TransitionFlag,
        InitMap: *const Map_CopyForPreventExtensions_Lambda,
        maybe_name: MaybeDirectHandle_Name,
        reason: *const i8,
        transition_kind: TransitionKindFlag,
    ) -> Handle_Map {
        let result = Self::CopyDropDescriptors(isolate, map);
        let mut is_connected: bool = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = DirectHandle_Name::new();
        if maybe_name.ToHandle_Name(&raw mut name)
            && Name::IsInteresting(name.op_arrow().op_arrow().op_arrow(), isolate)
        {
            Self::set_may_have_interesting_properties(result.op_arrow().op_arrow(), true);
        }
        let mut insert_transition: bool = false;
        if Self::is_prototype_map(map.op_arrow().op_arrow().op_arrow()) {
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        } else if flag == INSERT_TRANSITION && TransitionsAccessor::CanHaveMoreTransitions(isolate, map) {
            insert_transition = true;
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
            is_connected = true;
        } else if transition_kind == PROTOTYPE_TRANSITION || Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) {
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        } else {
            DescriptorArray::GeneralizeAllFields(descriptors.op_arrow().op_arrow().op_arrow());
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        }
        Map_CopyForPreventExtensions_Lambda::call(InitMap, result);
        if insert_transition {
            Self::ConnectTransition(isolate, map, DirectHandle_Map::new_Map(result), name, transition_kind, false);
        }
        if (*v8_flags.p()).log_maps.to_bool() && !is_connected {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(isolate),
                    c"ReplaceDescriptors".as_ptr(),
                    map,
                    DirectHandle_Map::new_Map(result),
                    reason,
                    if maybe_name.is_null() {
                        DirectHandle_HeapObject::new()
                    } else {
                        DirectHandle_HeapObject::new_Name(name)
                    },
                );
            }
        }
        result
    }

    pub unsafe fn internal_CopyReplaceDescriptors_Lambda_Isolate_ptr_DirectHandle_Map_DirectHandle_Descr_e766d(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptors: DirectHandle_DescriptorArray,
        flag: TransitionFlag,
        InitMap: *const Map_CopyAddDescriptor_Lambda,
        maybe_name: MaybeDirectHandle_Name,
        reason: *const i8,
        transition_kind: TransitionKindFlag,
    ) -> Handle_Map {
        let result = Self::CopyDropDescriptors(isolate, map);
        let mut is_connected: bool = false;
        // Properly mark the {result} if the {name} is an "interesting symbol".
        let mut name = DirectHandle_Name::new();
        if maybe_name.ToHandle_Name(&raw mut name)
            && Name::IsInteresting(name.op_arrow().op_arrow().op_arrow(), isolate)
        {
            Self::set_may_have_interesting_properties(result.op_arrow().op_arrow(), true);
        }
        let mut insert_transition: bool = false;
        if Self::is_prototype_map(map.op_arrow().op_arrow().op_arrow()) {
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        } else if flag == INSERT_TRANSITION && TransitionsAccessor::CanHaveMoreTransitions(isolate, map) {
            insert_transition = true;
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
            is_connected = true;
        } else if transition_kind == PROTOTYPE_TRANSITION || Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) {
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        } else {
            DescriptorArray::GeneralizeAllFields(descriptors.op_arrow().op_arrow().op_arrow());
            Self::InitializeDescriptors(result.op_arrow().op_arrow(), descriptors.op_deref());
        }
        Map_CopyAddDescriptor_Lambda::call(InitMap, DirectHandle_Map::new_Map(result));
        if insert_transition {
            Self::ConnectTransition(isolate, map, DirectHandle_Map::new_Map(result), name, transition_kind, false);
        }
        if (*v8_flags.p()).log_maps.to_bool() && !is_connected {
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::MapEvent(
                    Isolate::v8_file_logger(isolate),
                    c"ReplaceDescriptors".as_ptr(),
                    map,
                    DirectHandle_Map::new_Map(result),
                    reason,
                    if maybe_name.is_null() {
                        DirectHandle_HeapObject::new()
                    } else {
                        DirectHandle_HeapObject::new_Name(name)
                    },
                );
            }
        }
        result
    }

    // Creates transition tree starting from |split_map| and adding all descriptors
    // starting from descriptor with index |split_map|.NumberOfOwnDescriptors().
    // The way how it is done is tricky because of GC and special descriptors
    // marking logic.
    pub unsafe fn AddMissingTransitions(
        isolate: *mut Isolate,
        split_map: DirectHandle_Map,
        descriptors: DirectHandle_DescriptorArray,
    ) -> Handle_Map {
        let split_nof = Self::NumberOfOwnDescriptors(split_map.op_arrow().op_arrow().op_arrow());
        let nof_descriptors =
            DescriptorArray::number_of_descriptors(descriptors.op_arrow().op_arrow().op_arrow()) as i32;
        let _cmp = CmpLTImpl_i32_i32(split_nof, nof_descriptors);
        rt::check!(_cmp, V8_Fatal, c"split_nof < nof_descriptors");
        // Start with creating last map which will own full descriptors array.
        // This is necessary to guarantee that GC will mark the whole descriptor
        // array if any of the allocations happening below fail.
        // Number of unused properties is temporarily incorrect and the layout
        // descriptor could unnecessarily be in slow mode but we will fix after
        // all the other intermediate maps are created.
        // Also the last map might have interesting symbols, we temporarily set
        // the flag and clear it right before the descriptors are installed. This
        // makes heap verification happy and ensures the flag ends up accurate.
        let last_map = Self::CopyDropDescriptors(isolate, split_map);
        Self::SetInObjectUnusedPropertyFields(last_map.op_arrow().op_arrow(), 0);
        Self::InitializeDescriptors(last_map.op_arrow().op_arrow(), descriptors.op_deref());
        Self::set_may_have_interesting_properties(last_map.op_arrow().op_arrow(), true);
        // During creation of intermediate maps we violate descriptors sharing
        // invariant since the last map is not yet connected to the transition tree
        // we create here. But it is safe because GC never trims map's descriptors
        // if there are no dead transitions from that map and this is exactly the
        // case for all the intermediate maps we create here.
        let mut map = split_map;
        let mut range_1 = InternalIndex_Range::new_usize(split_nof as usize, nof_descriptors.wrapping_sub(1) as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let new_map = DirectHandle_Map::new_Map(Self::CopyDropDescriptors(isolate, map));
            // Force connection of these maps to prevent split_map being a root map to
            // be treated as detached.
            Self::InstallDescriptors(isolate, map, new_map, i, descriptors, true);
            map = new_map;
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::NotifyLeafMapLayoutChange(map.op_arrow().op_arrow().op_arrow(), isolate);
        Self::set_may_have_interesting_properties(last_map.op_arrow().op_arrow(), false);
        Self::InstallDescriptors(
            isolate,
            map,
            DirectHandle_Map::new_Map(last_map),
            InternalIndex::new(nof_descriptors.wrapping_sub(1) as usize),
            descriptors,
            false,
        );
        last_map
    }

    // Since this method is used to rewrite an existing transition tree, it can
    // always insert transitions without checking.
    pub unsafe fn InstallDescriptors(
        isolate: *mut Isolate,
        parent: DirectHandle_Map,
        child: DirectHandle_Map,
        new_descriptor: InternalIndex,
        descriptors: DirectHandle_DescriptorArray,
        force_connect: bool,
    ) {
        Self::SetInstanceDescriptors(
            child.op_arrow().op_arrow().op_arrow(),
            descriptors.op_deref(),
            new_descriptor.as_int().wrapping_add(1),
            UPDATE_WRITE_BARRIER,
        );
        Self::CopyUnusedPropertyFields(child.op_arrow().op_arrow().op_arrow(), parent.op_deref());
        let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), new_descriptor);
        if details.location() == property_location::kField {
            Self::AccountAddedPropertyField(child.op_arrow().op_arrow().op_arrow());
        }
        let name = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
            DescriptorArray::GetKey(descriptors.op_arrow().op_arrow().op_arrow(), new_descriptor),
            isolate,
        );
        if Self::may_have_interesting_properties(parent.op_arrow().op_arrow().op_arrow())
            || Name::IsInteresting(name.op_arrow().op_arrow().op_arrow(), isolate)
        {
            Self::set_may_have_interesting_properties(child.op_arrow().op_arrow().op_arrow(), true);
        }
        Self::ConnectTransition(isolate, parent, child, name, SIMPLE_PROPERTY_TRANSITION, force_connect);
    }

    // static
    pub unsafe fn AsDetachedTypedArray(isolate: *mut Isolate, map: DirectHandle_Map) -> Handle_Map {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let mut new_map = Handle_Map::new();
        if !TransitionsAccessor::SearchSpecial_Isolate_ptr(
            isolate,
            map,
            Tagged_Symbol::new_ReadOnly_Symbol(roots.detached_symbol()),
        )
        .ToHandle_Map(&raw mut new_map)
        {
            new_map = Self::Copy_(isolate, map, c"detached TypedArray".as_ptr(), SPECIAL_TRANSITION);
            Self::set_instance_type(new_map.op_arrow().op_arrow(), instance_types::JS_DETACHED_TYPED_ARRAY_TYPE);
            if TransitionsAccessor::CanHaveMoreTransitions(isolate, map) {
                let name = DirectHandle_Name::new_Symbol(FactoryBase_Factory::detached_symbol(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
                Self::ConnectTransition(
                    isolate,
                    map,
                    DirectHandle_Map::new_Map(new_map),
                    name,
                    SPECIAL_TRANSITION,
                    false,
                );
            }
            Self::NotifyLeafMapLayoutChange(map.op_arrow().op_arrow().op_arrow(), isolate);
        }
        new_map
    }

    pub unsafe fn CopyAsElementsKind(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        kind: ElementsKind,
        flag: TransitionFlag,
    ) -> Handle_Map {
        let mut maybe_elements_transition_map = Tagged_Map::new();
        if flag == INSERT_TRANSITION {
            maybe_elements_transition_map = Self::ElementsTransitionMap(
                map.op_arrow().op_arrow().op_arrow(),
                isolate,
                concurrency_mode::kSynchronous,
            );
        }
        let insert_transition: bool = flag == INSERT_TRANSITION
            && TransitionsAccessor::CanHaveMoreTransitions(isolate, map)
            && maybe_elements_transition_map.base.is_null();
        if insert_transition {
            let new_map = Self::CopyForElementsTransition(isolate, map);
            Self::set_elements_kind(new_map.op_arrow().op_arrow(), kind);
            let name = DirectHandle_Name::new_Symbol(FactoryBase_Factory::elements_transition_symbol(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
            Self::ConnectTransition(isolate, map, DirectHandle_Map::new_Map(new_map), name, SPECIAL_TRANSITION, false);
            return new_map;
        }
        // Create a new free-floating map only if we are not allowed to store it.
        let new_map = Self::Copy_(isolate, map, c"CopyAsElementsKind".as_ptr(), SPECIAL_TRANSITION);
        Self::set_elements_kind(new_map.op_arrow().op_arrow(), kind);
        new_map
    }

    pub unsafe fn CopyForElementsTransition(isolate: *mut Isolate, map: DirectHandle_Map) -> Handle_Map {
        let new_map = Self::CopyDropDescriptors(isolate, map);
        if Self::owns_descriptors(map.op_arrow().op_arrow().op_arrow()) {
            // In case the map owned its own descriptors, share the descriptors and
            // transfer ownership to the new map.
            // The properties did not change, so reuse descriptors.
            Self::set_owns_descriptors(map.op_arrow().op_arrow().op_arrow(), false);
            Self::InitializeDescriptors(
                new_map.op_arrow().op_arrow(),
                Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
            );
        } else {
            // In case the map did not own its own descriptors, a split is forced by
            // copying the map; creating a new descriptor array cell.
            let descriptors = DirectHandle_DescriptorArray::new(
                Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let number_of_own_descriptors = Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
            let new_descriptors = DescriptorArray::CopyUpTo(isolate, descriptors, number_of_own_descriptors, 0, false);
            Self::InitializeDescriptors(new_map.op_arrow().op_arrow(), new_descriptors.op_deref());
        }
        new_map
    }

    pub unsafe fn CopyForPrototypeTransition(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        prototype: DirectHandle_JSPrototype,
    ) -> Handle_Map {
        // For simplicity we always copy descriptors although it would be possible to
        // share them in some situations.
        let new_map = Self::Copy_(isolate, map, c"TransitionToPrototype".as_ptr(), PROTOTYPE_TRANSITION);
        Self::SetPrototype(isolate, DirectHandle_Map::new_Map(new_map), prototype, true);
        new_map
    }

    pub unsafe fn Copy_(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        reason: *const i8,
        kind: TransitionKindFlag,
    ) -> Handle_Map {
        let descriptors = DirectHandle_DescriptorArray::new(
            Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let number_of_own_descriptors = Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        let new_descriptors = DescriptorArray::CopyUpTo(isolate, descriptors, number_of_own_descriptors, 0, false);
        let res = Self::CopyReplaceDescriptors(
            isolate,
            map,
            new_descriptors,
            OMIT_TRANSITION,
            MaybeDirectHandle_Name::new(),
            reason,
            kind,
        );
        res
    }

    pub unsafe fn Create(isolate: *mut Isolate, mut inobject_properties: i32) -> Handle_Map {
        let copy_handle = Self::Copy_(
            isolate,
            direct_handle_Map(
                JSFunction::initial_map(Isolate::object_function(isolate).op_arrow().op_arrow()),
                isolate,
            ),
            c"MapCreate".as_ptr(),
            SPECIAL_TRANSITION,
        );
        let copy: Tagged_Map = copy_handle.op_deref();
        // Check that we do not overflow the instance size when adding the extra
        // inobject properties. If the instance size overflows, we allocate as many
        // properties as we can as inobject properties.
        if inobject_properties > JSObject::kMaxInObjectProperties {
            inobject_properties = JSObject::kMaxInObjectProperties;
        }
        let new_instance_size: i32 = JSObject::kHeaderSize.wrapping_add(kTaggedSize.wrapping_mul(inobject_properties));
        // Adjust the map with the extra inobject properties.
        Self::set_instance_size(copy.op_arrow(), new_instance_size);
        Self::SetInObjectPropertiesStartInWords_i32(copy.op_arrow(), JSObject::kHeaderSize / kTaggedSize);
        Self::SetInObjectUnusedPropertyFields(copy.op_arrow(), inobject_properties);
        Self::set_visitor_id(copy.op_arrow(), Self::GetVisitorId(copy));
        copy_handle
    }

    pub unsafe fn CopyForPreventExtensions(
        isolate: *mut Isolate,
        mut map: DirectHandle_Map,
        mut attrs_to_add: PropertyAttributes,
        transition_marker: DirectHandle_Symbol,
        reason: *const i8,
        mut old_map_is_dictionary_elements_kind: bool,
    ) -> Handle_Map {
        let num_descriptors = Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        let new_desc = DescriptorArray::CopyUpToAddAttributes(
            isolate,
            direct_handle_DescriptorArray(Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow()), isolate),
            num_descriptors,
            attrs_to_add,
            0,
            false,
        );
        let InitMap = Map_CopyForPreventExtensions_Lambda {
            map: &raw mut map,
            old_map_is_dictionary_elements_kind: &raw mut old_map_is_dictionary_elements_kind,
            attrs_to_add: &raw mut attrs_to_add,
        };
        // Do not track transitions during bootstrapping.
        let flag: TransitionFlag =
            if Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) { OMIT_TRANSITION } else { INSERT_TRANSITION };
        Self::internal_CopyReplaceDescriptors_Lambda_Isolate_ptr_DirectHandle_Map_DirectHandle_Descr_de611(
            isolate,
            map,
            new_desc,
            flag,
            &raw const InitMap,
            MaybeDirectHandle_Name::new_Symbol(transition_marker),
            reason,
            SPECIAL_TRANSITION,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_CopyForPreventExtensions_Lambda {
    pub map: *mut DirectHandle_Map,
    pub old_map_is_dictionary_elements_kind: *mut bool,
    pub attrs_to_add: *mut PropertyAttributes,
}

impl Map_CopyForPreventExtensions_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, new_map: Handle_Map) {
        Map::set_is_extensible(new_map.op_arrow().op_arrow(), false);
        if !IsTypedArrayOrRabGsabTypedArrayElementsKind(Map::elements_kind(
            (*(*this).map).op_arrow().op_arrow().op_arrow(),
        )) {
            let mut new_kind: ElementsKind =
                if IsStringWrapperElementsKind(Map::elements_kind((*(*this).map).op_arrow().op_arrow().op_arrow())) {
                    SLOW_STRING_WRAPPER_ELEMENTS
                } else {
                    DICTIONARY_ELEMENTS
                };
            if !*(*this).old_map_is_dictionary_elements_kind {
                match Map::elements_kind((*(*this).map).op_arrow().op_arrow().op_arrow()) {
                    PACKED_ELEMENTS => {
                        if *(*this).attrs_to_add == SEALED {
                            new_kind = PACKED_SEALED_ELEMENTS;
                        } else if *(*this).attrs_to_add == FROZEN {
                            new_kind = PACKED_FROZEN_ELEMENTS;
                        } else {
                            new_kind = PACKED_NONEXTENSIBLE_ELEMENTS;
                        }
                    }
                    PACKED_NONEXTENSIBLE_ELEMENTS => {
                        if *(*this).attrs_to_add == SEALED {
                            new_kind = PACKED_SEALED_ELEMENTS;
                        } else if *(*this).attrs_to_add == FROZEN {
                            new_kind = PACKED_FROZEN_ELEMENTS;
                        }
                    }
                    PACKED_SEALED_ELEMENTS => {
                        if *(*this).attrs_to_add == FROZEN {
                            new_kind = PACKED_FROZEN_ELEMENTS;
                        }
                    }
                    HOLEY_ELEMENTS => {
                        if *(*this).attrs_to_add == SEALED {
                            new_kind = HOLEY_SEALED_ELEMENTS;
                        } else if *(*this).attrs_to_add == FROZEN {
                            new_kind = HOLEY_FROZEN_ELEMENTS;
                        } else {
                            new_kind = HOLEY_NONEXTENSIBLE_ELEMENTS;
                        }
                    }
                    HOLEY_NONEXTENSIBLE_ELEMENTS => {
                        if *(*this).attrs_to_add == SEALED {
                            new_kind = HOLEY_SEALED_ELEMENTS;
                        } else if *(*this).attrs_to_add == FROZEN {
                            new_kind = HOLEY_FROZEN_ELEMENTS;
                        }
                    }
                    HOLEY_SEALED_ELEMENTS => {
                        if *(*this).attrs_to_add == FROZEN {
                            new_kind = HOLEY_FROZEN_ELEMENTS;
                        }
                    }
                    _ => {}
                }
            }
            Map::set_elements_kind(new_map.op_arrow().op_arrow(), new_kind);
        }
    }
}

pub unsafe fn CanHoldValue(
    descriptors: Tagged_DescriptorArray,
    descriptor: InternalIndex,
    constness: PropertyConstness,
    value: Tagged_Object,
) -> bool {
    let details = DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor);
    if details.location() == property_location::kField {
        if details.kind() == property_kind::kData {
            if !IsGeneralizableTo_PropertyConstness(constness, details.constness()) {
                return false;
            }
            if IsUninitializedHole(value) {
                return true;
            }
            Object::FitsRepresentation(value, details.representation(), true)
                && FieldType::NowContains(DescriptorArray::GetFieldType(descriptors.op_arrow(), descriptor), value)
        } else {
            false
        }
    } else {
        false
    }
}

pub unsafe fn UpdateDescriptorForValue(
    isolate: *mut Isolate,
    map: DirectHandle_Map,
    descriptor: InternalIndex,
    constness: PropertyConstness,
    value: DirectHandle_Object,
) -> DirectHandle_Map {
    if CanHoldValue(
        Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
        descriptor,
        constness,
        value.op_deref(),
    ) {
        return map;
    }
    let attributes: PropertyAttributes = DescriptorArray::GetDetails(
        Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
        descriptor,
    )
    .attributes();
    let representation = Object::OptimalRepresentation(value.op_deref());
    let type_ = Object::OptimalType(value.op_deref(), isolate, representation);
    rt::local!(mu, MapUpdater);
    MapUpdater::ctor(mu, isolate, map);
    DirectHandle_Map::new_Map(MapUpdater::ReconfigureToDataField(
        mu,
        descriptor,
        attributes,
        constness,
        representation,
        type_,
    ))
}

impl Map {
    // static
    pub unsafe fn PrepareForDataProperty(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptor: InternalIndex,
        constness: PropertyConstness,
        value: DirectHandle_Object,
    ) -> DirectHandle_Map {
        UpdateDescriptorForValue(isolate, map, descriptor, constness, value)
    }

    pub unsafe fn TransitionToDataProperty(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        store_origin: StoreOrigin,
    ) -> DirectHandle_Map {
        rt::check!(!Self::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        let maybe_transition = TransitionsAccessor::SearchTransition_Isolate_ptr(
            isolate,
            map,
            name.op_deref(),
            property_kind::kData,
            attributes,
        );
        let mut transition = Handle_Map::new();
        if maybe_transition.ToHandle_Map(&raw mut transition) {
            let descriptor = Self::LastAdded(transition.op_arrow().op_arrow());
            return UpdateDescriptorForValue(
                isolate,
                DirectHandle_Map::new_Map(transition),
                descriptor,
                constness,
                value,
            );
        }
        // Do not track transitions during bootstrapping.
        let flag: TransitionFlag =
            if Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) { OMIT_TRANSITION } else { INSERT_TRANSITION };
        let mut maybe_map = MaybeDirectHandle_Map::new();
        if !Self::TooManyFastProperties(map.op_arrow().op_arrow().op_arrow(), store_origin) {
            let representation = Object::OptimalRepresentation(value.op_deref());
            let type_ = Object::OptimalType(value.op_deref(), isolate, representation);
            maybe_map = MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(Self::CopyWithField(
                isolate,
                map,
                name,
                type_,
                attributes,
                constness,
                representation,
                flag,
            ));
        }
        let mut result = DirectHandle_Map::new();
        if !maybe_map.ToHandle_Map(&raw mut result) {
            let reason: *const i8 = c"TooManyFastProperties".as_ptr();
            return DirectHandle_Map::new_Map(Self::Normalize(isolate, map, CLEAR_INOBJECT_PROPERTIES, reason));
        }
        result
    }

    pub unsafe fn TransitionToAccessorProperty(
        isolate: *mut Isolate,
        mut map: DirectHandle_Map,
        name: DirectHandle_Name,
        descriptor: InternalIndex,
        getter: DirectHandle_Object,
        setter: DirectHandle_Object,
        attributes: PropertyAttributes,
    ) -> DirectHandle_Map {
        // Migrate to the newest map before transitioning to the new property.
        map = Self::Update(isolate, map);
        // Dictionary maps can always have additional data properties.
        if Self::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()) {
            return map;
        }
        let mode: PropertyNormalizationMode = if Self::is_prototype_map(map.op_arrow().op_arrow().op_arrow()) {
            KEEP_INOBJECT_PROPERTIES
        } else {
            CLEAR_INOBJECT_PROPERTIES
        };
        let maybe_transition =
            MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(TransitionsAccessor::SearchTransition_Isolate_ptr(
                isolate,
                map,
                name.op_deref(),
                property_kind::kAccessor,
                attributes,
            ));
        let mut transition = DirectHandle_Map::new();
        if maybe_transition.ToHandle_Map(&raw mut transition) {
            let descriptors = Self::instance_descriptors(transition.op_arrow().op_arrow().op_arrow());
            let last_descriptor = Self::LastAdded(transition.op_arrow().op_arrow().op_arrow());
            let maybe_pair = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                DescriptorArray::GetStrongValue(descriptors.op_arrow(), last_descriptor),
                isolate,
            );
            if !IsAccessorPair(maybe_pair.op_deref()) {
                return DirectHandle_Map::new_Map(Self::Normalize(
                    isolate,
                    map,
                    mode,
                    c"TransitionToAccessorFromNonPair".as_ptr(),
                ));
            }
            let mut pair = Cast_AccessorPair_Object_DirectHandle(maybe_pair, SourceLocation::CurrentIfDebug());
            if !AccessorPair::Equals(pair.op_arrow().op_arrow().op_arrow(), getter.op_deref(), setter.op_deref()) {
                return DirectHandle_Map::new_Map(Self::Normalize(
                    isolate,
                    map,
                    mode,
                    c"TransitionToDifferentAccessor".as_ptr(),
                ));
            }
            return transition;
        }
        let mut pair = DirectHandle_AccessorPair::new();
        let old_descriptors = Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow());
        if descriptor.is_found() {
            if descriptor.op_ne(Self::LastAdded(map.op_arrow().op_arrow().op_arrow())) {
                return DirectHandle_Map::new_Map(Self::Normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonLast".as_ptr(),
                ));
            }
            let old_details = DescriptorArray::GetDetails(old_descriptors.op_arrow(), descriptor);
            if old_details.kind() != property_kind::kAccessor {
                return DirectHandle_Map::new_Map(Self::Normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonAccessors".as_ptr(),
                ));
            }
            if old_details.attributes() != attributes {
                return DirectHandle_Map::new_Map(Self::Normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsWithAttributes".as_ptr(),
                ));
            }
            let maybe_pair = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                DescriptorArray::GetStrongValue(old_descriptors.op_arrow(), descriptor),
                isolate,
            );
            if !IsAccessorPair(maybe_pair.op_deref()) {
                return DirectHandle_Map::new_Map(Self::Normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingNonPair".as_ptr(),
                ));
            }
            let current_pair = Cast_AccessorPair_Object_DirectHandle(maybe_pair, SourceLocation::CurrentIfDebug());
            if AccessorPair::Equals(current_pair.op_arrow().op_arrow().op_arrow(), getter.op_deref(), setter.op_deref())
            {
                return map;
            }
            let mut overwriting_accessor: bool = false;
            if !IsNull(getter.op_deref())
                && !IsNull(AccessorPair::get(current_pair.op_arrow().op_arrow().op_arrow(), ACCESSOR_GETTER))
                && AccessorPair::get(current_pair.op_arrow().op_arrow().op_arrow(), ACCESSOR_GETTER)
                    .base
                    .op_ne_1_usize(getter.op_deref().base)
            {
                overwriting_accessor = true;
            }
            if !IsNull(setter.op_deref())
                && !IsNull(AccessorPair::get(current_pair.op_arrow().op_arrow().op_arrow(), ACCESSOR_SETTER))
                && AccessorPair::get(current_pair.op_arrow().op_arrow().op_arrow(), ACCESSOR_SETTER)
                    .base
                    .op_ne_1_usize(setter.op_deref().base)
            {
                overwriting_accessor = true;
            }
            if overwriting_accessor {
                return DirectHandle_Map::new_Map(Self::Normalize(
                    isolate,
                    map,
                    mode,
                    c"AccessorsOverwritingAccessors".as_ptr(),
                ));
            }
            pair = AccessorPair::Copy_(
                isolate,
                Cast_AccessorPair_Object_DirectHandle(maybe_pair, SourceLocation::CurrentIfDebug()),
            );
        } else if Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()) >= kMaxNumberOfDescriptors
            || Self::TooManyFastProperties(map.op_arrow().op_arrow().op_arrow(), store_origin::kNamed)
        {
            return DirectHandle_Map::new_Map(Self::Normalize(
                isolate,
                map,
                CLEAR_INOBJECT_PROPERTIES,
                c"TooManyAccessors".as_ptr(),
            ));
        } else {
            pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory));
        }
        AccessorPair::SetComponents(pair.op_arrow().op_arrow().op_arrow(), getter.op_deref(), setter.op_deref());
        // Do not track transitions during bootstrapping.
        let flag: TransitionFlag =
            if Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) { OMIT_TRANSITION } else { INSERT_TRANSITION };
        let mut d = Descriptor::AccessorConstant(name, DirectHandle_Object::new_AccessorPair(pair), attributes);
        DirectHandle_Map::new_Map(Self::CopyInsertDescriptor(isolate, map, &raw mut d, flag))
    }

    pub unsafe fn CopyAddDescriptor(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        mut descriptor: *mut Descriptor,
        flag: TransitionFlag,
    ) -> Handle_Map {
        let descriptors = DirectHandle_DescriptorArray::new(
            Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let nof = Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        // Share descriptors only if map owns descriptors and is not an initial map
        // or a special transition (such as an elements kind transition or integrity
        // level transition).
        if flag == INSERT_TRANSITION
            && Self::owns_descriptors(map.op_arrow().op_arrow().op_arrow())
            && !IsUndefined_Tagged_HeapObject(Self::GetBackPointer(map.op_arrow().op_arrow().op_arrow()))
            && Self::NumberOfOwnDescriptors(
                Cast_Map_HeapObject_Tagged(
                    Self::GetBackPointer(map.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) != nof
            && TransitionsAccessor::CanHaveMoreTransitions(isolate, map)
        {
            return Self::ShareDescriptor(isolate, map, descriptors, descriptor);
        }
        let new_descriptors = DescriptorArray::CopyUpTo(isolate, descriptors, nof, 1, false);
        DescriptorArray::Append(new_descriptors.op_arrow().op_arrow().op_arrow(), descriptor);
        let InitMap = Map_CopyAddDescriptor_Lambda { descriptor: &raw mut descriptor };
        Self::internal_CopyReplaceDescriptors_Lambda_Isolate_ptr_DirectHandle_Map_DirectHandle_Descr_e766d(
            isolate,
            map,
            new_descriptors,
            flag,
            &raw const InitMap,
            MaybeDirectHandle_Name::new_Name(Descriptor::GetKey(descriptor)),
            c"CopyAddDescriptor".as_ptr(),
            SIMPLE_PROPERTY_TRANSITION,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_CopyAddDescriptor_Lambda {
    pub descriptor: *mut *mut Descriptor,
}

impl Map_CopyAddDescriptor_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, new_map: DirectHandle_Map) {
        if Descriptor::GetDetails(*(*this).descriptor).location() == property_location::kField {
            Map::AccountAddedPropertyField(new_map.op_arrow().op_arrow().op_arrow());
        }
    }
}

impl Map {
    pub unsafe fn CopyInsertDescriptor(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptor: *mut Descriptor,
        flag: TransitionFlag,
    ) -> Handle_Map {
        let old_descriptors = DirectHandle_DescriptorArray::new(
            Self::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        // We replace the key if it is already present.
        let index = DescriptorArray::SearchWithCache(
            old_descriptors.op_arrow().op_arrow().op_arrow(),
            isolate,
            Descriptor::GetKey(descriptor).op_deref(),
            map.op_deref(),
        );
        if index.is_found() {
            return Self::CopyReplaceDescriptor(isolate, map, old_descriptors, descriptor, index, flag);
        }
        Self::CopyAddDescriptor(isolate, map, descriptor, flag)
    }

    pub unsafe fn CopyReplaceDescriptor(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptors: DirectHandle_DescriptorArray,
        descriptor: *mut Descriptor,
        insertion_index: InternalIndex,
        flag: TransitionFlag,
    ) -> Handle_Map {
        let key = Descriptor::GetKey(descriptor);
        let new_descriptors = DescriptorArray::CopyUpTo(
            isolate,
            descriptors,
            Self::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
            0,
            false,
        );
        DescriptorArray::Replace(new_descriptors.op_arrow().op_arrow().op_arrow(), insertion_index, descriptor);
        let simple_flag: TransitionKindFlag = if insertion_index.as_int()
            == (DescriptorArray::number_of_descriptors(descriptors.op_arrow().op_arrow().op_arrow()) as i32)
                .wrapping_sub(1)
        {
            SIMPLE_PROPERTY_TRANSITION
        } else {
            PROPERTY_TRANSITION
        };
        Self::CopyReplaceDescriptors(
            isolate,
            map,
            new_descriptors,
            flag,
            MaybeDirectHandle_Name::new_Name(key),
            c"CopyReplaceDescriptor".as_ptr(),
            simple_flag,
        )
    }

    pub unsafe fn Hash(this: *mut Self, isolate: *mut Isolate, prototype: Tagged_HeapObject) -> i32 {
        let mut prototype_hash: i32 = 0;
        if IsNull_Tagged_HeapObject(prototype) {
            // No identity hash for null, so just pick a random number.
            prototype_hash = 1;
        } else {
            let receiver = Cast_JSReceiver_HeapObject_Tagged(prototype, SourceLocation::CurrentIfDebug());
            prototype_hash = JSReceiver::GetOrCreateIdentityHash(receiver.op_arrow(), isolate).value();
        }
        let hash = Hasher::Combine_i32_i32_i32(
            prototype_hash,
            &(Self::bit_field2(this).base.to_u8() as i32),
            &(Self::instance_type(this) as i32),
        );
        (hash & 0x7FFFFFFF) as i32
    }
}

pub unsafe fn CheckEquivalentModuloProto(first: Tagged_Map, second: Tagged_Map) -> bool {
    Map::GetConstructorRaw(first.op_arrow()).base.op_eq_1_usize(Map::GetConstructorRaw(second.op_arrow()).base)
        && Map::instance_type(first.op_arrow()) == Map::instance_type(second.op_arrow())
        && Map::bit_field(first.op_arrow()).base.to_u8() == Map::bit_field(second.op_arrow()).base.to_u8()
        && Map::is_extensible(first.op_arrow()) == Map::is_extensible(second.op_arrow())
        && Map::new_target_is_base(first.op_arrow()) == Map::new_target_is_base(second.op_arrow())
}

impl Map {
    pub unsafe fn EquivalentToForTransition(
        this: *const Self,
        other: Tagged_Map,
        cmode: ConcurrencyMode,
        new_prototype: DirectHandle_HeapObject,
        mut new_instance_type: optional_InstanceType,
    ) -> bool {
        let _cmp = CmpEQImpl_5af9(Self::GetConstructor(this), Self::GetConstructor(other.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"GetConstructor() == other->GetConstructor()");
        if new_instance_type.to_bool() {
            if *optional_InstanceType::op_deref(&raw mut new_instance_type) != Self::instance_type(other.op_arrow()) {
                return false;
            }
        } else if Self::instance_type(this) != Self::instance_type(other.op_arrow()) {
            return false;
        }
        if Self::bit_field(this).base.to_u8() != Self::bit_field(other.op_arrow()).base.to_u8() {
            return false;
        }
        if new_prototype.is_null() {
            if Self::prototype(this).base.base.op_ne_1_usize(Self::prototype(other.op_arrow()).base.base) {
                return false;
            }
        } else if new_prototype.op_deref().base.op_ne_1_usize(Self::prototype(other.op_arrow()).base.base) {
            return false;
        }
        if Self::new_target_is_base(this) != Self::new_target_is_base(other.op_arrow()) {
            return false;
        }
        true
    }

    pub unsafe fn EquivalentToForElementsKindTransition(
        this: *const Self,
        other: Tagged_Map,
        cmode: ConcurrencyMode,
    ) -> bool {
        if !Self::EquivalentToForTransition(
            this,
            other,
            cmode,
            DirectHandle_HeapObject::new(),
            optional_InstanceType::new(),
        ) {
            return false;
        }
        true
    }

    pub unsafe fn EquivalentToForNormalization(
        this: *const Self,
        other: Tagged_Map,
        elements_kind: ElementsKind,
        other_prototype: Tagged_HeapObject,
        mode: PropertyNormalizationMode,
    ) -> bool {
        let properties: i32 =
            if mode == CLEAR_INOBJECT_PROPERTIES { 0 } else { Self::GetInObjectProperties(other.op_arrow()) };
        let adjusted_other_bit_field2: Map_Bits2 = Self::bit_field2(other.op_arrow()).with_elements_kind(elements_kind);
        CheckEquivalentModuloProto(Tagged_Map::new_Map_ptr(this), other)
            && Self::prototype(this).base.base.op_eq_1_usize(other_prototype.base)
            && Self::bit_field2(this).base.to_u8() == adjusted_other_bit_field2.base.to_u8()
            && Self::GetInObjectProperties(this) == properties
            && JSObject::GetEmbedderFieldCount_Tagged_Map(Tagged_Map::new_Map_ptr(this))
                == JSObject::GetEmbedderFieldCount_Tagged_Map(other)
    }

    pub unsafe fn ComputeMinObjectSlack(this: *mut Self, isolate: *mut Isolate) -> i32 {
        let mut slack = Self::UnusedPropertyFields(this);
        let mut transitions = TransitionsAccessor::new(isolate, Tagged_Map::new_Map_ptr(this), false);
        rt::local!(callback, __Cr_function_fn_4630d);
        __Cr_function_fn_4630d::__Cr_ctor_Lambda_void_Lambda_647_078bc(
            callback,
            Map_ComputeMinObjectSlack_Lambda { slack: &raw mut slack },
        );
        let _callback = rt::guard(callback);
        TransitionsAccessor::TraverseTransitionTree(&raw mut transitions, callback);
        slack
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_ComputeMinObjectSlack_Lambda {
    pub slack: *mut i32,
}

impl Map_ComputeMinObjectSlack_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged_Map) {
        *(*this).slack = *min_i32((*this).slack, &Map::UnusedPropertyFields(map.op_arrow()));
    }
}

impl Map {
    pub unsafe fn SetInstanceDescriptors(
        this: *mut Self,
        descriptors: Tagged_DescriptorArray,
        number_of_own_descriptors: i32,
        barrier_mode: WriteBarrierMode,
    ) {
        Self::set_instance_descriptors(this, descriptors, kReleaseStore, barrier_mode);
        Self::SetNumberOfOwnDescriptors(this, number_of_own_descriptors);
    }

    // static
    pub unsafe fn GetOrCreatePrototypeInfo_DirectHandle_JSReceiver(
        prototype: DirectHandle_JSReceiver,
        isolate: *mut Isolate,
    ) -> DirectHandle_PrototypeInfo {
        let mut prototype_info = Tagged_PrototypeInfo::new();
        if Self::TryGetPrototypeInfo(
            HeapObject::map(prototype.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            &raw mut prototype_info,
        ) {
            return direct_handle_PrototypeInfo_Tagged_PrototypeInfo(prototype_info, isolate);
        }
        let proto_info = Factory::NewPrototypeInfo(Isolate::factory(isolate));
        if (*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            let mut closure_infos = Tagged_PrototypeSharedClosureInfo::new();
            if Self::TryGetPrototypeSharedClosureInfo(
                HeapObject::map(prototype.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
                &raw mut closure_infos,
            ) {
                PrototypeInfo::set_prototype_shared_closure_info(
                    proto_info.op_arrow().op_arrow().op_arrow(),
                    Tagged_faf3::new_PrototypeSharedClosureInfo(closure_infos),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        Self::set_prototype_info(
            HeapObject::map(prototype.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            Tagged_b0e7::new_PrototypeInfo(proto_info.op_deref()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        proto_info
    }

    // static
    pub unsafe fn GetOrCreatePrototypeInfo(
        prototype_map: DirectHandle_Map,
        isolate: *mut Isolate,
    ) -> DirectHandle_PrototypeInfo {
        let maybe_proto_info = Self::prototype_info(prototype_map.op_arrow().op_arrow().op_arrow()).base;
        if IsPrototypeInfo(maybe_proto_info) {
            return direct_handle_PrototypeInfo_Tagged_PrototypeInfo(
                Cast_PrototypeInfo_Object_Tagged(maybe_proto_info, SourceLocation::CurrentIfDebug()),
                isolate,
            );
        }
        let proto_info = Factory::NewPrototypeInfo(Isolate::factory(isolate));
        if (*v8_flags.p()).proto_assign_seq_lazy_func_opt.to_bool() {
            let mut closure_infos = Tagged_PrototypeSharedClosureInfo::new();
            if Self::TryGetPrototypeSharedClosureInfo(
                prototype_map.op_arrow().op_arrow().op_arrow(),
                &raw mut closure_infos,
            ) {
                PrototypeInfo::set_prototype_shared_closure_info(
                    proto_info.op_arrow().op_arrow().op_arrow(),
                    Tagged_faf3::new_PrototypeSharedClosureInfo(closure_infos),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        Self::set_prototype_info(
            prototype_map.op_arrow().op_arrow().op_arrow(),
            Tagged_b0e7::new_PrototypeInfo(proto_info.op_deref()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        proto_info
    }

    // static
    pub unsafe fn SetShouldBeFastPrototypeMap(map: DirectHandle_Map, value: bool, isolate: *mut Isolate) {
        if value == false && !Self::has_prototype_info(map.op_arrow().op_arrow().op_arrow()) {
            // "False" is the implicit default value, so there's nothing to do.
            return;
        }
        PrototypeInfo::set_should_be_fast_map(
            Self::GetOrCreatePrototypeInfo(map, isolate).op_arrow().op_arrow().op_arrow(),
            value,
        );
    }

    // static
    pub unsafe fn GetOrCreatePrototypeChainValidityCell(
        map: DirectHandle_Map,
        isolate: *mut Isolate,
        out_prototype_info: *mut DirectHandle_PrototypeInfo,
    ) -> Handle_Union_Smi_Cell {
        let mut validity_cell_holder_map = DirectHandle_Map::new();
        let mut holder_map = Tagged_Map::new();
        if !Self::TryGetValidityCellHolderMap(map.op_deref(), isolate, &raw mut holder_map) {
            // Prototype value is not a JSObject.
            return Handle_Union_Smi_Cell::new_Smi(handle_Smi(Self::kNoValidityCellSentinel, isolate));
        }
        validity_cell_holder_map = direct_handle_Map(holder_map, isolate);
        // Ensure the prototype is registered with its own prototypes so its cell
        // will be invalidated when necessary.
        JSObject::LazyRegisterPrototypeUser(validity_cell_holder_map, isolate);
        if !out_prototype_info.is_null() {
            *out_prototype_info = Self::GetOrCreatePrototypeInfo(validity_cell_holder_map, isolate);
        }
        let maybe_cell =
            Self::prototype_validity_cell(validity_cell_holder_map.op_arrow().op_arrow().op_arrow(), kRelaxedLoad).base;
        // Return existing cell if it's still valid.
        if maybe_cell.base.op_ne_1_usize(Self::kNoValidityCellSentinel.base) {
            let cell = Cast_Cell_Object_Tagged(maybe_cell, SourceLocation::CurrentIfDebug());
            if Cell::maybe_value(cell.op_arrow()).base.op_ne_0_usize(Self::kPrototypeChainInvalid.base) {
                return Handle_Union_Smi_Cell::new_Cell(handle_Cell(cell, isolate));
            }
        }
        // Otherwise create a new cell.
        let cell = Factory::NewCell(Isolate::factory(isolate));
        'once: {
            let meta_map =
                HeapObject::map(validity_cell_holder_map.op_arrow().op_arrow().op_arrow() as *const HeapObject);
            if !IsMetaMap(meta_map) {
                Cell::set_maybe_value(
                    cell.op_arrow().op_arrow(),
                    Tagged_MaybeObject::new_Weak_NativeContext(MakeWeak_NativeContext(
                        WasmCustomMap::native_context_for_wrapper(
                            Cast_WasmCustomMap_Map_DirectHandle(
                                validity_cell_holder_map,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        ),
                    )),
                    UPDATE_WRITE_BARRIER,
                );
                break 'once;
            }
            // The meta map's context slot is Null for the RO meta map (shared
            // across all contexts). Legacy code reinterpret-loaded the slot as
            // NativeContext and MakeWeak'd it; since Null is immortal the
            // resulting weak reference never clears. Preserve that: store the
            // weak reference when there's a real context, store Null directly
            // otherwise.
            // TODO(jgruber): The RO path produces an effectively immortal cell.
            // Consider returning kNoValidityCellSentinel earlier for RO-meta-map
            // holders instead of creating a cell at all.
            let maybe_context = Self::raw_native_context_or_null(meta_map.op_arrow());
            if IsNativeContext(maybe_context) {
                Cell::set_maybe_value(
                    cell.op_arrow().op_arrow(),
                    Tagged_MaybeObject::new_Weak_NativeContext(MakeWeak_NativeContext(
                        Cast_NativeContext_Object_Tagged(maybe_context, SourceLocation::CurrentIfDebug()),
                    )),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                Cell::set_maybe_value(
                    cell.op_arrow().op_arrow(),
                    Tagged_MaybeObject::new_Object(maybe_context),
                    UPDATE_WRITE_BARRIER,
                );
            }
        }
        Self::set_prototype_validity_cell(
            validity_cell_holder_map.op_arrow().op_arrow().op_arrow(),
            Tagged_Union_Smi_Cell::new_Cell(cell.op_deref()),
            kRelaxedStore,
            UPDATE_WRITE_BARRIER,
        );
        Handle_Union_Smi_Cell::new_Cell(cell)
    }

    // static
    pub unsafe fn SetPrototype(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        prototype: DirectHandle_JSPrototype,
        enable_prototype_setup_mode: bool,
    ) {
        if IsJSObjectThatCanBeTrackedAsPrototype_Tagged_HeapObject(prototype.op_deref().base) {
            let prototype_jsobj = Cast_JSObject_79e8(prototype, SourceLocation::CurrentIfDebug());
            JSObject::OptimizeAsPrototype(prototype_jsobj, enable_prototype_setup_mode);
        }
        if IsJSInterceptorMap(map.op_deref())
            && Self::prototype(map.op_arrow().op_arrow().op_arrow())
                .base
                .base
                .op_ne_1_usize(prototype.op_deref().base.base)
        {
            JSInterceptorMap::set_fast_case_validity_cell(
                Cast_JSInterceptorMap_Map_Tagged(map.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                Tagged_Cell::new_ReadOnly_Cell(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).invalid_prototype_validity_cell(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        let wb_mode: WriteBarrierMode =
            if IsNull_Tagged_HeapObject(prototype.op_deref().base) { SKIP_WRITE_BARRIER } else { UPDATE_WRITE_BARRIER };
        Self::set_prototype(map.op_arrow().op_arrow().op_arrow(), prototype.op_deref(), wb_mode);
    }

    pub unsafe fn StartInobjectSlackTracking(this: *mut Self) {
        if Self::UnusedPropertyFields(this) == 0 {
            return;
        }
        Self::set_construction_counter(this, Self::kSlackTrackingCounterStart);
    }

    pub unsafe fn TransitionRootMapToPrototypeForNewObject(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        prototype: DirectHandle_JSPrototype,
    ) -> Handle_Map {
        let new_map = Self::TransitionToUpdatePrototype(isolate, map, prototype);
        if Self::GetBackPointer(new_map.op_arrow().op_arrow()).base.op_ne_1_usize(map.op_deref().base.base)
            && Self::IsInobjectSlackTrackingInProgress(map.op_arrow().op_arrow().op_arrow())
        {
            // Advance the construction count on the base map to keep it in sync with
            // the transitioned map.
            Self::InobjectSlackTrackingStep(map.op_arrow().op_arrow().op_arrow(), isolate);
        }
        new_map
    }

    pub unsafe fn TransitionToUpdatePrototype(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        prototype: DirectHandle_JSPrototype,
    ) -> Handle_Map {
        let mut new_map = Handle_Map::new();
        let mut maybe_map = TransitionsAccessor::GetPrototypeTransition_Isolate_ptr(
            isolate,
            map.op_deref(),
            Tagged_Object::new_TaggedImpl_1_usize(prototype.op_deref().base.base),
        );
        if maybe_map.to_bool() {
            new_map = handle_Map(*optional_Tagged_Map::op_deref(&raw mut maybe_map), isolate);
        } else {
            new_map = Self::CopyForPrototypeTransition(isolate, map, prototype);
            if !Self::IsDetached(map.op_arrow().op_arrow().op_arrow(), isolate) {
                TransitionsAccessor::PutPrototypeTransition(
                    isolate,
                    map,
                    DirectHandle_Object::new_JSPrototype(prototype),
                    DirectHandle_Map::new_Map(new_map),
                );
            }
        }
        rt::check!(!Self::IsInobjectSlackTrackingInProgress(map.op_arrow().op_arrow().op_arrow()) || Self::construction_counter(map.op_arrow().op_arrow().op_arrow()) <= Self::construction_counter(new_map.op_arrow().op_arrow()), V8_Fatal, c"map->IsInobjectSlackTrackingInProgress() implies map->construction_counter() <= new_map->construction_counter()");
        new_map
    }
}

impl NormalizedMapCache {
    pub unsafe fn New(isolate: *mut Isolate) -> DirectHandle_NormalizedMapCache {
        let array = DirectHandle_WeakFixedArray::new_WeakFixedArray(FactoryBase_Factory::NewWeakFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::kEntries,
            allocation_type::kOld,
        ));
        Cast_83d1(array, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn Get(
        this: *mut Self,
        isolate: *mut Isolate,
        fast_map: DirectHandle_Map,
        elements_kind: ElementsKind,
        prototype: Tagged_HeapObject,
        mode: PropertyNormalizationMode,
    ) -> MaybeHandle_Map {
        let value = TaggedArrayBase_WeakFixedArray_MaybeObject::get(
            this as *const TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::GetIndex(isolate, fast_map.op_deref(), prototype) as u32,
        );
        let mut heap_object = Tagged_HeapObject::new();
        if !value.base.GetHeapObjectIfWeak(&raw mut heap_object) {
            return MaybeHandle_Map::new();
        }
        let normalized_map = Cast_Map_HeapObject_Tagged(heap_object, SourceLocation::CurrentIfDebug());
        rt::check!(Map::is_dictionary_map(normalized_map.op_arrow()), V8_Fatal, c"normalized_map->is_dictionary_map()");
        if !Map::EquivalentToForNormalization(
            normalized_map.op_arrow(),
            fast_map.op_deref(),
            elements_kind,
            prototype,
            mode,
        ) {
            return MaybeHandle_Map::new();
        }
        MaybeHandle_Map::new_Map(handle_Map(normalized_map, isolate))
    }

    pub unsafe fn Set(
        this: *mut Self,
        isolate: *mut Isolate,
        fast_map: DirectHandle_Map,
        normalized_map: DirectHandle_Map,
    ) {
        TaggedArrayBase_WeakFixedArray_MaybeObject::set(
            this as *mut TaggedArrayBase_WeakFixedArray_MaybeObject,
            Self::GetIndex(
                isolate,
                fast_map.op_deref(),
                Map::prototype(normalized_map.op_arrow().op_arrow().op_arrow()).base,
            ) as u32,
            Tagged_MaybeObject::new_Weak_Map(MakeWeak_Map(normalized_map.op_deref())),
            TaggedArrayBase_WeakFixedArray_MaybeObject::kDefaultMode,
        );
    }
}

pub unsafe fn ToString(visitor_id: VisitorId) -> *const i8 {
    match visitor_id {
        kVisitBigInt => return c"BigInt".as_ptr(),
        kVisitCoverageInfo => return c"CoverageInfo".as_ptr(),
        kVisitFeedbackMetadata => return c"FeedbackMetadata".as_ptr(),
        kVisitFiller => return c"Filler".as_ptr(),
        kVisitHeapNumber => return c"HeapNumber".as_ptr(),
        kVisitHashSeedWrapper => return c"HashSeedWrapper".as_ptr(),
        kVisitUninitializedHeapNumber => return c"UninitializedHeapNumber".as_ptr(),
        kVisitHole => return c"Hole".as_ptr(),
        kVisitSeqOneByteString => return c"SeqOneByteString".as_ptr(),
        kVisitSeqTwoByteString => return c"SeqTwoByteString".as_ptr(),
        kVisitTurbofanBitsetType => return c"TurbofanBitsetType".as_ptr(),
        kVisitTurbofanOtherNumberConstantType => return c"TurbofanOtherNumberConstantType".as_ptr(),
        kVisitTurbofanRangeType => return c"TurbofanRangeType".as_ptr(),
        kVisitTurboshaftFloat64RangeType => return c"TurboshaftFloat64RangeType".as_ptr(),
        kVisitTurboshaftFloat64SetType => return c"TurboshaftFloat64SetType".as_ptr(),
        kVisitTurboshaftWord32RangeType => return c"TurboshaftWord32RangeType".as_ptr(),
        kVisitTurboshaftWord32SetType => return c"TurboshaftWord32SetType".as_ptr(),
        kVisitTurboshaftWord64RangeType => return c"TurboshaftWord64RangeType".as_ptr(),
        kVisitTurboshaftWord64SetType => return c"TurboshaftWord64SetType".as_ptr(),
        kVisitWasmNull => return c"WasmNull".as_ptr(),
        kVisitAccessorInfo => return c"AccessorInfo".as_ptr(),
        kVisitAllocationSite => return c"AllocationSite".as_ptr(),
        kVisitBytecodeWrapper => return c"BytecodeWrapper".as_ptr(),
        kVisitCallSiteInfo => return c"CallSiteInfo".as_ptr(),
        kVisitCell => return c"Cell".as_ptr(),
        kVisitCodeWrapper => return c"CodeWrapper".as_ptr(),
        kVisitConsString => return c"ConsString".as_ptr(),
        kVisitContext => return c"Context".as_ptr(),
        kVisitContextCell => return c"ContextCell".as_ptr(),
        kVisitCppHeapExternalObject => return c"CppHeapExternalObject".as_ptr(),
        kVisitCppGCManagedBase => return c"CppGCManagedBase".as_ptr(),
        kVisitDataHandler => return c"DataHandler".as_ptr(),
        kVisitDescriptorArray => return c"DescriptorArray".as_ptr(),
        kVisitDoubleStringCache => return c"DoubleStringCache".as_ptr(),
        kVisitEmbedderDataArray => return c"EmbedderDataArray".as_ptr(),
        kVisitEphemeronHashTable => return c"EphemeronHashTable".as_ptr(),
        kVisitExternalString => return c"ExternalString".as_ptr(),
        kVisitFeedbackCell => return c"FeedbackCell".as_ptr(),
        kVisitFeedbackVector => return c"FeedbackVector".as_ptr(),
        kVisitForeign => return c"Foreign".as_ptr(),
        kVisitFreeSpace => return c"FreeSpace".as_ptr(),
        kVisitFunctionTemplateInfo => return c"FunctionTemplateInfo".as_ptr(),
        kVisitInterceptorInfo => return c"InterceptorInfo".as_ptr(),
        kVisitJSApiObject => return c"JSApiObject".as_ptr(),
        kVisitJSArrayBuffer => return c"JSArrayBuffer".as_ptr(),
        kVisitJSDataViewOrRabGsabDataView => return c"JSDataViewOrRabGsabDataView".as_ptr(),
        kVisitJSDate => return c"JSDate".as_ptr(),
        kVisitJSExternalObject => return c"JSExternalObject".as_ptr(),
        kVisitJSFinalizationRegistry => return c"JSFinalizationRegistry".as_ptr(),
        kVisitJSFunction => return c"JSFunction".as_ptr(),
        kVisitJSGlobalProxy => return c"JSGlobalProxy".as_ptr(),
        kVisitJSObject => return c"JSObject".as_ptr(),
        kVisitJSObjectFast => return c"JSObjectFast".as_ptr(),
        kVisitJSProxy => return c"JSProxy".as_ptr(),
        kVisitJSRegExp => return c"JSRegExp".as_ptr(),
        kVisitJSTypedArray => return c"JSTypedArray".as_ptr(),
        kVisitJSWeakCollection => return c"JSWeakCollection".as_ptr(),
        kVisitJSWeakRef => return c"JSWeakRef".as_ptr(),
        kVisitMap => return c"Map".as_ptr(),
        kVisitMegaDomHandler => return c"MegaDomHandler".as_ptr(),
        kVisitNativeContext => return c"NativeContext".as_ptr(),
        kVisitOddball => return c"Oddball".as_ptr(),
        kVisitOnHeapBasicBlockProfilerData => return c"OnHeapBasicBlockProfilerData".as_ptr(),
        kVisitPreparseData => return c"PreparseData".as_ptr(),
        kVisitPropertyArray => return c"PropertyArray".as_ptr(),
        kVisitPropertyCell => return c"PropertyCell".as_ptr(),
        kVisitPrototypeInfo => return c"PrototypeInfo".as_ptr(),
        kVisitPrototypeSharedClosureInfo => return c"PrototypeSharedClosureInfo".as_ptr(),
        kVisitRegExpBoilerplateDescription => return c"RegExpBoilerplateDescription".as_ptr(),
        kVisitRegExpDataWrapper => return c"RegExpDataWrapper".as_ptr(),
        kVisitScopeInfo => return c"ScopeInfo".as_ptr(),
        kVisitSharedFunctionInfo => return c"SharedFunctionInfo".as_ptr(),
        kVisitShortcutCandidate => return c"ShortcutCandidate".as_ptr(),
        kVisitSlicedString => return c"SlicedString".as_ptr(),
        kVisitSmallOrderedHashMap => return c"SmallOrderedHashMap".as_ptr(),
        kVisitSmallOrderedHashSet => return c"SmallOrderedHashSet".as_ptr(),
        kVisitSmallOrderedNameDictionary => return c"SmallOrderedNameDictionary".as_ptr(),
        kVisitSortState => return c"SortState".as_ptr(),
        kVisitSourceTextModule => return c"SourceTextModule".as_ptr(),
        kVisitStruct => return c"Struct".as_ptr(),
        kVisitSwissNameDictionary => return c"SwissNameDictionary".as_ptr(),
        kVisitSymbol => return c"Symbol".as_ptr(),
        kVisitTurbofanHeapConstantType => return c"TurbofanHeapConstantType".as_ptr(),
        kVisitTurbofanUnionType => return c"TurbofanUnionType".as_ptr(),
        kVisitSyntheticModule => return c"SyntheticModule".as_ptr(),
        kVisitThinString => return c"ThinString".as_ptr(),
        kVisitTransitionArray => return c"TransitionArray".as_ptr(),
        kVisitWasmArray => return c"WasmArray".as_ptr(),
        kVisitWasmCustomMap => return c"WasmCustomMap".as_ptr(),
        kVisitWasmFuncRef => return c"WasmFuncRef".as_ptr(),
        kVisitWasmGlobalObject => return c"WasmGlobalObject".as_ptr(),
        kVisitWasmInstanceObject => return c"WasmInstanceObject".as_ptr(),
        kVisitWasmMemoryObject => return c"WasmMemoryObject".as_ptr(),
        kVisitWasmResumeData => return c"WasmResumeData".as_ptr(),
        kVisitWasmStruct => return c"WasmStruct".as_ptr(),
        kVisitWasmSuspendingObject => return c"WasmSuspendingObject".as_ptr(),
        kVisitWasmContinuationObject => return c"WasmContinuationObject".as_ptr(),
        kVisitWasmFastApiCallData => return c"WasmFastApiCallData".as_ptr(),
        kVisitWasmStackObject => return c"WasmStackObject".as_ptr(),
        kVisitWasmStringViewIter => return c"WasmStringViewIter".as_ptr(),
        kVisitWasmTableObject => return c"WasmTableObject".as_ptr(),
        kVisitWasmTagObject => return c"WasmTagObject".as_ptr(),
        kVisitWasmTypeInfo => return c"WasmTypeInfo".as_ptr(),
        kVisitWeakCell => return c"WeakCell".as_ptr(),
        kVisitArrayList => return c"ArrayList".as_ptr(),
        kVisitByteArray => return c"ByteArray".as_ptr(),
        kVisitClosureFeedbackCellArray => return c"ClosureFeedbackCellArray".as_ptr(),
        kVisitFixedArray => return c"FixedArray".as_ptr(),
        kVisitFixedDoubleArray => return c"FixedDoubleArray".as_ptr(),
        kVisitObjectBoilerplateDescription => return c"ObjectBoilerplateDescription".as_ptr(),
        kVisitRegExpMatchInfo => return c"RegExpMatchInfo".as_ptr(),
        kVisitScriptContextTable => return c"ScriptContextTable".as_ptr(),
        kVisitSloppyArgumentsElements => return c"SloppyArgumentsElements".as_ptr(),
        kVisitWeakArrayList => return c"WeakArrayList".as_ptr(),
        kVisitWeakFixedArray => return c"WeakFixedArray".as_ptr(),
        kVisitWeakHomomorphicFixedArray => return c"WeakHomomorphicFixedArray".as_ptr(),
        kVisitBytecodeArray => return c"BytecodeArray".as_ptr(),
        kVisitCode => return c"Code".as_ptr(),
        kVisitDebugInfo => return c"DebugInfo".as_ptr(),
        kVisitInstructionStream => return c"InstructionStream".as_ptr(),
        kVisitInterpreterData => return c"InterpreterData".as_ptr(),
        kVisitUncompiledDataWithPreparseData => return c"UncompiledDataWithPreparseData".as_ptr(),
        kVisitUncompiledDataWithoutPreparseData => return c"UncompiledDataWithoutPreparseData".as_ptr(),
        kVisitUncompiledDataWithPreparseDataAndJob => return c"UncompiledDataWithPreparseDataAndJob".as_ptr(),
        kVisitUncompiledDataWithoutPreparseDataWithJob => return c"UncompiledDataWithoutPreparseDataWithJob".as_ptr(),
        kVisitSharedFunctionInfoWrapper => return c"SharedFunctionInfoWrapper".as_ptr(),
        kVisitProtectedFixedArray => return c"ProtectedFixedArray".as_ptr(),
        kVisitProtectedWeakFixedArray => return c"ProtectedWeakFixedArray".as_ptr(),
        kVisitTrustedByteArray => return c"TrustedByteArray".as_ptr(),
        kVisitTrustedFixedArray => return c"TrustedFixedArray".as_ptr(),
        kVisitTrustedForeign => return c"TrustedForeign".as_ptr(),
        kVisitTrustedWeakFixedArray => return c"TrustedWeakFixedArray".as_ptr(),
        kVisitAtomRegExpData => return c"AtomRegExpData".as_ptr(),
        kVisitIrRegExpData => return c"IrRegExpData".as_ptr(),
        kVisitRegExpData => return c"RegExpData".as_ptr(),
        kVisitWasmImportData => return c"WasmImportData".as_ptr(),
        kVisitWasmCapiFunctionData => return c"WasmCapiFunctionData".as_ptr(),
        kVisitWasmDispatchTable => return c"WasmDispatchTable".as_ptr(),
        kVisitWasmDispatchTableForImports => return c"WasmDispatchTableForImports".as_ptr(),
        kVisitWasmExportedFunctionData => return c"WasmExportedFunctionData".as_ptr(),
        kVisitWasmInternalFunction => return c"WasmInternalFunction".as_ptr(),
        kVisitWasmTrustedInstanceData => return c"WasmTrustedInstanceData".as_ptr(),
        kVisitWasmSuspenderObject => return c"WasmSuspenderObject".as_ptr(),
        kDataOnlyVisitorIdCount => return c"DataOnlyVisitorIdCount".as_ptr(),
        kVisitorIdCount => return c"VisitorIdCount".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// Objects with the same visitor id are processed in the same way by
// the heap visitors. The visitor ids for data only objects must precede
// other visitor ids. We rely on kDataOnlyVisitorIdCount for quick check
// of whether an object contains only data or may contain pointers.
pub type VisitorId = u32;
pub const kVisitBigInt: VisitorId = 0;
pub const kVisitCoverageInfo: VisitorId = 1;
pub const kVisitFeedbackMetadata: VisitorId = 2;
pub const kVisitFiller: VisitorId = 3;
pub const kVisitHeapNumber: VisitorId = 4;
pub const kVisitHashSeedWrapper: VisitorId = 5;
pub const kVisitUninitializedHeapNumber: VisitorId = 6;
pub const kVisitHole: VisitorId = 7;
pub const kVisitSeqOneByteString: VisitorId = 8;
pub const kVisitSeqTwoByteString: VisitorId = 9;
pub const kVisitTurbofanBitsetType: VisitorId = 10;
pub const kVisitTurbofanOtherNumberConstantType: VisitorId = 11;
pub const kVisitTurbofanRangeType: VisitorId = 12;
pub const kVisitTurboshaftFloat64RangeType: VisitorId = 13;
pub const kVisitTurboshaftFloat64SetType: VisitorId = 14;
pub const kVisitTurboshaftWord32RangeType: VisitorId = 15;
pub const kVisitTurboshaftWord32SetType: VisitorId = 16;
pub const kVisitTurboshaftWord64RangeType: VisitorId = 17;
pub const kVisitTurboshaftWord64SetType: VisitorId = 18;
pub const kVisitWasmNull: VisitorId = 19;
pub const kDataOnlyVisitorIdCount: VisitorId = 20;
pub const kVisitAccessorInfo: VisitorId = 21;
pub const kVisitAllocationSite: VisitorId = 22;
pub const kVisitBytecodeWrapper: VisitorId = 23;
pub const kVisitCallSiteInfo: VisitorId = 24;
pub const kVisitCell: VisitorId = 25;
pub const kVisitCodeWrapper: VisitorId = 26;
pub const kVisitConsString: VisitorId = 27;
pub const kVisitContext: VisitorId = 28;
pub const kVisitContextCell: VisitorId = 29;
pub const kVisitCppHeapExternalObject: VisitorId = 30;
pub const kVisitCppGCManagedBase: VisitorId = 31;
pub const kVisitDataHandler: VisitorId = 32;
pub const kVisitDescriptorArray: VisitorId = 33;
pub const kVisitDoubleStringCache: VisitorId = 34;
pub const kVisitEmbedderDataArray: VisitorId = 35;
pub const kVisitEphemeronHashTable: VisitorId = 36;
pub const kVisitExternalString: VisitorId = 37;
pub const kVisitFeedbackCell: VisitorId = 38;
pub const kVisitFeedbackVector: VisitorId = 39;
pub const kVisitForeign: VisitorId = 40;
pub const kVisitFreeSpace: VisitorId = 41;
pub const kVisitFunctionTemplateInfo: VisitorId = 42;
pub const kVisitInterceptorInfo: VisitorId = 43;
pub const kVisitJSApiObject: VisitorId = 44;
pub const kVisitJSArrayBuffer: VisitorId = 45;
pub const kVisitJSDataViewOrRabGsabDataView: VisitorId = 46;
pub const kVisitJSDate: VisitorId = 47;
pub const kVisitJSExternalObject: VisitorId = 48;
pub const kVisitJSFinalizationRegistry: VisitorId = 49;
pub const kVisitJSFunction: VisitorId = 50;
pub const kVisitJSGlobalProxy: VisitorId = 51;
pub const kVisitJSObject: VisitorId = 52;
pub const kVisitJSObjectFast: VisitorId = 53;
pub const kVisitJSProxy: VisitorId = 54;
pub const kVisitJSRegExp: VisitorId = 55;
pub const kVisitJSTypedArray: VisitorId = 56;
pub const kVisitJSWeakCollection: VisitorId = 57;
pub const kVisitJSWeakRef: VisitorId = 58;
pub const kVisitMap: VisitorId = 59;
pub const kVisitMegaDomHandler: VisitorId = 60;
pub const kVisitNativeContext: VisitorId = 61;
pub const kVisitOddball: VisitorId = 62;
pub const kVisitOnHeapBasicBlockProfilerData: VisitorId = 63;
pub const kVisitPreparseData: VisitorId = 64;
pub const kVisitPropertyArray: VisitorId = 65;
pub const kVisitPropertyCell: VisitorId = 66;
pub const kVisitPrototypeInfo: VisitorId = 67;
pub const kVisitPrototypeSharedClosureInfo: VisitorId = 68;
pub const kVisitRegExpBoilerplateDescription: VisitorId = 69;
pub const kVisitRegExpDataWrapper: VisitorId = 70;
pub const kVisitScopeInfo: VisitorId = 71;
pub const kVisitSharedFunctionInfo: VisitorId = 72;
pub const kVisitShortcutCandidate: VisitorId = 73;
pub const kVisitSlicedString: VisitorId = 74;
pub const kVisitSmallOrderedHashMap: VisitorId = 75;
pub const kVisitSmallOrderedHashSet: VisitorId = 76;
pub const kVisitSmallOrderedNameDictionary: VisitorId = 77;
pub const kVisitSortState: VisitorId = 78;
pub const kVisitSourceTextModule: VisitorId = 79;
pub const kVisitStruct: VisitorId = 80;
pub const kVisitSwissNameDictionary: VisitorId = 81;
pub const kVisitSymbol: VisitorId = 82;
pub const kVisitTurbofanHeapConstantType: VisitorId = 83;
pub const kVisitTurbofanUnionType: VisitorId = 84;
pub const kVisitSyntheticModule: VisitorId = 85;
pub const kVisitThinString: VisitorId = 86;
pub const kVisitTransitionArray: VisitorId = 87;
pub const kVisitWasmArray: VisitorId = 88;
pub const kVisitWasmCustomMap: VisitorId = 89;
pub const kVisitWasmFuncRef: VisitorId = 90;
pub const kVisitWasmGlobalObject: VisitorId = 91;
pub const kVisitWasmInstanceObject: VisitorId = 92;
pub const kVisitWasmMemoryObject: VisitorId = 93;
pub const kVisitWasmResumeData: VisitorId = 94;
pub const kVisitWasmStruct: VisitorId = 95;
pub const kVisitWasmSuspendingObject: VisitorId = 96;
pub const kVisitWasmContinuationObject: VisitorId = 97;
pub const kVisitWasmFastApiCallData: VisitorId = 98;
pub const kVisitWasmStackObject: VisitorId = 99;
pub const kVisitWasmStringViewIter: VisitorId = 100;
pub const kVisitWasmTableObject: VisitorId = 101;
pub const kVisitWasmTagObject: VisitorId = 102;
pub const kVisitWasmTypeInfo: VisitorId = 103;
pub const kVisitWeakCell: VisitorId = 104;
pub const kVisitArrayList: VisitorId = 105;
pub const kVisitByteArray: VisitorId = 106;
pub const kVisitClosureFeedbackCellArray: VisitorId = 107;
pub const kVisitFixedArray: VisitorId = 108;
pub const kVisitFixedDoubleArray: VisitorId = 109;
pub const kVisitObjectBoilerplateDescription: VisitorId = 110;
pub const kVisitRegExpMatchInfo: VisitorId = 111;
pub const kVisitScriptContextTable: VisitorId = 112;
pub const kVisitSloppyArgumentsElements: VisitorId = 113;
pub const kVisitWeakArrayList: VisitorId = 114;
pub const kVisitWeakFixedArray: VisitorId = 115;
pub const kVisitWeakHomomorphicFixedArray: VisitorId = 116;
pub const kVisitBytecodeArray: VisitorId = 117;
pub const kVisitCode: VisitorId = 118;
pub const kVisitDebugInfo: VisitorId = 119;
pub const kVisitInstructionStream: VisitorId = 120;
pub const kVisitInterpreterData: VisitorId = 121;
pub const kVisitUncompiledDataWithPreparseData: VisitorId = 122;
pub const kVisitUncompiledDataWithoutPreparseData: VisitorId = 123;
pub const kVisitUncompiledDataWithPreparseDataAndJob: VisitorId = 124;
pub const kVisitUncompiledDataWithoutPreparseDataWithJob: VisitorId = 125;
pub const kVisitSharedFunctionInfoWrapper: VisitorId = 126;
pub const kVisitProtectedFixedArray: VisitorId = 127;
pub const kVisitProtectedWeakFixedArray: VisitorId = 128;
pub const kVisitTrustedByteArray: VisitorId = 129;
pub const kVisitTrustedFixedArray: VisitorId = 130;
pub const kVisitTrustedForeign: VisitorId = 131;
pub const kVisitTrustedWeakFixedArray: VisitorId = 132;
pub const kVisitAtomRegExpData: VisitorId = 133;
pub const kVisitIrRegExpData: VisitorId = 134;
pub const kVisitRegExpData: VisitorId = 135;
pub const kVisitWasmImportData: VisitorId = 136;
pub const kVisitWasmCapiFunctionData: VisitorId = 137;
pub const kVisitWasmDispatchTable: VisitorId = 138;
pub const kVisitWasmDispatchTableForImports: VisitorId = 139;
pub const kVisitWasmExportedFunctionData: VisitorId = 140;
pub const kVisitWasmInternalFunction: VisitorId = 141;
pub const kVisitWasmTrustedInstanceData: VisitorId = 142;
pub const kVisitWasmSuspenderObject: VisitorId = 143;
pub const kVisitorIdCount: VisitorId = 144;

pub type ObjectFields = i32;
pub mod object_fields {
    pub const kDataOnly: i32 = 0;
    pub const kMaybePointers: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map {
    pub base: HeapObject,
    pub instance_size_in_words_: atomic_u8,
    pub inobject_properties_start_or_constructor_function_index_: atomic_u8,
    pub used_or_unused_instance_size_in_words_: atomic_u8,
    pub visitor_id_: atomic_u8,
    pub instance_type_: atomic_u16,
    pub bit_field_: atomic_Bits1,
    pub bit_field2_: Map_Bits2,
    pub bit_field3_: atomic_Bits3,
    pub prototype_: TaggedMember_JSPrototype,
    pub constructor_or_back_pointer_or_native_context_: TaggedMember_Object,
    pub instance_descriptors_: TaggedMember_Union_DescriptorArray_WasmStruct,
    pub dependent_code_: TaggedMember_Union_DependentCode_Map,
    pub prototype_validity_cell_: TaggedMember_Union_Smi_Cell,
    pub transitions_or_prototype_info_: TaggedMember_3aa6,
}

impl Map {
    // Index of the constructor function in the native context (primitives only),
    // or the special sentinel value to indicate that there is no object wrapper
    // for the primitive (i.e. in case of null or undefined).
    pub const kNoConstructorFunctionIndex: i32 = 0;

    // Instance type.
    // Inline definition here to avoid a circular dependency in map-inl.h
    // with instance-types-inl.h
    #[inline]
    pub unsafe fn instance_type(this: *const Self) -> InstanceType {
        // TODO(solanes, v8:7790, v8:11353, v8:11945): Make this and the setter
        // non-atomic when TSAN sees the map's store synchronization.
        __atomic_base_u16_0::load(&raw const (*this).instance_type_.base.base, memory_order_relaxed)
    }
}

//
// Bit positions for |bit_field|. The order must match MapBits1 in
// map.tq.
//
// The compilers test is_callable | is_undetectable (typeof checks) and
// has_named_interceptor | is_access_check_needed (special receiver checks)
// as one mask each. Keeping the bits of each pair adjacent makes those masks
// contiguous, so they encode as arm64 logical immediates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_Bits1 {
    pub base: BitFieldGroup_Bits1_u8,
}

impl Map_Bits1 {
    #[inline]
    pub unsafe fn new(p1: u8) -> Self { Self { base: BitFieldGroup_Bits1_u8::new(p1) } }
}

//
// Bit field 2.
//
// Bit positions for |bit_field2|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_Bits2 {
    pub base: BitFieldGroup_Bits2_u8,
}

impl Map_Bits2 {
    #[inline]
    pub unsafe fn new_u8(p1: u8) -> Self { Self { base: BitFieldGroup_Bits2_u8::new_u8(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup_Bits2_u8::new() } }

    #[inline]
    pub unsafe fn elements_kind(self) -> ElementsKind { self.base.get_BitField_ElementsKind_2_6_u8() }

    #[inline]
    pub unsafe fn with_elements_kind(self, value: ElementsKind) -> Self {
        self.base.with_BitField_ElementsKind_2_6_u8(value)
    }
}

//
// Bit field 3.
//
// Bit positions for |bit_field3|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_Bits3 {
    pub base: BitFieldGroup_Bits3_u32,
}

impl Map_Bits3 {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup_Bits3_u32::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup_Bits3_u32::new() } }

    #[inline]
    pub unsafe fn enum_length(self) -> i32 { self.base.get_BitField_i32_0_10() }

    #[inline]
    pub unsafe fn with_enum_length(self, value: i32) -> Self { self.base.with_BitField_i32_0_10(value) }

    #[inline]
    pub unsafe fn number_of_own_descriptors(self) -> i32 { self.base.get_BitField_i32_10_10() }

    #[inline]
    pub unsafe fn with_number_of_own_descriptors(self, value: i32) -> Self { self.base.with_BitField_i32_10_10(value) }

    #[inline]
    pub unsafe fn is_dictionary_map(self) -> bool { self.base.get_BitField_bool_21_1() }

    #[inline]
    pub unsafe fn with_is_dictionary_map(self, value: bool) -> Self { self.base.with_BitField_bool_21_1(value) }

    #[inline]
    pub unsafe fn with_owns_descriptors(self, value: bool) -> Self { self.base.with_BitField_bool_22_1(value) }

    #[inline]
    pub unsafe fn with_is_in_retained_map_list(self, value: bool) -> Self { self.base.with_BitField_bool_23_1(value) }

    #[inline]
    pub unsafe fn with_is_deprecated(self, value: bool) -> Self { self.base.with_BitField_bool_24_1(value) }

    #[inline]
    pub unsafe fn is_unstable(self) -> bool { self.base.get_BitField_bool_25_1() }

    #[inline]
    pub unsafe fn with_is_unstable(self, value: bool) -> Self { self.base.with_BitField_bool_25_1(value) }
}

impl Map {
    pub const kSlackTrackingCounterStart: i32 = 7;

    pub const kSlackTrackingCounterEnd: i32 = 1;

    pub const kNoSlackTracking: i32 = 0;

    pub const kGenerousAllocationCount: i32 = Self::kSlackTrackingCounterStart - Self::kSlackTrackingCounterEnd + 1;

    // Invalid state for prototype validity cell. Everything else is considered
    // as valid state.
    pub const kPrototypeChainInvalid: Tagged_ClearedWeakValue = kClearedWeakValue;

    // This sentinel is used in IC data handlers instead of actual validity cell
    // when there's nothing to guard against (when direct prototype is null or
    // Proxy).
    pub const kNoValidityCellSentinel: Tagged_Smi = Tagged_Smi { base: TaggedImpl_1_usize { ptr_: 0 } };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Map_FieldCounts {
    pub mutable_count_: i32,
    pub const_count_: i32,
}

impl Map_FieldCounts {
    #[inline]
    pub unsafe fn new(mutable_count: i32, const_count: i32) -> Self {
        Self { mutable_count_: mutable_count, const_count_: const_count }
    }
}

impl Map {
    #[inline]
    pub unsafe fn Normalize_ElementsKind(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle_JSPrototype,
        mode: PropertyNormalizationMode,
        use_cache: bool,
        reason: *const i8,
    ) -> Handle_Map {
        Self::internal_Normalize_Isolate_ptr_DirectHandle_Map_InstanceType_Eleme_e465b(
            isolate,
            map,
            Self::instance_type(map.op_arrow().op_arrow().op_arrow()),
            new_elements_kind,
            new_prototype,
            mode,
            use_cache,
            reason,
        )
    }

    #[inline]
    pub unsafe fn internal_Normalize_Isolate_ptr_DirectHandle_Map_InstanceType_Eleme_95b99(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        new_instance_type: InstanceType,
        new_elements_kind: ElementsKind,
        new_prototype: DirectHandle_JSPrototype,
        mode: PropertyNormalizationMode,
        reason: *const i8,
    ) -> Handle_Map {
        let kUseCache: bool = true;
        Self::internal_Normalize_Isolate_ptr_DirectHandle_Map_InstanceType_Eleme_e465b(
            isolate,
            map,
            new_instance_type,
            new_elements_kind,
            new_prototype,
            mode,
            kUseCache,
            reason,
        )
    }

    #[inline]
    pub unsafe fn ObjectFieldsFrom(visitor_id: VisitorId) -> ObjectFields {
        if (visitor_id as i32) < kDataOnlyVisitorIdCount as i32 {
            object_fields::kDataOnly
        } else {
            object_fields::kMaybePointers
        }
    }

    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendedMap {
    pub map__bytes: [u8; 4],
    pub instance_size_in_words_: atomic_u8,
    pub inobject_properties_start_or_constructor_function_index_: atomic_u8,
    pub used_or_unused_instance_size_in_words_: atomic_u8,
    pub visitor_id_: atomic_u8,
    pub instance_type__bytes: [u8; 2],
    pub bit_field_: atomic_Bits1,
    pub bit_field2_: Map_Bits2,
    pub bit_field3__bytes: [u8; 4],
    pub prototype__bytes: [u8; 4],
    pub constructor_or_back_pointer_or_native_context__bytes: [u8; 4],
    pub instance_descriptors__bytes: [u8; 4],
    pub dependent_code__bytes: [u8; 4],
    pub prototype_validity_cell__bytes: [u8; 4],
    pub transitions_or_prototype_info__bytes: [u8; 4],
    pub bit_field_ex_: atomic_BitsEx,
}

// Bit positions for |bit_field_ex|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExtendedMap_BitsEx {
    pub base: BitFieldGroup_BitsEx_u8,
}

impl ExtendedMap_BitsEx {
    #[inline]
    pub unsafe fn new_u8(p1: u8) -> Self { Self { base: BitFieldGroup_BitsEx_u8::new_u8(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup_BitsEx_u8::new() } }

    #[inline]
    pub unsafe fn map_kind(self) -> ExtendedMapKind { self.base.get_BitField_ExtendedMapKind_0_3_u8() }

    #[inline]
    pub unsafe fn with_map_kind(self, value: ExtendedMapKind) -> Self {
        self.base.with_BitField_ExtendedMapKind_0_3_u8(value)
    }

    #[inline]
    pub unsafe fn map_size_in_words(self) -> u8 { self.base.get_BitField_u8_3_5_u8() }

    #[inline]
    pub unsafe fn with_map_size_in_words(self, value: u8) -> Self { self.base.with_BitField_u8_3_5_u8(value) }
}

impl ExtendedMap {
    // Defined out-of-line because offsetof / sizeof on ExtendedMap cannot appear
    // inside ExtendedMap's own class body.
    pub const kMinimumSize: i32 = 44;

    pub const kStartOfStrongExtendedFieldsOffset: i32 = Self::kMinimumSize;
}

// The cache for maps used by normalized (dictionary mode) objects.
// Such maps do not have property descriptors, so a typical program
// needs very limited number of distinct normalized maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalizedMapCache {
    pub base: WeakFixedArray,
}

impl NormalizedMapCache {
    pub const kEntries: u32 = 64;
}
