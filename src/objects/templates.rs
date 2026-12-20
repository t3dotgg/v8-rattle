// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/templates-inl.h, src/objects/templates.cc, src/objects/templates.h

use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo};
use crate::include::v8_internal::{KB, MB};
use crate::include::v8_local_handle::{Local_Value, MaybeLocal_Value};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::api::api::{ToApiHandle_Number, Utils};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, allocation_type, kAcquireLoad,
    kRelaxedLoad, kRelaxedStore, kReleaseStore, new_js_object_type, store_origin,
};
use crate::src::copies::base::logging::{CmpEQImpl_e869, CmpEQImpl_u32_usize};
use crate::src::copies::lib::__algorithm::count_if::count_if_0785;
use crate::src::copies::lib::__atomic::atomic::{__Cr___atomic_base_Flags_0_bec3c, __Cr_atomic_Flags_3ab3e};
use crate::src::copies::lib::__optional::optional::optional_Tagged_Name;
use crate::src::copies::lib::span::{span_MaybeLocal_Value, span_const_string_view};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_08df, DirectHandle_326b, DirectHandle_DictionaryTemplateInfo, DirectHandle_FixedArray,
    DirectHandle_FunctionTemplateInfo, DirectHandle_JSObject, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_ObjectTemplateInfo, DirectHandle_String_,
    DirectHandle_TemplateInfo, DirectHandle_Union_Undefined_AccessCheckInfo,
    DirectHandle_Union_Undefined_InterceptorInfo, Handle_SharedFunctionInfo, direct_handle_Map, direct_handle_String_,
    handle_DescriptorArray, handle_EphemeronHashTable, handle_FixedArray, handle_NameDictionary, handle_Object,
    handle_SharedFunctionInfo,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_Map, MaybeDirectHandle_Name, MaybeDirectHandle_String_,
    MaybeHandle_JSObject, MaybeHandle_Map, MaybeHandle_Object, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::bit_field_group::{
    internal_BitFieldGroup_Flags_u32_32fe1, internal_BitFieldGroup_Flags_u32_5a5d3,
    internal_BitFieldGroup_Flags_u32_9da9f,
};
use crate::src::objects::casting::{
    Cast_0593, Cast_11b0, Cast_FixedArray_FixedArray_Tagged, Cast_Foreign_Object_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_JSFunction_Object_Tagged, Cast_JSObject_Object_MaybeHandle, Cast_Map_Object_MaybeHandle,
    Cast_NameDictionary_9df1, Cast_Name_Object_Tagged, Cast_Number_Object_Tagged,
    Cast_ObjectTemplateInfo_Object_Tagged, Cast_SharedFunctionInfo_Object_Tagged, Cast_String__Name_DirectHandle,
    Cast_String__Object_Handle, Cast_String__c240,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::BaseNameDictionary_NameDictionary_b017;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::{FunctionKind, function_kind};
use crate::src::objects::hash_table::{HashTableBase, HashTable_0777, ObjectHashTableBase_9f5f};
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsFunctionTemplateInfo, IsJSApiObject, IsJSFunction, IsSharedFunctionInfo,
    IsString_Tagged_HeapObject, op_eq, op_eq_TaggedImpl_1_usize,
};
use crate::src::objects::instance_type::{InstanceType, IsJSObjectMap};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::{
    NONE, PropertyAttributes, PropertyConstness, PropertyDetails, Representation, property_cell_type,
    property_constness,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_17a2, Tagged_1f9b, Tagged_24bc, Tagged_99d4, Tagged_FixedArray, Tagged_FunctionTemplateInfo,
    Tagged_FunctionTemplateRareData, Tagged_HeapObject, Tagged_JSObject, Tagged_Map, Tagged_Object,
    Tagged_ObjectTemplateInfo, Tagged_Undefined, Tagged_Union_ArrayList_Undefined, Tagged_Union_String__Undefined,
    Tagged_Union_Undefined_AccessCheckInfo, Tagged_Union_Undefined_InterceptorInfo, Tagged_afe1, Tagged_cc7d,
};
use crate::src::objects::tagged_field::{
    TaggedMember_3d82, TaggedMember_42ea, TaggedMember_8eba, TaggedMember_993a, TaggedMember_FixedArray,
    TaggedMember_Object, TaggedMember_Smi, TaggedMember_Union_ArrayList_Undefined,
    TaggedMember_Union_String__Undefined, TaggedMember_Union_Undefined_AccessCheckInfo,
    TaggedMember_Union_Undefined_InterceptorInfo, TaggedMember_bd01, internal_SmiBitFieldMember_Flags_ae3b6,
    internal_SmiBitFieldMember_Flags_cb3ee,
};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::external_pointer::ExternalPointerMember_58_58;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::SmiHash32;

impl FunctionTemplateRareData {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).function_template_rare_data_map());
        TaggedMember_bd01::ctor_Undefined(
            &raw mut (*this).prototype_template_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_8eba::ctor_Undefined(
            &raw mut (*this).prototype_provider_template_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_8eba::ctor_Undefined(
            &raw mut (*this).parent_template_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Undefined_InterceptorInfo::ctor_Undefined(
            &raw mut (*this).named_property_handler_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Undefined_InterceptorInfo::ctor_Undefined(
            &raw mut (*this).indexed_property_handler_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_bd01::ctor_Undefined(
            &raw mut (*this).instance_template_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_8eba::ctor_Undefined(
            &raw mut (*this).instance_call_handler_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Undefined_AccessCheckInfo::ctor_Undefined(
            &raw mut (*this).access_check_info_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_FixedArray::ctor_FixedArray(
            &raw mut (*this).c_function_overloads_,
            AllocationWitness::roots(witness).empty_fixed_array(),
        );
    }

    #[inline]
    pub unsafe fn prototype_template(this: *const Self) -> Tagged_afe1 { (*this).prototype_template_.load() }

    #[inline]
    pub unsafe fn set_prototype_template(this: *mut Self, value: Tagged_afe1, mode: WriteBarrierMode) {
        TaggedMember_bd01::store(&raw mut (*this).prototype_template_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn prototype_provider_template(this: *const Self) -> Tagged_cc7d {
        (*this).prototype_provider_template_.load()
    }

    #[inline]
    pub unsafe fn set_prototype_provider_template(this: *mut Self, value: Tagged_cc7d, mode: WriteBarrierMode) {
        TaggedMember_8eba::store(
            &raw mut (*this).prototype_provider_template_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn parent_template(this: *const Self) -> Tagged_cc7d { (*this).parent_template_.load() }

    #[inline]
    pub unsafe fn set_parent_template(this: *mut Self, value: Tagged_cc7d, mode: WriteBarrierMode) {
        TaggedMember_8eba::store(&raw mut (*this).parent_template_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn named_property_handler(this: *const Self) -> Tagged_Union_Undefined_InterceptorInfo {
        (*this).named_property_handler_.load()
    }

    #[inline]
    pub unsafe fn set_named_property_handler(
        this: *mut Self,
        value: Tagged_Union_Undefined_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_InterceptorInfo::store(
            &raw mut (*this).named_property_handler_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn indexed_property_handler(this: *const Self) -> Tagged_Union_Undefined_InterceptorInfo {
        (*this).indexed_property_handler_.load()
    }

    #[inline]
    pub unsafe fn set_indexed_property_handler(
        this: *mut Self,
        value: Tagged_Union_Undefined_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_InterceptorInfo::store(
            &raw mut (*this).indexed_property_handler_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn instance_template(this: *const Self) -> Tagged_afe1 { (*this).instance_template_.load() }

    #[inline]
    pub unsafe fn set_instance_template(this: *mut Self, value: Tagged_afe1, mode: WriteBarrierMode) {
        TaggedMember_bd01::store(&raw mut (*this).instance_template_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn instance_call_handler(this: *const Self) -> Tagged_cc7d { (*this).instance_call_handler_.load() }

    #[inline]
    pub unsafe fn set_instance_call_handler(this: *mut Self, value: Tagged_cc7d, mode: WriteBarrierMode) {
        TaggedMember_8eba::store(&raw mut (*this).instance_call_handler_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn access_check_info(this: *const Self) -> Tagged_Union_Undefined_AccessCheckInfo {
        (*this).access_check_info_.load()
    }

    #[inline]
    pub unsafe fn set_access_check_info(
        this: *mut Self,
        value: Tagged_Union_Undefined_AccessCheckInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_AccessCheckInfo::store(
            &raw mut (*this).access_check_info_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn c_function_overloads(this: *const Self) -> Tagged_FixedArray { (*this).c_function_overloads_.load() }

    #[inline]
    pub unsafe fn set_c_function_overloads(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).c_function_overloads_, &raw mut (*this).base.base, value, mode);
    }
}

impl FunctionTemplateInfo {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn is_object_template_call_handler(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get_BitField_bool_0_1()
    }

    #[inline]
    pub unsafe fn set_is_object_template_call_handler(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).base.with_BitField_bool_0_1(value));
    }

    #[inline]
    pub unsafe fn has_side_effects(this: *const Self) -> bool { Self::relaxed_flag(this).base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn set_has_side_effects(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).base.with_BitField_bool_1_1(value));
    }

    #[inline]
    pub unsafe fn set_undetectable(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).base.with_BitField_bool_2_1(value));
    }

    #[inline]
    pub unsafe fn undetectable(this: *const Self) -> bool { Self::relaxed_flag(this).base.get_BitField_bool_2_1() }

    #[inline]
    pub unsafe fn needs_access_check(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get_BitField_bool_3_1()
    }

    #[inline]
    pub unsafe fn set_needs_access_check(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).base.with_BitField_bool_3_1(value));
    }

    #[inline]
    pub unsafe fn read_only_prototype(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get_BitField_bool_4_1()
    }

    #[inline]
    pub unsafe fn set_read_only_prototype(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).base.with_BitField_bool_4_1(value));
    }

    #[inline]
    pub unsafe fn remove_prototype(this: *const Self) -> bool { Self::relaxed_flag(this).base.get_BitField_bool_5_1() }

    #[inline]
    pub unsafe fn set_remove_prototype(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).base.with_BitField_bool_5_1(value));
    }

    #[inline]
    pub unsafe fn accept_any_receiver(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.get_BitField_bool_6_1()
    }

    #[inline]
    pub unsafe fn set_accept_any_receiver(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).base.with_BitField_bool_6_1(value));
    }

    #[inline]
    pub unsafe fn published(this: *const Self) -> bool { Self::relaxed_flag(this).published() }

    #[inline]
    pub unsafe fn set_published(this: *mut Self, value: bool) {
        if Self::published(this) {
            return;
        }
        rt::check!(
            !HeapLayout::InReadOnlySpace(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base.base)),
            V8_Fatal,
            c"!HeapLayout::InReadOnlySpace(this)"
        );
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).with_published(value));
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_start(this: *const Self) -> InstanceType {
        Self::relaxed_flag(this).allowed_receiver_instance_type_range_start()
    }

    #[inline]
    pub unsafe fn set_allowed_receiver_instance_type_range_start(this: *mut Self, value: InstanceType) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).with_allowed_receiver_instance_type_range_start(value));
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_end(this: *const Self) -> InstanceType {
        Self::relaxed_flag(this).allowed_receiver_instance_type_range_end()
    }

    #[inline]
    pub unsafe fn set_allowed_receiver_instance_type_range_end(this: *mut Self, value: InstanceType) {
        Self::set_relaxed_flag(this, Self::relaxed_flag(this).with_allowed_receiver_instance_type_range_end(value));
    }

    #[inline]
    pub unsafe fn flag(this: *const Self, tag: RelaxedLoadTag) -> FunctionTemplateInfo_Flags {
        __Cr___atomic_base_Flags_0_bec3c::load(&raw const (*this).flag_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn set_flag(this: *mut Self, value: FunctionTemplateInfo_Flags, tag: RelaxedStoreTag) {
        __Cr___atomic_base_Flags_0_bec3c::store(&raw mut (*this).flag_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn relaxed_flag(this: *const Self) -> FunctionTemplateInfo_Flags { Self::flag(this, kRelaxedLoad) }

    #[inline]
    pub unsafe fn set_relaxed_flag(this: *mut Self, flags: FunctionTemplateInfo_Flags) {
        Self::set_flag(this, flags, kRelaxedStore);
    }

    #[inline]
    pub unsafe fn callback(this: *const Self, isolate: IsolateForSandbox) -> usize {
        ExternalPointerMember_58_58::load(&raw const (*this).callback_, isolate)
    }

    #[inline]
    pub unsafe fn set_callback(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        ExternalPointerMember_58_58::store(&raw mut (*this).callback_, isolate, value);
    }

    #[inline]
    pub unsafe fn init_callback(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        ExternalPointerMember_58_58::Init(
            &raw mut (*this).callback_,
            HeapObject::address(&raw const (*this).base.base.base),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn RemoveCallbackRedirectionForSerialization(this: *mut Self, isolate: IsolateForSandbox) {
        ExternalPointerMember_58_58::RemoveCallbackRedirectionForSerialization(&raw mut (*this).callback_, isolate);
    }

    #[inline]
    pub unsafe fn RestoreCallbackRedirectionAfterDeserialization(this: *mut Self, isolate: IsolateForSandbox) {
        ExternalPointerMember_58_58::RestoreCallbackRedirectionAfterDeserialization(
            &raw mut (*this).callback_,
            isolate,
        );
    }

    #[inline]
    pub unsafe fn has_callback_Isolate(this: *const Self, isolate: *mut Isolate) -> bool {
        !IsTheHole(Self::callback_data(this, kAcquireLoad))
    }

    #[inline]
    pub unsafe fn has_callback_LocalIsolate(this: *const Self, isolate: *mut LocalIsolate) -> bool {
        !IsTheHole(Self::callback_data(this, kAcquireLoad))
    }

    // static
    #[inline]
    pub unsafe fn EnsureFunctionTemplateRareData(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
    ) -> Tagged_FunctionTemplateRareData {
        let extra = Self::rare_data(function_template_info.op_arrow().op_arrow().op_arrow(), kAcquireLoad).base;
        if IsUndefined_Tagged_HeapObject(extra) {
            Self::AllocateFunctionTemplateRareData(isolate, function_template_info)
        } else {
            Cast_11b0(extra, SourceLocation::CurrentIfDebug())
        }
    }

    #[inline]
    pub unsafe fn GetPrototypeTemplate(this: *const Self) -> Tagged_afe1 {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_afe1::new_Undefined(undefined)
        } else {
            FunctionTemplateRareData::prototype_template(Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow())
        }
    }

    #[inline]
    pub unsafe fn SetPrototypeTemplate(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        prototype_template: DirectHandle_08df,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_prototype_template(
            rare_data.op_arrow(),
            prototype_template.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetPrototypeProviderTemplate(this: *const Self) -> Tagged_cc7d {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_cc7d::new_Undefined(undefined)
        } else {
            FunctionTemplateRareData::prototype_provider_template(
                Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetPrototypeProviderTemplate(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        prototype_provider_template: DirectHandle_326b,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_prototype_provider_template(
            rare_data.op_arrow(),
            prototype_provider_template.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetParentTemplate(this: *const Self) -> Tagged_cc7d {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_cc7d::new_Undefined(undefined)
        } else {
            FunctionTemplateRareData::parent_template(Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow())
        }
    }

    #[inline]
    pub unsafe fn SetParentTemplate(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        parent_template: DirectHandle_326b,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_parent_template(
            rare_data.op_arrow(),
            parent_template.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetNamedPropertyHandler(this: *const Self) -> Tagged_Union_Undefined_InterceptorInfo {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_Union_Undefined_InterceptorInfo::new_Undefined(undefined)
        } else {
            FunctionTemplateRareData::named_property_handler(
                Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetNamedPropertyHandler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        named_property_handler: DirectHandle_Union_Undefined_InterceptorInfo,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_named_property_handler(
            rare_data.op_arrow(),
            named_property_handler.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetIndexedPropertyHandler(this: *const Self) -> Tagged_Union_Undefined_InterceptorInfo {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_Union_Undefined_InterceptorInfo::new_Undefined(undefined)
        } else {
            FunctionTemplateRareData::indexed_property_handler(
                Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetIndexedPropertyHandler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        indexed_property_handler: DirectHandle_Union_Undefined_InterceptorInfo,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_indexed_property_handler(
            rare_data.op_arrow(),
            indexed_property_handler.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetInstanceTemplate(this: *const Self) -> Tagged_afe1 {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_afe1::new_Undefined(undefined)
        } else {
            FunctionTemplateRareData::instance_template(Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow())
        }
    }

    #[inline]
    pub unsafe fn SetInstanceTemplate(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        instance_template: DirectHandle_08df,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_instance_template(
            rare_data.op_arrow(),
            instance_template.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetInstanceCallHandler(this: *const Self) -> Tagged_cc7d {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_cc7d::new_Undefined(undefined)
        } else {
            FunctionTemplateRareData::instance_call_handler(
                Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetInstanceCallHandler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        instance_call_handler: DirectHandle_326b,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_instance_call_handler(
            rare_data.op_arrow(),
            instance_call_handler.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetAccessCheckInfo(this: *const Self) -> Tagged_Union_Undefined_AccessCheckInfo {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_Union_Undefined_AccessCheckInfo::new_Undefined(undefined)
        } else {
            FunctionTemplateRareData::access_check_info(Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow())
        }
    }

    #[inline]
    pub unsafe fn SetAccessCheckInfo(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        access_check_info: DirectHandle_Union_Undefined_AccessCheckInfo,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_access_check_info(
            rare_data.op_arrow(),
            access_check_info.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetCFunctionOverloads(this: *const Self) -> Tagged_FixedArray {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = Tagged_Undefined::new_ReadOnly_Undefined(GetReadOnlyRoots().undefined_value());
        if extra.base.op_eq_1_usize(undefined.base.base) {
            Tagged_FixedArray::new_ReadOnly_FixedArray(GetReadOnlyRoots().empty_fixed_array())
        } else {
            FunctionTemplateRareData::c_function_overloads(
                Cast_11b0(extra, SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetCFunctionOverloads(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
        c_function_overloads: DirectHandle_FixedArray,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_c_function_overloads(
            rare_data.op_arrow(),
            c_function_overloads.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn SetInstanceType(this: *mut Self, api_instance_type: i32) {
        // kNoJSApiObjectType must correspond to JS_API_OBJECT_TYPE.
        Self::set_instance_type(
            this,
            api_instance_type.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
    }

    #[inline]
    pub unsafe fn SetAllowedReceiverInstanceTypeRange(
        this: *mut Self,
        api_instance_type_start: i32,
        api_instance_type_end: i32,
    ) {
        // kNoJSApiObjectType must correspond to JS_API_OBJECT_TYPE.
        Self::set_allowed_receiver_instance_type_range_start(
            this,
            api_instance_type_start.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
        Self::set_allowed_receiver_instance_type_range_end(
            this,
            api_instance_type_end.wrapping_add(crate::instance_types::api::kFirstJSApiObjectType) as InstanceType,
        );
    }

    #[inline]
    pub unsafe fn GetParent(this: *mut Self, isolate: *mut Isolate) -> Tagged_FunctionTemplateInfo {
        let parent = Tagged_Object::new_TaggedImpl_1_usize(Self::GetParentTemplate(this).base.base);
        if IsUndefined(parent) {
            Tagged_FunctionTemplateInfo::new()
        } else {
            Cast_0593(parent, SourceLocation::CurrentIfDebug())
        }
    }
}

impl ObjectTemplateInfo {
    #[inline]
    pub unsafe fn GetParent(this: *mut Self, isolate: *mut Isolate) -> Tagged_ObjectTemplateInfo {
        let maybe_ctor = Tagged_Object::new_TaggedImpl_1_usize(Self::constructor(this).base.base);
        if IsUndefined(maybe_ctor) {
            return Tagged_ObjectTemplateInfo::new();
        }
        let mut constructor_val = Cast_0593(maybe_ctor, SourceLocation::CurrentIfDebug());
        loop {
            constructor_val = FunctionTemplateInfo::GetParent(constructor_val.op_arrow(), isolate);
            if constructor_val.base.is_null() {
                return Tagged_ObjectTemplateInfo::new();
            }
            let maybe_obj = Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTemplateInfo::GetInstanceTemplate(constructor_val.op_arrow()).base.base,
            );
            if !IsUndefined(maybe_obj) {
                return Cast_ObjectTemplateInfo_Object_Tagged(maybe_obj, SourceLocation::CurrentIfDebug());
            }
        }
    }

    #[inline]
    pub unsafe fn embedder_field_count(this: *const Self) -> i32 { Self::data(this).embedder_field_count() }

    #[inline]
    pub unsafe fn set_embedder_field_count(this: *mut Self, count: i32) {
        Self::set_data(this, Self::data(this).with_embedder_field_count(count));
    }

    #[inline]
    pub unsafe fn immutable_proto(this: *const Self) -> bool { Self::data(this).is_immutable_prototype() }

    #[inline]
    pub unsafe fn set_immutable_proto(this: *mut Self, immutable: bool) {
        Self::set_data(this, Self::data(this).with_is_immutable_prototype(immutable));
    }

    #[inline]
    pub unsafe fn code_like(this: *const Self) -> bool { Self::data(this).is_code_kind() }

    #[inline]
    pub unsafe fn set_code_like(this: *mut Self, is_code_like: bool) {
        Self::set_data(this, Self::data(this).with_is_code_kind(is_code_like));
    }
}

impl FunctionTemplateInfo {
    #[inline]
    pub unsafe fn IsTemplateFor_Tagged_JSObject(this: *const Self, object: Tagged_JSObject) -> bool {
        Self::IsTemplateFor(this, HeapObject::map(&raw const (*object.op_arrow()).base.base))
    }
}

impl TemplateInfo {
    #[inline]
    pub unsafe fn template_info_flags(this: *const Self) -> TemplateInfo_Flags { (*this).template_info_flags_.load() }

    #[inline]
    pub unsafe fn set_template_info_flags(this: *mut Self, value: TemplateInfo_Flags) {
        internal_SmiBitFieldMember_Flags_ae3b6::store(&raw mut (*this).template_info_flags_, value);
    }

    #[inline]
    pub unsafe fn is_cacheable(this: *const Self) -> bool { Self::template_info_flags(this).is_cacheable() }

    #[inline]
    pub unsafe fn set_is_cacheable(this: *mut Self, is_cacheable: bool) {
        Self::set_template_info_flags(this, Self::template_info_flags(this).with_is_cacheable(is_cacheable));
    }

    #[inline]
    pub unsafe fn should_promote_to_read_only(this: *const Self) -> bool {
        Self::template_info_flags(this).should_promote_to_read_only()
    }

    #[inline]
    pub unsafe fn set_should_promote_to_read_only(this: *mut Self, should_promote_to_read_only: bool) {
        Self::set_template_info_flags(
            this,
            Self::template_info_flags(this).with_should_promote_to_read_only(should_promote_to_read_only),
        );
    }

    #[inline]
    pub unsafe fn serial_number(this: *const Self) -> u32 { Self::template_info_flags(this).serial_number() }

    #[inline]
    pub unsafe fn set_serial_number(this: *mut Self, value: u32) {
        Self::set_template_info_flags(this, Self::template_info_flags(this).with_serial_number(value));
    }

    #[inline]
    pub unsafe fn GetHash(this: *const Self) -> u32 { SmiHash32(Self::serial_number(this)) }
}

impl FunctionTemplateInfo {
    #[inline]
    pub unsafe fn class_name(this: *const Self) -> Tagged_Union_String__Undefined { (*this).class_name_.load() }

    #[inline]
    pub unsafe fn set_class_name(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::store(
            &raw mut (*this).class_name_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn interface_name(this: *const Self) -> Tagged_Union_String__Undefined { (*this).interface_name_.load() }

    #[inline]
    pub unsafe fn set_interface_name(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::store(
            &raw mut (*this).interface_name_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn signature(this: *const Self) -> Tagged_24bc { (*this).signature_.load() }

    #[inline]
    pub unsafe fn set_signature(this: *mut Self, value: Tagged_24bc, mode: WriteBarrierMode) {
        TaggedMember_42ea::store(&raw mut (*this).signature_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn rare_data(this: *const Self, tag: AcquireLoadTag) -> Tagged_17a2 {
        TaggedMember_993a::Acquire_Load(&raw const (*this).rare_data_)
    }

    #[inline]
    pub unsafe fn set_rare_data(this: *mut Self, value: Tagged_17a2, tag: ReleaseStoreTag, mode: WriteBarrierMode) {
        TaggedMember_993a::Release_Store(&raw mut (*this).rare_data_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> Tagged_99d4 { (*this).shared_function_info_.load() }

    #[inline]
    pub unsafe fn set_shared_function_info(this: *mut Self, value: Tagged_99d4, mode: WriteBarrierMode) {
        TaggedMember_3d82::store(&raw mut (*this).shared_function_info_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn cached_property_name(this: *const Self) -> Tagged_Object { (*this).cached_property_name_.load() }

    #[inline]
    pub unsafe fn set_cached_property_name(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(
            &raw mut (*this).cached_property_name_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn callback_data(this: *const Self, tag: AcquireLoadTag) -> Tagged_Object {
        TaggedMember_Object::Acquire_Load(&raw const (*this).callback_data_)
    }

    #[inline]
    pub unsafe fn set_callback_data(
        this: *mut Self,
        value: Tagged_Object,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Object::Release_Store(
            &raw mut (*this).callback_data_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i16 { (*this).length_ }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: i16) { (*this).length_ = value; }

    #[inline]
    pub unsafe fn instance_type(this: *const Self) -> InstanceType { (*this).instance_type_ }

    #[inline]
    pub unsafe fn set_instance_type(this: *mut Self, value: InstanceType) { (*this).instance_type_ = value; }

    #[inline]
    pub unsafe fn exception_context(this: *const Self) -> u32 { (*this).exception_context_ }

    #[inline]
    pub unsafe fn set_exception_context(this: *mut Self, value: u32) { (*this).exception_context_ = value; }
}

impl ObjectTemplateInfo {
    #[inline]
    pub unsafe fn constructor(this: *const Self) -> Tagged_24bc { (*this).constructor_.load() }

    #[inline]
    pub unsafe fn set_constructor(this: *mut Self, value: Tagged_24bc, mode: WriteBarrierMode) {
        TaggedMember_42ea::store(&raw mut (*this).constructor_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> ObjectTemplateInfo_Flags { (*this).data_.load() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: ObjectTemplateInfo_Flags) {
        internal_SmiBitFieldMember_Flags_cb3ee::store(&raw mut (*this).data_, value);
    }
}

impl DictionaryTemplateInfo {
    #[inline]
    pub unsafe fn property_names(this: *const Self) -> Tagged_FixedArray { (*this).property_names_.load() }

    #[inline]
    pub unsafe fn set_property_names(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).property_names_, &raw mut (*this).base.base, value, mode);
    }
}

impl TemplateInfoWithProperties {
    #[inline]
    pub unsafe fn number_of_properties(this: *const Self) -> i32 { (*this).number_of_properties_.load().value() }

    #[inline]
    pub unsafe fn set_number_of_properties(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).number_of_properties_,
            &raw mut (*this).base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn property_list(this: *const Self) -> Tagged_Union_ArrayList_Undefined { (*this).property_list_.load() }

    #[inline]
    pub unsafe fn set_property_list(this: *mut Self, value: Tagged_Union_ArrayList_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_ArrayList_Undefined::store(
            &raw mut (*this).property_list_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn property_accessors(this: *const Self) -> Tagged_Union_ArrayList_Undefined {
        (*this).property_accessors_.load()
    }

    #[inline]
    pub unsafe fn set_property_accessors(
        this: *mut Self,
        value: Tagged_Union_ArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_ArrayList_Undefined::store(
            &raw mut (*this).property_accessors_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl FunctionTemplateInfo {
    pub unsafe fn HasInstanceType(this: *mut Self) -> bool {
        Self::instance_type(this) as i32 != Self::kNoJSApiObjectType
    }

    pub unsafe fn GetOrCreateSharedFunctionInfo(
        isolate: *mut Isolate,
        info: DirectHandle_FunctionTemplateInfo,
        maybe_name: MaybeDirectHandle_Name,
    ) -> Handle_SharedFunctionInfo {
        let current_info = Tagged_Object::new_TaggedImpl_1_usize(
            Self::shared_function_info(info.op_arrow().op_arrow().op_arrow()).base.base,
        );
        if IsSharedFunctionInfo(current_info) {
            return handle_SharedFunctionInfo(
                Cast_SharedFunctionInfo_Object_Tagged(current_info, SourceLocation::CurrentIfDebug()),
                isolate,
            );
        }
        let mut name = DirectHandle_Name::new();
        let mut name_string = DirectHandle_String_::new();
        if maybe_name.ToHandle_Name(&raw mut name) && IsString_Tagged_HeapObject(name.op_deref().base) {
            name_string = Cast_String__Name_DirectHandle(name, SourceLocation::CurrentIfDebug());
        } else if IsString_Tagged_HeapObject(Self::class_name(info.op_arrow().op_arrow().op_arrow()).base) {
            name_string = direct_handle_String_(
                Cast_String__c240(
                    Self::class_name(info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        } else {
            name_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        let mut function_kind: FunctionKind = 0;
        if Self::remove_prototype(info.op_arrow().op_arrow().op_arrow()) {
            function_kind = function_kind::kConciseMethod;
        } else {
            function_kind = function_kind::kNormalFunction;
        }
        let sfi = Factory::NewSharedFunctionInfoForApiFunction(
            Isolate::factory(isolate),
            MaybeDirectHandle_String_::new_String__DirectHandle_String_(name_string),
            info,
            function_kind,
        );
        Self::set_shared_function_info(
            info.op_arrow().op_arrow().op_arrow(),
            Tagged_99d4::new_SharedFunctionInfo(sfi.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
        sfi
    }

    pub unsafe fn IsTemplateFor(this: *const Self, map: Tagged_Map) -> bool {
        // There is a constraint on the object; check.
        if !IsJSObjectMap(map) {
            return false;
        }
        // Fetch the constructor function of the object.
        let cons_obj = Map::GetConstructor(map.op_arrow());
        let mut type_ = Tagged_Object::new();
        if IsJSFunction(cons_obj) {
            let fun = Cast_JSFunction_Object_Tagged(cons_obj, SourceLocation::CurrentIfDebug());
            if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(fun.op_arrow()).op_arrow()) {
                return false;
            }
            Tagged_Object::op_assign(
                &raw mut type_,
                SharedFunctionInfo::api_func_data(JSFunction::shared(fun.op_arrow()).op_arrow()).base.base,
            );
        } else if IsFunctionTemplateInfo(cons_obj) {
            Tagged_Object::op_assign(&raw mut type_, Cast_0593(cons_obj, SourceLocation::CurrentIfDebug()).base.base);
        } else {
            return false;
        }
        // Iterate through the chain of inheriting function templates to
        // see if the required one occurs.
        while IsFunctionTemplateInfo(type_) {
            if op_eq_TaggedImpl_1_usize(type_.base, &raw const (*this).base.base.base) {
                return true;
            }
            Tagged_Object::op_assign(
                &raw mut type_,
                Self::GetParentTemplate(Cast_0593(type_, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
            );
        }
        // Didn't find the required type in the inheritance chain.
        false
    }

    pub unsafe fn IsLeafTemplateForApiObject(this: *const Self, object: Tagged_Object) -> bool {
        if !IsJSApiObject(object) {
            return false;
        }
        let mut result: bool = false;
        let map = HeapObject::map(Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow());
        let constructor_obj = Map::GetConstructor(map.op_arrow());
        if IsJSFunction(constructor_obj) {
            let fun = Cast_JSFunction_Object_Tagged(constructor_obj, SourceLocation::CurrentIfDebug());
            result = op_eq(
                &raw const (*this).base.base.base,
                SharedFunctionInfo::api_func_data(JSFunction::shared(fun.op_arrow()).op_arrow()).base.base,
            );
        } else if IsFunctionTemplateInfo(constructor_obj) {
            result = op_eq(&raw const (*this).base.base.base, constructor_obj.base);
        }
        result
    }

    // static
    pub unsafe fn SealAndPrepareForPromotionToReadOnly(isolate: *mut Isolate, info: DirectHandle_FunctionTemplateInfo) {
        if TemplateInfo::should_promote_to_read_only(&raw const (*info.op_arrow().op_arrow().op_arrow()).base.base) {
            return;
        }
        rt::check!(
            !HeapLayout::InReadOnlySpace(info.op_deref().base),
            V8_Fatal,
            c"!HeapLayout::InReadOnlySpace(*info)"
        );
        TemplateInfo::EnsureHasSerialNumber(&raw mut (*info.op_arrow().op_arrow().op_arrow()).base.base, isolate);
        Self::GetOrCreateSharedFunctionInfo(
            isolate,
            info,
            MaybeDirectHandle_Name::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
        );
        TemplateInfo::set_should_promote_to_read_only(
            &raw mut (*info.op_arrow().op_arrow().op_arrow()).base.base,
            true,
        );
        Self::set_published(info.op_arrow().op_arrow().op_arrow(), true);
    }

    // static
    pub unsafe fn AllocateFunctionTemplateRareData(
        isolate: *mut Isolate,
        function_template_info: DirectHandle_FunctionTemplateInfo,
    ) -> Tagged_FunctionTemplateRareData {
        let rare_data =
            FactoryBase_Factory::NewFunctionTemplateRareData(Isolate::factory(isolate) as *mut FactoryBase_Factory);
        Self::set_rare_data(
            function_template_info.op_arrow().op_arrow().op_arrow(),
            Tagged_17a2::new_FunctionTemplateRareData(rare_data.op_deref()),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        rare_data.op_deref()
    }

    pub unsafe fn TryGetCachedPropertyName(isolate: *mut Isolate, mut getter: Tagged_Object) -> optional_Tagged_Name {
        if !IsFunctionTemplateInfo(getter) {
            if !IsJSFunction(getter) {
                return optional_Tagged_Name::new();
            }
            let info =
                JSFunction::shared(Cast_JSFunction_Object_Tagged(getter, SourceLocation::CurrentIfDebug()).op_arrow());
            if !SharedFunctionInfo::IsApiFunction(info.op_arrow()) {
                return optional_Tagged_Name::new();
            }
            Tagged_Object::op_assign(&raw mut getter, SharedFunctionInfo::api_func_data(info.op_arrow()).base.base);
        }
        // Check if the accessor uses a cached property.
        let maybe_name = Self::cached_property_name(Cast_0593(getter, SourceLocation::CurrentIfDebug()).op_arrow());
        if IsTheHole(maybe_name) {
            return optional_Tagged_Name::new();
        }
        optional_Tagged_Name::new_Tagged_Name_0(Cast_Name_Object_Tagged(maybe_name, SourceLocation::CurrentIfDebug()))
    }

    pub unsafe fn GetCFunctionsCount(this: *const Self) -> u32 {
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*Cast_FixedArray_FixedArray_Tagged(
                Self::GetCFunctionOverloads(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow())
            .base
            .base,
        ))
    }

    pub unsafe fn GetCFunction(this: *const Self, index: u32) -> CFunctionWithSignature {
        let c_function = Foreign::foreign_address_81(
            Cast_Foreign_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    Cast_FixedArray_FixedArray_Tagged(
                        Self::GetCFunctionOverloads(this),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    index,
                ),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ) as *const CFunction;
        CFunctionWithSignature::new((*c_function).GetAddress() as usize, (*c_function).GetTypeInfo())
    }
}

impl ObjectTemplateInfo {
    // static
    pub unsafe fn SealAndPrepareForPromotionToReadOnly(isolate: *mut Isolate, info: DirectHandle_ObjectTemplateInfo) {
        if TemplateInfo::should_promote_to_read_only(&raw const (*info.op_arrow().op_arrow().op_arrow()).base.base) {
            return;
        }
        rt::check!(
            !HeapLayout::InReadOnlySpace(info.op_deref().base),
            V8_Fatal,
            c"!HeapLayout::InReadOnlySpace(*info)"
        );
        TemplateInfo::EnsureHasSerialNumber(&raw mut (*info.op_arrow().op_arrow().op_arrow()).base.base, isolate);
        TemplateInfo::set_should_promote_to_read_only(
            &raw mut (*info.op_arrow().op_arrow().op_arrow()).base.base,
            true,
        );
    }
}

impl DictionaryTemplateInfo {
    // static
    pub unsafe fn Create(
        isolate: *mut Isolate,
        names: *const span_const_string_view,
    ) -> DirectHandle_DictionaryTemplateInfo {
        let property_names = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            (*names).size() as u32,
            allocation_type::kOld,
            AllocationHint::new(),
        ));
        let mut index: i32 = 0;
        let mut unused_array_index: u32 = 0;
        for name in rt::each((*names).begin().__i_, (*names).end().__i_) {
            let internalized_name = DirectHandle_String_::new_InternalizedString(
                FactoryBase_Factory::InternalizeString(Isolate::factory(isolate) as *mut FactoryBase_Factory, *name),
            );
            rt::check!(
                !String_::AsArrayIndex(internalized_name.op_arrow().op_arrow().op_arrow(), &raw mut unused_array_index),
                V8_Fatal,
                c"!internalized_name->AsArrayIndex(&unused_array_index)"
            );
            TaggedArrayBase_FixedArray_Object::set(
                property_names.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                index as u32,
                Tagged_Object::new_TaggedImpl_1_usize(internalized_name.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            index = index.wrapping_add(1);
        }
        Factory::NewDictionaryTemplateInfo(Isolate::factory(isolate), property_names)
    }
}

pub unsafe fn CreateSlowJSObjectWithProperties(
    isolate: *mut Isolate,
    property_names: DirectHandle_FixedArray,
    property_values: *const span_MaybeLocal_Value,
    num_properties_set: i32,
) -> DirectHandle_JSObject {
    let object = DirectHandle_JSObject::new_JSObject(Factory::NewSlowJSObjectFromMap_i32(
        Isolate::factory(isolate),
        DirectHandle_Map::new_Map(Isolate::slow_object_with_object_prototype_map(isolate)),
        num_properties_set,
        allocation_type::kYoung,
        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mut properties = handle_NameDictionary(
        Cast_NameDictionary_9df1(
            JSReceiver::raw_properties_or_hash(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut i: i32 = 0;
    while i < (*property_values).size() as i32 {
        'next: {
            let mut property_value = Local_Value::new();
            if !MaybeLocal_Value::ToLocal_Value((*property_values).op_index(i as usize), &raw mut property_value) {
                break 'next;
            }
            properties = BaseNameDictionary_NameDictionary_b017::Add_Handle(
                isolate,
                properties,
                DirectHandle_Name::new_String_(Cast_String__Object_Handle(
                    handle_Object(
                        TaggedArrayBase_FixedArray_Object::get(
                            property_names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i as u32,
                        ),
                        isolate,
                    ),
                    SourceLocation::CurrentIfDebug(),
                )),
                Utils::OpenDirectHandle_Data_ptr(
                    Local_Value::op_deref(&raw const property_value) as *const Data,
                    false,
                ),
                PropertyDetails::Empty(property_cell_type::kNoCell),
                std::ptr::null_mut::<InternalIndex>(),
            )
            .ToHandleChecked();
        }
        i = i.wrapping_add(1);
    }
    JSReceiver::set_raw_properties_or_hash(
        object.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
        Tagged_1f9b::new_NameDictionary(properties.op_deref()),
        UPDATE_WRITE_BARRIER,
    );
    object
}

impl DictionaryTemplateInfo {
    // static
    pub unsafe fn NewInstance(
        context: DirectHandle_NativeContext,
        self_: DirectHandle_DictionaryTemplateInfo,
        property_values: *const span_MaybeLocal_Value,
    ) -> DirectHandle_JSObject {
        let isolate = Isolate::Current();
        let property_names = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
            Self::property_names(self_.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        let property_names_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*property_names.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let _cmp = CmpEQImpl_u32_usize(property_names_len, (*property_values).size());
        rt::check!(_cmp, V8_Fatal, c"property_names_len == property_values.size()");
        let num_properties_set = count_if_0785(
            (*property_values).begin(),
            (*property_values).end(),
            DictionaryTemplateInfo_NewInstance_Lambda { _empty: 0 },
        ) as u32;
        if num_properties_set > JSObject::kMaxInObjectProperties as u32 {
            return CreateSlowJSObjectWithProperties(
                isolate,
                property_names,
                property_values,
                num_properties_set as i32,
            );
        }
        let can_use_map_cache: bool = num_properties_set == property_names_len;
        let mut maybe_cached_map = MaybeDirectHandle_Map::new();
        if can_use_map_cache {
            maybe_cached_map =
                MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(TemplateInfo::ProbeInstantiationsCache_Map(
                    isolate,
                    context,
                    DirectHandle_TemplateInfo::new_DictionaryTemplateInfo(self_),
                    template_info_caching_mode::kUnlimited,
                ));
        }
        let mut cached_map = DirectHandle_Map::new();
        if can_use_map_cache && maybe_cached_map.ToHandle_Map(&raw mut cached_map) {
            let mut can_use_cached_map: bool = !Map::is_deprecated(cached_map.op_arrow().op_arrow().op_arrow());
            if can_use_cached_map {
                // Verify that the cached map can be reused.
                let descriptors = handle_DescriptorArray(
                    Map::instance_descriptors(cached_map.op_arrow().op_arrow().op_arrow()),
                    isolate,
                );
                let mut i: i32 = 0;
                while i < (*property_values).size() as i32 {
                    let value = Utils::OpenDirectHandle_Data_ptr(
                        Local_Value::op_deref(&MaybeLocal_Value::ToLocalChecked(
                            (*property_values).op_index(i as usize),
                        )) as *const Data,
                        false,
                    );
                    let descriptor = InternalIndex::new(i as usize);
                    let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow(), descriptor);
                    if !Object::FitsRepresentation(value.op_deref(), details.representation(), true)
                        || !FieldType::NowContains_DirectHandle_Object(
                            DescriptorArray::GetFieldType(descriptors.op_arrow().op_arrow(), descriptor),
                            value,
                        )
                    {
                        can_use_cached_map = false;
                        break;
                    }
                    // Double representation means mutable heap number. In this case we need
                    // to allocate a new heap number to put in the dictionary.
                    if details.representation().Equals(Representation::Double()) {
                        // We allowed coercion in `FitsRepresentation` above which means that
                        // we may deal with a Smi here.
                        *(*property_values).op_index(i as usize) = MaybeLocal_Value::new_Number(ToApiHandle_Number(
                            DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                                Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
                                    value.op_deref(),
                                    SourceLocation::CurrentIfDebug(),
                                )),
                            )),
                        ));
                    }
                    i = i.wrapping_add(1);
                }
                if can_use_cached_map {
                    rt::check!(
                        !Map::is_deprecated(cached_map.op_arrow().op_arrow().op_arrow()),
                        V8_Fatal,
                        c"!cached_map->is_deprecated()"
                    );
                    let _cmp = CmpEQImpl_e869(
                        Context::object_function_prototype(context.op_arrow().op_arrow().op_arrow() as *const Context),
                        Map::prototype(cached_map.op_arrow().op_arrow().op_arrow()),
                    );
                    rt::check!(_cmp, V8_Fatal, c"context->object_function_prototype() == cached_map->prototype()");
                    let object = Factory::NewJSObjectFromMap(
                        Isolate::factory(isolate),
                        cached_map,
                        allocation_type::kYoung,
                        MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                    );
                    let mut i: i32 = 0;
                    while i < (*property_values).size() as i32 {
                        let mut property_value =
                            MaybeLocal_Value::ToLocalChecked((*property_values).op_index(i as usize));
                        let value = Utils::OpenDirectHandle_Data_ptr(
                            Local_Value::op_deref(&raw const property_value) as *const Data,
                            false,
                        );
                        let index = FieldIndex::ForPropertyIndex(cached_map.op_deref(), i, Representation::Tagged());
                        JSObject::FastPropertyAtPut(
                            object.op_arrow().op_arrow(),
                            index,
                            value.op_deref(),
                            SKIP_WRITE_BARRIER,
                        );
                        i = i.wrapping_add(1);
                    }
                    return DirectHandle_JSObject::new_JSObject(object);
                }
            }
            // A cached map was either deprecated or the descriptors changed in
            // incompatible ways. We clear the cached map and continue with the generic
            // path.
            TemplateInfo::UncacheTemplateInstantiation(
                isolate,
                context,
                DirectHandle_TemplateInfo::new_DictionaryTemplateInfo(self_),
                template_info_caching_mode::kUnlimited,
            );
        }
        // General case: We either don't have a cached map, or it is unusable for the
        // values provided.
        let mut current_map = DirectHandle_Map::new_Map(Factory::ObjectLiteralMapFromCache(
            Isolate::factory(isolate),
            context,
            num_properties_set as i32,
        ));
        let object = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            current_map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut current_property_index: i32 = 0;
        let mut i: i32 = 0;
        while i < (*property_values).size() as i32 {
            'next: {
                let mut property_value = Local_Value::new();
                if !MaybeLocal_Value::ToLocal_Value((*property_values).op_index(i as usize), &raw mut property_value) {
                    break 'next;
                }
                let name = Cast_String__Object_Handle(
                    handle_Object(
                        TaggedArrayBase_FixedArray_Object::get(
                            property_names.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                            i as u32,
                        ),
                        isolate,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let value = Utils::OpenDirectHandle_Data_ptr(
                    Local_Value::op_deref(&raw const property_value) as *const Data,
                    false,
                );
                let attributes: PropertyAttributes = NONE;
                let constness: PropertyConstness = property_constness::kConst;
                current_map = Map::TransitionToDataProperty(
                    isolate,
                    current_map,
                    DirectHandle_Name::new_String_(name),
                    value,
                    attributes,
                    constness,
                    store_origin::kNamed,
                );
                if Map::is_dictionary_map(current_map.op_arrow().op_arrow().op_arrow()) {
                    return CreateSlowJSObjectWithProperties(
                        isolate,
                        property_names,
                        property_values,
                        num_properties_set as i32,
                    );
                }
                JSObject::MigrateToMap(isolate, object, current_map, 0);
                let details = Map::GetLastDescriptorDetails(current_map.op_arrow().op_arrow().op_arrow());
                JSObject::WriteToField(
                    object.op_arrow().op_arrow().op_arrow(),
                    InternalIndex::new(current_property_index as usize),
                    details,
                    value.op_deref(),
                );
                current_property_index = current_property_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if can_use_map_cache {
            TemplateInfo::CacheTemplateInstantiation(
                isolate,
                context,
                DirectHandle_TemplateInfo::new_DictionaryTemplateInfo(self_),
                template_info_caching_mode::kUnlimited,
                DirectHandle_Object::new_Map_DirectHandle_Map(direct_handle_Map(
                    HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
                    isolate,
                )),
            );
        }
        object
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateInfo_NewInstance_Lambda {
    pub _empty: u8,
}

impl DictionaryTemplateInfo_NewInstance_Lambda {
    #[inline]
    pub unsafe fn call_MaybeLocal_Value(this: *const Self, maybe_value: MaybeLocal_Value) -> bool {
        !maybe_value.IsEmpty()
    }
}

impl TemplateInfo {
    // static
    pub unsafe fn ProbeInstantiationsCache(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        info: DirectHandle_TemplateInfo,
        caching_mode: TemplateInfo_CachingMode,
    ) -> MaybeHandle_Object {
        let serial_number = Self::serial_number(info.op_arrow().op_arrow().op_arrow());
        if serial_number == Self::kUninitializedSerialNumber as u32 {
            return MaybeHandle_Object::new();
        }
        if serial_number < Self::kFastTemplateInstantiationsCacheSize as u32 {
            let fast_cache = Context::fast_template_instantiations_cache(
                native_context.op_arrow().op_arrow().op_arrow() as *const Context,
            );
            let object = TaggedArrayBase_FixedArray_Object::get(
                fast_cache.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                serial_number,
            );
            if IsTheHole(object) {
                return MaybeHandle_Object::new();
            }
            return MaybeHandle_Object::new_Object(handle_Object(object, isolate));
        }
        let cache = Context::slow_template_instantiations_cache(
            native_context.op_arrow().op_arrow().op_arrow() as *const Context
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        // Instead of detouring via Object::GetHash() load the hash directly.
        let hash = Self::GetHash(info.op_arrow().op_arrow().op_arrow());
        let entry = HashTable_0777::FindEntry(
            &raw mut (*cache.op_arrow()).base.base,
            roots,
            DirectHandle_Object::new_TemplateInfo(info),
            hash as i32,
        );
        if entry.is_found() {
            return MaybeHandle_Object::new_Object(handle_Object(
                ObjectHashTableBase_9f5f::ValueAt(cache.op_arrow() as *mut ObjectHashTableBase_9f5f, entry),
                isolate,
            ));
        }
        MaybeHandle_Object::new()
    }

    // static
    pub unsafe fn CacheTemplateInstantiation(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        info: DirectHandle_TemplateInfo,
        caching_mode: TemplateInfo_CachingMode,
        object: DirectHandle_Object,
    ) {
        let serial_number = Self::EnsureHasSerialNumber(info.op_arrow().op_arrow().op_arrow(), isolate);
        if serial_number < Self::kFastTemplateInstantiationsCacheSize as u32 {
            let fast_cache = handle_FixedArray(
                Context::fast_template_instantiations_cache(
                    native_context.op_arrow().op_arrow().op_arrow() as *const Context
                ),
                isolate,
            );
            TaggedArrayBase_FixedArray_Object::set(
                fast_cache.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                serial_number,
                object.op_deref(),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            return;
        }
        let cache = handle_EphemeronHashTable(
            Context::slow_template_instantiations_cache(
                native_context.op_arrow().op_arrow().op_arrow() as *const Context
            ),
            isolate,
        );
        if caching_mode == template_info_caching_mode::kUnlimited
            || HashTableBase::NumberOfElements(&raw const (*cache.op_arrow().op_arrow()).base.base.base)
                < Self::kMaxTemplateInstantiationsCacheSize as u32
        {
            let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
            // Instead of detouring via Object::GetHash() load the hash directly.
            let hash = Self::GetHash(info.op_arrow().op_arrow().op_arrow());
            let new_cache = ObjectHashTableBase_9f5f::Put_i32(
                isolate,
                cache,
                DirectHandle_Object::new_TemplateInfo(info),
                object,
                hash as i32,
            );
            if new_cache.op_deref().base.base.op_ne_1_usize(cache.op_deref().base.base) {
                Context::set_slow_template_instantiations_cache(
                    native_context.op_arrow().op_arrow().op_arrow() as *mut Context,
                    new_cache.op_deref(),
                );
            }
        }
    }

    // static
    pub unsafe fn UncacheTemplateInstantiation(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        info: DirectHandle_TemplateInfo,
        caching_mode: TemplateInfo_CachingMode,
    ) {
        let serial_number = Self::serial_number(info.op_arrow().op_arrow().op_arrow()) as i32;
        if serial_number == Self::kUninitializedSerialNumber {
            return;
        }
        if serial_number < Self::kFastTemplateInstantiationsCacheSize {
            let fast_cache = Context::fast_template_instantiations_cache(
                native_context.op_arrow().op_arrow().op_arrow() as *const Context,
            );
            TaggedArrayBase_FixedArray_Object::set(
                fast_cache.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                serial_number as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
                ),
                SKIP_WRITE_BARRIER,
            );
            return;
        }
        let cache = handle_EphemeronHashTable(
            Context::slow_template_instantiations_cache(
                native_context.op_arrow().op_arrow().op_arrow() as *const Context
            ),
            isolate,
        );
        // Instead of detouring via Object::GetHash() load the hash directly.
        let hash = Self::GetHash(info.op_arrow().op_arrow().op_arrow());
        let mut was_present: bool = false;
        let new_cache = ObjectHashTableBase_9f5f::Remove_i32(
            isolate,
            cache,
            DirectHandle_Object::new_TemplateInfo(info),
            &raw mut was_present,
            hash as i32,
        );
        if !new_cache.base.is_identical_to(cache.base) {
            Context::set_slow_template_instantiations_cache(
                native_context.op_arrow().op_arrow().op_arrow() as *mut Context,
                new_cache.op_deref(),
            );
        }
    }
}

impl FunctionTemplateInfo {
    pub unsafe fn BreakAtEntry(this: *mut Self, isolate: *mut Isolate) -> bool {
        let maybe_shared = Tagged_Object::new_TaggedImpl_1_usize(Self::shared_function_info(this).base.base);
        if IsSharedFunctionInfo(maybe_shared) {
            let shared = Cast_SharedFunctionInfo_Object_Tagged(maybe_shared, SourceLocation::CurrentIfDebug());
            return SharedFunctionInfo::BreakAtEntry(shared.op_arrow(), isolate);
        }
        false
    }
}

impl TemplateInfo {
    pub unsafe fn EnsureHasSerialNumber(this: *mut Self, isolate: *mut Isolate) -> u32 {
        let mut serial_number = Self::serial_number(this);
        if serial_number == Self::kUninitializedSerialNumber as u32 {
            rt::check!(
                !HeapLayout::InReadOnlySpace(Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject)),
                V8_Fatal,
                c"!HeapLayout::InReadOnlySpace(this)"
            );
            serial_number = Heap::GetNextTemplateSerialNumber(Isolate::heap(isolate));
            Self::set_serial_number(this, serial_number);
        }
        serial_number
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFunctionWithSignature {
    pub address: usize,
    pub signature: *const CFunctionInfo,
}

impl CFunctionWithSignature {
    #[inline]
    pub unsafe fn new(address: usize, signature: *const CFunctionInfo) -> Self { Self { address, signature } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfo {
    pub base: HeapObject,
    pub template_info_flags_: internal_SmiBitFieldMember_Flags_ae3b6,
}

impl TemplateInfo {
    pub const kFastTemplateInstantiationsCacheSize: i32 = 1 * KB;

    // While we could grow the cache until we run out of memory, we put
    // a limit on it anyway to not crash for embedders that re-create templates
    // instead of caching them.
    pub const kMaxTemplateInstantiationsCacheSize: i32 = 1 * MB;

    // Initial serial number value.
    pub const kUninitializedSerialNumber: i32 = 0;

    // Serial numbers less than this must not be reused.
    pub const kFirstNonUniqueSerialNumber: i32 = Self::kFastTemplateInstantiationsCacheSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_5a5d3,
}

impl TemplateInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_5a5d3::new(p1) } }

    #[inline]
    pub unsafe fn is_cacheable(self) -> bool { self.base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn with_is_cacheable(self, value: bool) -> Self { self.base.with_BitField_bool_0_1(value) }

    #[inline]
    pub unsafe fn should_promote_to_read_only(self) -> bool { self.base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn with_should_promote_to_read_only(self, value: bool) -> Self {
        self.base.with_BitField_bool_1_1(value)
    }

    #[inline]
    pub unsafe fn serial_number(self) -> u32 { self.base.get_BitField_u32_2_29() }

    #[inline]
    pub unsafe fn with_serial_number(self, value: u32) -> Self { self.base.with_BitField_u32_2_29(value) }
}

// Whether or not to cache every instance: when we materialize a getter or
// setter from an lazy AccessorPair, we rely on this cache to be able to
// always return the same getter or setter. However, objects will be cloned
// anyways, so it's not observable if we didn't cache an instance.
// Furthermore, a badly behaved embedder might create an unlimited number of
// objects, so we limit the cache for those cases.
pub type TemplateInfo_CachingMode = i32;
pub mod template_info_caching_mode {
    pub const kLimited: i32 = 0;
    pub const kUnlimited: i32 = 1;
}

impl TemplateInfo {
    #[inline]
    pub unsafe fn ProbeInstantiationsCache_JSObject(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        info: DirectHandle_TemplateInfo,
        caching_mode: TemplateInfo_CachingMode,
    ) -> MaybeHandle_JSObject {
        Cast_JSObject_Object_MaybeHandle(
            Self::ProbeInstantiationsCache(isolate, native_context, info, caching_mode),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn ProbeInstantiationsCache_Map(
        isolate: *mut Isolate,
        native_context: DirectHandle_NativeContext,
        info: DirectHandle_TemplateInfo,
        caching_mode: TemplateInfo_CachingMode,
    ) -> MaybeHandle_Map {
        Cast_Map_Object_MaybeHandle(
            Self::ProbeInstantiationsCache(isolate, native_context, info, caching_mode),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfoWithProperties {
    pub base: TemplateInfo,
    pub number_of_properties_: TaggedMember_Smi,
    pub property_list_: TaggedMember_Union_ArrayList_Undefined,
    pub property_accessors_: TaggedMember_Union_ArrayList_Undefined,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateRareData {
    pub base: Struct,
    pub prototype_template_: TaggedMember_bd01,
    pub prototype_provider_template_: TaggedMember_8eba,
    pub parent_template_: TaggedMember_8eba,
    pub named_property_handler_: TaggedMember_Union_Undefined_InterceptorInfo,
    pub indexed_property_handler_: TaggedMember_Union_Undefined_InterceptorInfo,
    pub instance_template_: TaggedMember_bd01,
    pub instance_call_handler_: TaggedMember_8eba,
    pub access_check_info_: TaggedMember_Union_Undefined_AccessCheckInfo,
    pub c_function_overloads_: TaggedMember_FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfo {
    pub base: TemplateInfoWithProperties,
    pub class_name_: TaggedMember_Union_String__Undefined,
    pub interface_name_: TaggedMember_Union_String__Undefined,
    pub signature_: TaggedMember_42ea,
    pub rare_data_: TaggedMember_993a,
    pub shared_function_info_: TaggedMember_3d82,
    pub cached_property_name_: TaggedMember_Object,
    pub callback_data_: TaggedMember_Object,
    pub flag_: __Cr_atomic_Flags_3ab3e,
    pub length_: i16,
    pub instance_type_: InstanceType,
    pub exception_context_: u32,
    pub callback_: ExternalPointerMember_58_58,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_9da9f,
}

impl FunctionTemplateInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_9da9f::new(p1) } }

    #[inline]
    pub unsafe fn published(self) -> bool { self.base.get_BitField_bool_7_1() }

    #[inline]
    pub unsafe fn with_published(self, value: bool) -> Self { self.base.with_BitField_bool_7_1(value) }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_start(self) -> InstanceType {
        self.base.get_BitField_InstanceType_8_12()
    }

    #[inline]
    pub unsafe fn with_allowed_receiver_instance_type_range_start(self, value: InstanceType) -> Self {
        self.base.with_BitField_InstanceType_8_12(value)
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_end(self) -> InstanceType {
        self.base.get_BitField_InstanceType_20_12()
    }

    #[inline]
    pub unsafe fn with_allowed_receiver_instance_type_range_end(self, value: InstanceType) -> Self {
        self.base.with_BitField_InstanceType_20_12(value)
    }
}

impl FunctionTemplateInfo {
    #[inline]
    pub unsafe fn GetOrCreateSharedFunctionInfo_LocalIsolate_ptr(
        isolate: *mut LocalIsolate,
        info: DirectHandle_FunctionTemplateInfo,
        maybe_name: DirectHandle_Name,
    ) -> Handle_SharedFunctionInfo {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub const kNoJSApiObjectType: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplateInfo {
    pub base: TemplateInfoWithProperties,
    pub constructor_: TaggedMember_42ea,
    pub data_: internal_SmiBitFieldMember_Flags_cb3ee,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplateInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_32fe1,
}

impl ObjectTemplateInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_32fe1::new(p1) } }

    #[inline]
    pub unsafe fn is_immutable_prototype(self) -> bool { self.base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn with_is_immutable_prototype(self, value: bool) -> Self { self.base.with_BitField_bool_0_1(value) }

    #[inline]
    pub unsafe fn is_code_kind(self) -> bool { self.base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn with_is_code_kind(self, value: bool) -> Self { self.base.with_BitField_bool_1_1(value) }

    #[inline]
    pub unsafe fn embedder_field_count(self) -> i32 { self.base.get_BitField_i32_2_28() }

    #[inline]
    pub unsafe fn with_embedder_field_count(self, value: i32) -> Self { self.base.with_BitField_i32_2_28(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateInfo {
    pub base: TemplateInfo,
    pub property_names_: TaggedMember_FixedArray,
}
