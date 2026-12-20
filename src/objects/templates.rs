// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/templates-inl.h, src/objects/templates.cc, src/objects/templates.h

use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::{CFunction, CFunctionInfo};
use crate::include::v8_internal::{KB, MB, kCFunctionTag};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::Number;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_Flags_0_bec3c, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::span::{span_MaybeLocal_Value, span_const_string_view};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::{ToApiHandle, Utils};
use crate::src::base::bit_field::{
    BitField_InstanceType_20_12, BitField_InstanceType_8_12, BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1,
    BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1, BitField_i32_2_28,
    BitField_u32_2_29, base_kShift_0b8df, base_kShift_148a0, base_kShift_185f4, base_kShift_195f7, base_kShift_1b599,
    base_kShift_20d63, base_kShift_26d4c, base_kShift_41d33, base_kShift_aba77, base_kShift_e82a8,
};
use crate::src::base::logging::{CmpEQImpl_usize, V8_Fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AcquireLoadTag, AllocationHint, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, allocation_type, kAcquireLoad,
    kRelaxedLoad, kRelaxedStore, kReleaseStore, new_js_object_type, store_origin,
};
use crate::src::copies::base::logging::CmpEQImpl_e869;
use crate::src::copies::lib::__algorithm::count_if::count_if_0785;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_08df, DirectHandle_326b, DirectHandle_Union_Undefined_AccessCheckInfo,
    DirectHandle_Union_Undefined_InterceptorInfo, Handle, handle_Object,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_bf315, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{BaseNameDictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::foreign::Foreign;
use crate::src::objects::function_kind::{FunctionKind, function_kind};
use crate::src::objects::hash_table::{
    EphemeronHashTable, EphemeronHashTableShape, HashTable, HashTableBase, ObjectHashTableBase,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    AllocationWitness, HeapObject, IsFunctionTemplateInfo, IsJSApiObject, IsJSFunction, IsSharedFunctionInfo,
    IsString_Tagged_HeapObject, op_eq, op_eq_TaggedImpl_1_usize,
};
use crate::src::objects::instance_type::{InstanceType, IsJSObjectMap};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsTheHole, IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::property_details::{NONE, PropertyDetails, Representation, property_cell_type, property_constness};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_17a2, Tagged_24bc, Tagged_99d4, Tagged_HeapObject, Tagged_Object, Tagged_Union_ArrayList_Undefined,
    Tagged_Union_String__Undefined, Tagged_Union_Undefined_AccessCheckInfo, Tagged_Union_Undefined_InterceptorInfo,
    Tagged_afe1, Tagged_cc7d, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{
    SmiBitFieldMember, TaggedMember_3d82, TaggedMember_42ea, TaggedMember_8eba, TaggedMember_993a,
    TaggedMember_FixedArray, TaggedMember_Object, TaggedMember_Smi, TaggedMember_Union_ArrayList_Undefined,
    TaggedMember_Union_String__Undefined, TaggedMember_Union_Undefined_AccessCheckInfo,
    TaggedMember_Union_Undefined_InterceptorInfo, TaggedMember_bd01,
};
use crate::src::objects::union::{Union_Smi_b316, internal_Union_e13b5};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::sandbox::external_pointer::internal_ExternalPointerMember_231d9;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::utils::SmiHash32;

impl FunctionTemplateRareData {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).function_template_rare_data_map());
        TaggedMember_bd01::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).prototype_template_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_8eba::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).prototype_provider_template_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_8eba::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).parent_template_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Undefined_InterceptorInfo::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).named_property_handler_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Undefined_InterceptorInfo::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).indexed_property_handler_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_bd01::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).instance_template_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_8eba::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).instance_call_handler_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_Union_Undefined_AccessCheckInfo::internal_ctor_T_77_b5e59::<Undefined>(
            &raw mut (*this).access_check_info_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_FixedArray::ctor_FixedArray(
            &raw mut (*this).c_function_overloads_,
            AllocationWitness::roots(witness).empty_fixed_array(),
        );
    }

    #[inline]
    pub unsafe fn prototype_template(this: *const Self) -> Tagged_afe1 {
        (*this).prototype_template_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_prototype_template(this: *mut Self, value: Tagged_afe1, mode: WriteBarrierMode) {
        TaggedMember_bd01::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).prototype_template_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn prototype_provider_template(this: *const Self) -> Tagged_cc7d {
        (*this).prototype_provider_template_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_prototype_provider_template(this: *mut Self, value: Tagged_cc7d, mode: WriteBarrierMode) {
        TaggedMember_8eba::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).prototype_provider_template_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn parent_template(this: *const Self) -> Tagged_cc7d {
        (*this).parent_template_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_parent_template(this: *mut Self, value: Tagged_cc7d, mode: WriteBarrierMode) {
        TaggedMember_8eba::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).parent_template_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn named_property_handler(this: *const Self) -> Tagged_Union_Undefined_InterceptorInfo {
        (*this).named_property_handler_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_named_property_handler(
        this: *mut Self,
        value: Tagged_Union_Undefined_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_InterceptorInfo::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).named_property_handler_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn indexed_property_handler(this: *const Self) -> Tagged_Union_Undefined_InterceptorInfo {
        (*this).indexed_property_handler_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_indexed_property_handler(
        this: *mut Self,
        value: Tagged_Union_Undefined_InterceptorInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_InterceptorInfo::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).indexed_property_handler_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn instance_template(this: *const Self) -> Tagged_afe1 {
        (*this).instance_template_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_instance_template(this: *mut Self, value: Tagged_afe1, mode: WriteBarrierMode) {
        TaggedMember_bd01::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).instance_template_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn instance_call_handler(this: *const Self) -> Tagged_cc7d {
        (*this).instance_call_handler_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_instance_call_handler(this: *mut Self, value: Tagged_cc7d, mode: WriteBarrierMode) {
        TaggedMember_8eba::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).instance_call_handler_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn access_check_info(this: *const Self) -> Tagged_Union_Undefined_AccessCheckInfo {
        (*this).access_check_info_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_access_check_info(
        this: *mut Self,
        value: Tagged_Union_Undefined_AccessCheckInfo,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Undefined_AccessCheckInfo::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).access_check_info_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn c_function_overloads(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).c_function_overloads_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_c_function_overloads(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).c_function_overloads_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl FunctionTemplateInfo {
    // Begin flag bits ---------------------

    /// This FunctionTemplateInfo is just a storage for callback function and
    /// callback data for a callable ObjectTemplate object.
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn is_object_template_call_handler(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn set_is_object_template_call_handler(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .internal_with_bool_const_70_3af1f::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn has_side_effects(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn set_has_side_effects(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .internal_with_bool_const_70_3af1f::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn set_undetectable(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .internal_with_bool_const_70_3af1f::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn undetectable(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    /// If set, object instances created by this function requires access check.
    #[inline]
    pub unsafe fn needs_access_check(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.internal_get_const_64_fa84f::<3, { BitField_bool_3_1::base_kMask_5ca20 }>()
    }

    #[inline]
    pub unsafe fn set_needs_access_check(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .internal_with_bool_const_70_3af1f::<3, { BitField_bool_3_1::base_kMask_5ca20 }, { base_kShift_26d4c }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn read_only_prototype(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.internal_get_const_64_fa84f::<4, { BitField_bool_4_1::base_kMask_3af7d }>()
    }

    #[inline]
    pub unsafe fn set_read_only_prototype(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .internal_with_bool_const_70_3af1f::<4, { BitField_bool_4_1::base_kMask_3af7d }, { base_kShift_148a0 }>(
                    value,
                ),
        );
    }

    /// If set, do not create a prototype property for the associated
    /// JSFunction. This bit implies that neither the prototype_template nor the
    /// prototype_provider_template are instantiated.
    #[inline]
    pub unsafe fn remove_prototype(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.internal_get_const_64_fa84f::<5, { BitField_bool_5_1::base_kMask_1b288 }>()
    }

    #[inline]
    pub unsafe fn set_remove_prototype(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .internal_with_bool_const_70_3af1f::<5, { BitField_bool_5_1::base_kMask_1b288 }, { base_kShift_aba77 }>(
                    value,
                ),
        );
    }

    /// If not set an access may be performed on calling the associated JSFunction.
    #[inline]
    pub unsafe fn accept_any_receiver(this: *const Self) -> bool {
        Self::relaxed_flag(this).base.internal_get_const_64_fa84f::<6, { BitField_bool_6_1::base_kMask_f0941 }>()
    }

    #[inline]
    pub unsafe fn set_accept_any_receiver(this: *mut Self, value: bool) {
        Self::set_relaxed_flag(
            this,
            Self::relaxed_flag(this)
                .base
                .internal_with_bool_const_70_3af1f::<6, { BitField_bool_6_1::base_kMask_f0941 }, { base_kShift_1b599 }>(
                    value,
                ),
        );
    }

    /// This flag is used to check that the FunctionTemplateInfo instance is not
    /// changed after it became visible to TurboFan (either set in a
    /// SharedFunctionInfo or an accessor), because TF relies on immutability to
    /// safely read concurrently.
    #[inline]
    pub unsafe fn published(this: *const Self) -> bool { Self::relaxed_flag(this).published() }

    /// This flag is used to check that the FunctionTemplateInfo instance is not
    /// changed after it became visible to TurboFan (either set in a
    /// SharedFunctionInfo or an accessor), because TF relies on immutability to
    /// safely read concurrently.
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

    /// This specifies the permissible range of instance type of objects that can
    /// be allowed to be used as receivers with the given template.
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
        __Cr___atomic_base_Flags_0_bec3c::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).flag_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_flag(this: *mut Self, value: FunctionTemplateInfo_Flags, tag: RelaxedStoreTag) {
        __Cr___atomic_base_Flags_0_bec3c::store(&raw mut (*this).flag_.base, value, memory_order_relaxed);
    }

    /// For ease of use of the BITFIELD macro.
    #[inline]
    pub unsafe fn relaxed_flag(this: *const Self) -> FunctionTemplateInfo_Flags { Self::flag(this, kRelaxedLoad) }

    #[inline]
    pub unsafe fn set_relaxed_flag(this: *mut Self, flags: FunctionTemplateInfo_Flags) {
        Self::set_flag(this, flags, kRelaxedStore);
    }

    /// C function pointer that can be called from native code.
    #[inline]
    pub unsafe fn callback(this: *const Self, isolate: IsolateForSandbox) -> usize {
        internal_ExternalPointerMember_231d9::load(&raw const (*this).callback_, isolate)
    }

    #[inline]
    pub unsafe fn set_callback(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        internal_ExternalPointerMember_231d9::store(&raw mut (*this).callback_, isolate, value);
    }

    #[inline]
    pub unsafe fn init_callback(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        internal_ExternalPointerMember_231d9::Init(
            &raw mut (*this).callback_,
            HeapObject::address(&raw const (*this).base.base.base),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn RemoveCallbackRedirectionForSerialization(this: *mut Self, isolate: IsolateForSandbox) {
        internal_ExternalPointerMember_231d9::RemoveCallbackRedirectionForSerialization(
            &raw mut (*this).callback_,
            isolate,
        );
    }

    #[inline]
    pub unsafe fn RestoreCallbackRedirectionAfterDeserialization(this: *mut Self, isolate: IsolateForSandbox) {
        internal_ExternalPointerMember_231d9::RestoreCallbackRedirectionAfterDeserialization(
            &raw mut (*this).callback_,
            isolate,
        );
    }

    #[inline]
    pub unsafe fn has_callback<IsolateT: Copy>(this: *const Self, isolate: *mut IsolateT) -> bool {
        !IsTheHole(Self::callback_data(this, kAcquireLoad))
    }

    #[inline]
    pub unsafe fn EnsureFunctionTemplateRareData(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
    ) -> internal_Tagged_c3d49<FunctionTemplateRareData, Tagged_HeapObject> {
        let extra =
            Self::rare_data(function_template_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), kAcquireLoad)
                .base;
        if IsUndefined_Tagged_HeapObject(extra) {
            Self::AllocateFunctionTemplateRareData(isolate, function_template_info)
        } else {
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                extra,
                SourceLocation::CurrentIfDebug(),
            )
        }
    }

    /// ObjectTemplateInfo or Undefined, used for the prototype property of the
    /// resulting JSFunction instance of this FunctionTemplate.
    #[inline]
    pub unsafe fn GetPrototypeTemplate(this: *const Self) -> Tagged_afe1 {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            Tagged_afe1::internal_new_T_674_418ab::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::prototype_template(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetPrototypeTemplate(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        prototype_template: DirectHandle_08df,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_prototype_template(
            rare_data.op_arrow(),
            prototype_template.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// In the case the prototype_template is Undefined we use the
    /// prototype_provider_template to retrieve the instance prototype. Either
    /// contains an FunctionTemplateInfo or Undefined.
    #[inline]
    pub unsafe fn GetPrototypeProviderTemplate(this: *const Self) -> Tagged_cc7d {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            Tagged_cc7d::internal_new_T_674_418ab::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::prototype_provider_template(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetPrototypeProviderTemplate(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        prototype_provider_template: DirectHandle_326b,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_prototype_provider_template(
            rare_data.op_arrow(),
            prototype_provider_template.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Used to create prototype chains. The parent_template's prototype is set as
    /// __proto__ of this FunctionTemplate's instance prototype. Is either a
    /// FunctionTemplateInfo or Undefined.
    #[inline]
    pub unsafe fn GetParentTemplate(this: *const Self) -> Tagged_cc7d {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            Tagged_cc7d::internal_new_T_674_418ab::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::parent_template(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetParentTemplate(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        parent_template: DirectHandle_326b,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_parent_template(
            rare_data.op_arrow(),
            parent_template.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns an InterceptorInfo or Undefined for named properties.
    #[inline]
    pub unsafe fn GetNamedPropertyHandler(this: *const Self) -> Tagged_Union_Undefined_InterceptorInfo {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            Tagged_Union_Undefined_InterceptorInfo::internal_new_T_674_418ab::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::named_property_handler(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetNamedPropertyHandler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        named_property_handler: DirectHandle_Union_Undefined_InterceptorInfo,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_named_property_handler(
            rare_data.op_arrow(),
            named_property_handler.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns an InterceptorInfo or Undefined for indexed properties/elements.
    #[inline]
    pub unsafe fn GetIndexedPropertyHandler(this: *const Self) -> Tagged_Union_Undefined_InterceptorInfo {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            Tagged_Union_Undefined_InterceptorInfo::internal_new_T_674_418ab::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::indexed_property_handler(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetIndexedPropertyHandler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        indexed_property_handler: DirectHandle_Union_Undefined_InterceptorInfo,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_indexed_property_handler(
            rare_data.op_arrow(),
            indexed_property_handler.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// An ObjectTemplateInfo that is used when instantiating the JSFunction
    /// associated with this FunctionTemplateInfo. Contains either an
    /// ObjectTemplateInfo or Undefined. A default instance_template is assigned
    /// upon first instantiation if it's Undefined.
    #[inline]
    pub unsafe fn GetInstanceTemplate(this: *const Self) -> Tagged_afe1 {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            Tagged_afe1::internal_new_T_674_418ab::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::instance_template(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetInstanceTemplate(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        instance_template: DirectHandle_08df,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_instance_template(
            rare_data.op_arrow(),
            instance_template.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Either a FunctionTemplateInfo or Undefined. If an instance_call_handler is
    /// provided the instances created from the associated JSFunction are marked as
    /// callable.
    #[inline]
    pub unsafe fn GetInstanceCallHandler(this: *const Self) -> Tagged_cc7d {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            Tagged_cc7d::internal_new_T_674_418ab::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::instance_call_handler(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetInstanceCallHandler(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        instance_call_handler: DirectHandle_326b,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_instance_call_handler(
            rare_data.op_arrow(),
            instance_call_handler.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetAccessCheckInfo(this: *const Self) -> Tagged_Union_Undefined_AccessCheckInfo {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            Tagged_Union_Undefined_AccessCheckInfo::internal_new_T_674_418ab::<Undefined>(undefined)
        } else {
            FunctionTemplateRareData::access_check_info(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetAccessCheckInfo(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        access_check_info: DirectHandle_Union_Undefined_AccessCheckInfo,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_access_check_info(
            rare_data.op_arrow(),
            access_check_info.internal_op_deref_const_5a375(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetCFunctionOverloads(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        let extra = Self::rare_data(this, kAcquireLoad).base;
        let undefined = internal_Tagged_c3d49::<Undefined, Tagged_HeapObject>::internal_new_T_768_ad19d::<Undefined>(
            GetReadOnlyRoots().undefined_value(),
        );
        if extra.base.op_eq::<1>(undefined.base.base) {
            internal_Tagged_c3d49::<FixedArray, Tagged_HeapObject>::internal_new_T_768_ad19d::<FixedArray>(
                GetReadOnlyRoots().empty_fixed_array(),
            )
        } else {
            FunctionTemplateRareData::c_function_overloads(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    extra,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        }
    }

    #[inline]
    pub unsafe fn SetCFunctionOverloads(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
        c_function_overloads: DirectHandle<FixedArray>,
    ) {
        let rare_data = Self::EnsureFunctionTemplateRareData(isolate, function_template_info);
        FunctionTemplateRareData::set_c_function_overloads(
            rare_data.op_arrow(),
            c_function_overloads.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn SetInstanceType(this: *mut Self, api_instance_type: i32) {
        // Translate |api_instance_type| value from range
        // [Internals::kFirstEmbedderJSApiObjectType,
        //  Internals::kLastEmbedderJSApiObjectType] to range
        // [Internals::kFirstJSApiObjectType, Internals::kLastJSApiObjectType].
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
        // Translate |api_instance_type_start| and |api_instance_type_end| values
        // from range [Internals::kFirstEmbedderJSApiObjectType,
        //             Internals::kLastEmbedderJSApiObjectType] to range
        // [Internals::kFirstJSApiObjectType, Internals::kLastJSApiObjectType].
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

    /// Returns parent function template or a null FunctionTemplateInfo.
    #[inline]
    pub unsafe fn GetParent(this: *mut Self, isolate: *mut Isolate) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let parent = Tagged_Object::new_TaggedImpl_1_usize(Self::GetParentTemplate(this).base.base);
        if IsUndefined(parent) {
            internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new()
        } else {
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(parent, SourceLocation::CurrentIfDebug())
        }
    }
}

impl ObjectTemplateInfo {
    /// Starting from given object template's constructor walk up the inheritance
    /// chain till a function template that has an instance template is found.
    #[inline]
    pub unsafe fn GetParent(this: *mut Self, isolate: *mut Isolate) -> internal_Tagged_c3d49<Self, Tagged_HeapObject> {
        let maybe_ctor = Tagged_Object::new_TaggedImpl_1_usize(Self::constructor(this).base.base);
        if IsUndefined(maybe_ctor) {
            return internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new();
        }
        let mut constructor_val = internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
            maybe_ctor,
            SourceLocation::CurrentIfDebug(),
        );
        loop {
            constructor_val = FunctionTemplateInfo::GetParent(constructor_val.op_arrow(), isolate);
            if constructor_val.base.is_null() {
                return internal_Tagged_c3d49::<Self, Tagged_HeapObject>::new();
            }
            let maybe_obj = Tagged_Object::new_TaggedImpl_1_usize(
                FunctionTemplateInfo::GetInstanceTemplate(constructor_val.op_arrow()).base.base,
            );
            if !IsUndefined(maybe_obj) {
                return internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
                    maybe_obj,
                    SourceLocation::CurrentIfDebug(),
                );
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
    /// Returns true if |object| is an instance of this function template.
    #[inline]
    pub unsafe fn IsTemplateFor_Tagged_JSObject(
        this: *const Self,
        object: internal_Tagged_c3d49<JSObject, Tagged_HeapObject>,
    ) -> bool {
        Self::IsTemplateFor(this, HeapObject::map(object.op_arrow() as *const HeapObject))
    }
}

impl TemplateInfo {
    #[inline]
    pub unsafe fn template_info_flags(this: *const Self) -> TemplateInfo_Flags {
        (*this).template_info_flags_.internal_load_const_bbad2()
    }

    #[inline]
    pub unsafe fn set_template_info_flags(this: *mut Self, value: TemplateInfo_Flags) {
        SmiBitFieldMember::<TemplateInfo_Flags>::internal_store_Flags_0cd2b(
            &raw mut (*this).template_info_flags_,
            value,
        );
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
    pub unsafe fn class_name(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).class_name_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_class_name(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).class_name_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn interface_name(this: *const Self) -> Tagged_Union_String__Undefined {
        (*this).interface_name_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_interface_name(this: *mut Self, value: Tagged_Union_String__Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_String__Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).interface_name_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn signature(this: *const Self) -> Tagged_24bc { (*this).signature_.internal_load_const_f543d() }

    #[inline]
    pub unsafe fn set_signature(this: *mut Self, value: Tagged_24bc, mode: WriteBarrierMode) {
        TaggedMember_42ea::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).signature_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn rare_data(this: *const Self, tag: AcquireLoadTag) -> Tagged_17a2 {
        TaggedMember_993a::internal_Acquire_Load_const_f16c1(&raw const (*this).rare_data_)
    }

    #[inline]
    pub unsafe fn set_rare_data(this: *mut Self, value: Tagged_17a2, tag: ReleaseStoreTag, mode: WriteBarrierMode) {
        TaggedMember_993a::internal_Release_Store_HeapObject_ptr_T_WriteBarrierMode_3a5b3(
            &raw mut (*this).rare_data_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn shared_function_info(this: *const Self) -> Tagged_99d4 {
        (*this).shared_function_info_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_shared_function_info(this: *mut Self, value: Tagged_99d4, mode: WriteBarrierMode) {
        TaggedMember_3d82::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).shared_function_info_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn cached_property_name(this: *const Self) -> Tagged_Object {
        (*this).cached_property_name_.internal_load_const_8fdac()
    }

    #[inline]
    pub unsafe fn set_cached_property_name(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(
            &raw mut (*this).cached_property_name_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn callback_data(this: *const Self, tag: AcquireLoadTag) -> Tagged_Object {
        TaggedMember_Object::internal_Acquire_Load_const_917a3(&raw const (*this).callback_data_)
    }

    #[inline]
    pub unsafe fn set_callback_data(
        this: *mut Self,
        value: Tagged_Object,
        tag: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Object::Release_Store_Tagged_Object(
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
    pub unsafe fn constructor(this: *const Self) -> Tagged_24bc { (*this).constructor_.internal_load_const_f543d() }

    #[inline]
    pub unsafe fn set_constructor(this: *mut Self, value: Tagged_24bc, mode: WriteBarrierMode) {
        TaggedMember_42ea::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).constructor_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> ObjectTemplateInfo_Flags { (*this).data_.internal_load_const_992f3() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: ObjectTemplateInfo_Flags) {
        SmiBitFieldMember::<ObjectTemplateInfo_Flags>::internal_store_Flags_d4736(&raw mut (*this).data_, value);
    }
}

impl DictionaryTemplateInfo {
    #[inline]
    pub unsafe fn property_names(this: *const Self) -> internal_Tagged_c3d49<FixedArray, Tagged_HeapObject> {
        (*this).property_names_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_property_names(
        this: *mut Self,
        value: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_FixedArray::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).property_names_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl TemplateInfoWithProperties {
    #[inline]
    pub unsafe fn number_of_properties(this: *const Self) -> i32 {
        (*this).number_of_properties_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_number_of_properties(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).number_of_properties_,
            &raw mut (*this).base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn property_list(this: *const Self) -> Tagged_Union_ArrayList_Undefined {
        (*this).property_list_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_property_list(this: *mut Self, value: Tagged_Union_ArrayList_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_ArrayList_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).property_list_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn property_accessors(this: *const Self) -> Tagged_Union_ArrayList_Undefined {
        (*this).property_accessors_.internal_load_const_f543d()
    }

    #[inline]
    pub unsafe fn set_property_accessors(
        this: *mut Self,
        value: Tagged_Union_ArrayList_Undefined,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_ArrayList_Undefined::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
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
        info: DirectHandle<Self>,
        maybe_name: MaybeDirectHandle<Name>,
    ) -> Handle<SharedFunctionInfo> {
        let current_info = Tagged_Object::new_TaggedImpl_1_usize(
            Self::shared_function_info(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
        );
        if IsSharedFunctionInfo(current_info) {
            return internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                    current_info,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        let mut name = DirectHandle::<Name>::new();
        let name_string: DirectHandle<String_> = if maybe_name.internal_ToHandle_T_const_282_87837(&raw mut name)
            && IsString_Tagged_HeapObject(name.internal_op_deref_const_6bcd5().base)
        {
            internal_Cast_T_SourceLocation_520_cef79::<Name, String_>(name, SourceLocation::CurrentIfDebug())
        } else if IsString_Tagged_HeapObject(
            Self::class_name(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<String_>(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Self::class_name(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            )
        } else {
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            )
        };
        let function_kind: FunctionKind =
            if Self::remove_prototype(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                function_kind::kConciseMethod
            } else {
                function_kind::kNormalFunction
            };
        let sfi = Factory::NewSharedFunctionInfoForApiFunction(
            Isolate::factory(isolate),
            MaybeDirectHandle::<String_>::new_T_259::<String_>(name_string),
            info,
            function_kind,
        );
        Self::set_shared_function_info(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_99d4::internal_new_T_674_418ab::<SharedFunctionInfo>(sfi.internal_op_deref_const_a21ff()),
            UPDATE_WRITE_BARRIER,
        );
        sfi
    }

    pub unsafe fn IsTemplateFor(this: *const Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
        // There is a constraint on the object; check.
        if !IsJSObjectMap(map) {
            return false;
        }
        // Fetch the constructor function of the object.
        let cons_obj = Map::GetConstructor(map.op_arrow());
        let mut type_ = Tagged_Object::new();
        if IsJSFunction(cons_obj) {
            let fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                cons_obj,
                SourceLocation::CurrentIfDebug(),
            );
            if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(fun.op_arrow()).op_arrow()) {
                return false;
            }
            Tagged_Object::op_assign(
                &raw mut type_,
                SharedFunctionInfo::api_func_data(JSFunction::shared(fun.op_arrow()).op_arrow()).base.base,
            );
        } else if IsFunctionTemplateInfo(cons_obj) {
            Tagged_Object::op_assign(
                &raw mut type_,
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
                    cons_obj,
                    SourceLocation::CurrentIfDebug(),
                )
                .base
                .base,
            );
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
                Self::GetParentTemplate(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(
                        type_,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                )
                .base
                .base,
            );
        }
        // Didn't find the required type in the inheritance chain.
        false
    }

    /// Returns true if |object| is an API object and is constructed by this
    /// particular function template (skips walking up the chain of inheriting
    /// functions that is done by IsTemplateFor).
    pub unsafe fn IsLeafTemplateForApiObject(this: *const Self, object: Tagged_Object) -> bool {
        if !IsJSApiObject(object) {
            return false;
        }
        let mut result = false;
        let map = HeapObject::map(Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow());
        let constructor_obj = Map::GetConstructor(map.op_arrow());
        if IsJSFunction(constructor_obj) {
            let fun = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                constructor_obj,
                SourceLocation::CurrentIfDebug(),
            );
            result = op_eq(
                &raw const (*this).base.base.base,
                SharedFunctionInfo::api_func_data(JSFunction::shared(fun.op_arrow()).op_arrow()).base.base,
            );
        } else if IsFunctionTemplateInfo(constructor_obj) {
            result = op_eq(&raw const (*this).base.base.base, constructor_obj.base);
        }
        result
    }

    pub unsafe fn SealAndPrepareForPromotionToReadOnly(isolate: *mut Isolate, info: DirectHandle<Self>) {
        if TemplateInfo::should_promote_to_read_only(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfo
        ) {
            return;
        }
        rt::check!(
            !HeapLayout::InReadOnlySpace(info.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InReadOnlySpace(*info)"
        );
        TemplateInfo::EnsureHasSerialNumber(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TemplateInfo,
            isolate,
        );
        Self::GetOrCreateSharedFunctionInfo(
            isolate,
            info,
            MaybeDirectHandle::<Name>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        );
        TemplateInfo::set_should_promote_to_read_only(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TemplateInfo,
            true,
        );
        Self::set_published(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), true);
    }

    pub unsafe fn AllocateFunctionTemplateRareData(
        isolate: *mut Isolate,
        function_template_info: DirectHandle<Self>,
    ) -> internal_Tagged_c3d49<FunctionTemplateRareData, Tagged_HeapObject> {
        let rare_data = FactoryBase::<Factory>::internal_NewFunctionTemplateRareData_c654e(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        );
        Self::set_rare_data(
            function_template_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_17a2::internal_new_T_674_418ab::<FunctionTemplateRareData>(
                rare_data.internal_op_deref_const_6bcd5(),
            ),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        rare_data.internal_op_deref_const_6bcd5()
    }

    /// Helper function for cached accessors.
    pub unsafe fn TryGetCachedPropertyName(
        isolate: *mut Isolate,
        mut getter: Tagged_Object,
    ) -> __Cr_optional_15d95<internal_Tagged_c3d49<Name, Tagged_HeapObject>> {
        if !IsFunctionTemplateInfo(getter) {
            if !IsJSFunction(getter) {
                return __Cr_optional_15d95::<internal_Tagged_c3d49<Name, Tagged_HeapObject>>::__Cr_new_0c043();
            }
            let info = JSFunction::shared(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                    getter,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
            if !SharedFunctionInfo::IsApiFunction(info.op_arrow()) {
                return __Cr_optional_15d95::<internal_Tagged_c3d49<Name, Tagged_HeapObject>>::__Cr_new_0c043();
            }
            Tagged_Object::op_assign(&raw mut getter, SharedFunctionInfo::api_func_data(info.op_arrow()).base.base);
        }
        // Check if the accessor uses a cached property.
        let maybe_name = Self::cached_property_name(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Self>(getter, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        );
        if IsTheHole(maybe_name) {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<Name, Tagged_HeapObject>>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<internal_Tagged_c3d49<Name, Tagged_HeapObject>>::__Cr_new_T_389_124fd(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(maybe_name, SourceLocation::CurrentIfDebug()),
        )
    }

    /// Fast API overloads.
    pub unsafe fn GetCFunctionsCount(this: *const Self) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            internal_Cast_T_SourceLocation_520_d1ea1::<FixedArray, FixedArray>(
                Self::GetCFunctionOverloads(this),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const FixedArrayBase,
        ))
    }

    pub unsafe fn GetCFunction(this: *const Self, index: u32) -> CFunctionWithSignature {
        let c_function = Foreign::foreign_address::<{ kCFunctionTag }>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Foreign>(
                TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                    internal_Cast_T_SourceLocation_520_d1ea1::<FixedArray, FixedArray>(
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
    pub unsafe fn SealAndPrepareForPromotionToReadOnly(isolate: *mut Isolate, info: DirectHandle<Self>) {
        if TemplateInfo::should_promote_to_read_only(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfo
        ) {
            return;
        }
        rt::check!(
            !HeapLayout::InReadOnlySpace(info.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"!HeapLayout::InReadOnlySpace(*info)"
        );
        TemplateInfo::EnsureHasSerialNumber(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TemplateInfo,
            isolate,
        );
        TemplateInfo::set_should_promote_to_read_only(
            info.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TemplateInfo,
            true,
        );
    }
}

impl DictionaryTemplateInfo {
    pub unsafe fn Create(isolate: *mut Isolate, names: *const span_const_string_view) -> DirectHandle<Self> {
        let property_names = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                (*names).size() as u32,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
        );
        let mut index: i32 = 0;
        let mut unused_array_index: u32 = 0;
        for name in rt::each((*names).begin().__i_, (*names).__Cr_end_const_2c54d().__i_) {
            let internalized_name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_InternalizeString_string_view_d7074(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    *name,
                ),
            );
            // Check that property name cannot be used as index.
            rt::check!(
                !String_::AsArrayIndex(
                    internalized_name.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    &raw mut unused_array_index
                ),
                V8_Fatal,
                c"!internalized_name->AsArrayIndex(&unused_array_index)"
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                property_names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut TaggedArrayBase_FixedArray_Object,
                index as u32,
                Tagged_Object::new_TaggedImpl_1_usize(internalized_name.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
            index = index.wrapping_add(1);
        }
        Factory::NewDictionaryTemplateInfo(Isolate::factory(isolate), property_names)
    }
}

pub unsafe fn CreateSlowJSObjectWithProperties(
    isolate: *mut Isolate,
    property_names: DirectHandle<FixedArray>,
    property_values: *const span_MaybeLocal_Value,
    num_properties_set: i32,
) -> DirectHandle<JSObject> {
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewSlowJSObjectFromMap_i32(
        Isolate::factory(isolate),
        DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::slow_object_with_object_prototype_map(isolate)),
        num_properties_set,
        allocation_type::kYoung,
        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    let mut properties = internal_handle_T_Isolate_ptr_72_3c72b::<NameDictionary>(
        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_b316, NameDictionary>(
            JSReceiver::raw_properties_or_hash(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let mut i: i32 = 0;
    while i < (*property_values).size() as i32 {
        'next: {
            let mut property_value = Local::<Value>::new();
            if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                (*property_values).__Cr_op_index_usize_const_83f89(i as usize),
                &raw mut property_value,
            ) {
                break 'next;
            }
            properties = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_Handle(
                isolate,
                properties,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(internal_Cast_T_SourceLocation_520_d4b93::<
                    Object,
                    String_,
                >(
                    handle_Object(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            property_names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i as u32,
                        ),
                        isolate,
                    ),
                    SourceLocation::CurrentIfDebug(),
                )),
                Utils::OpenDirectHandle_Data_ptr(
                    Local::<Value>::op_deref(&raw const property_value) as *const Data,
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
        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
        internal_Tagged_351e1::<Union_Smi_b316, Tagged_Object>::internal_new_T_674_97d97::<NameDictionary>(
            properties.internal_op_deref_const_a21ff(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    object
}

impl DictionaryTemplateInfo {
    pub unsafe fn NewInstance(
        context: DirectHandle<NativeContext>,
        self_: DirectHandle<Self>,
        property_values: *const span_MaybeLocal_Value,
    ) -> DirectHandle<JSObject> {
        let isolate = Isolate::Current();
        let property_names = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
            Self::property_names(self_.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        let property_names_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                property_names.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        let _cmp = CmpEQImpl_usize(property_names_len, (*property_values).size());
        rt::check!(_cmp, V8_Fatal, c"property_names_len == property_values.size()");
        let num_properties_set = count_if_0785(
            (*property_values).begin(),
            (*property_values).__Cr_end_const_0c91f(),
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
        let can_use_map_cache = num_properties_set == property_names_len;
        let mut maybe_cached_map = MaybeDirectHandle::<Map>::new();
        if can_use_map_cache {
            maybe_cached_map =
                MaybeDirectHandle::<Map>::internal_new_T_271_1b3f5(TemplateInfo::ProbeInstantiationsCache_93::<Map>(
                    isolate,
                    context,
                    DirectHandle::<TemplateInfo>::new_T_669::<Self>(self_),
                    template_info_caching_mode::kUnlimited,
                ));
        }
        let mut cached_map = DirectHandle::<Map>::new();
        if can_use_map_cache && maybe_cached_map.internal_ToHandle_T_const_282_87837(&raw mut cached_map) {
            let mut can_use_cached_map =
                !Map::is_deprecated(cached_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if can_use_cached_map {
                // Verify that the cached map can be reused.
                let descriptors = internal_handle_T_Isolate_ptr_72_3c72b::<DescriptorArray>(
                    Map::instance_descriptors(cached_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    isolate,
                );
                let mut i: i32 = 0;
                while i < (*property_values).size() as i32 {
                    let value = Utils::OpenDirectHandle_Data_ptr(
                        Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(
                            (*property_values).__Cr_op_index_usize_const_83f89(i as usize),
                        )) as *const Data,
                        false,
                    );
                    let descriptor = InternalIndex::new(i as usize);
                    let details =
                        DescriptorArray::GetDetails(descriptors.internal_op_arrow_const_e867b().op_arrow(), descriptor);
                    if !Object::FitsRepresentation(
                        value.internal_op_deref_const_1a7e3(),
                        details.representation(),
                        true,
                    ) || !FieldType::NowContains_DirectHandle_Object(
                        DescriptorArray::GetFieldType(
                            descriptors.internal_op_arrow_const_e867b().op_arrow(),
                            descriptor,
                        ),
                        value,
                    ) {
                        can_use_cached_map = false;
                        break;
                    }
                    // Double representation means mutable heap number. In this case we need
                    // to allocate a new heap number to put in the dictionary.
                    if details.representation().Equals(Representation::Double()) {
                        // We allowed coercion in `FitsRepresentation` above which means that
                        // we may deal with a Smi here.
                        *(*property_values).__Cr_op_index_usize_const_83f89(i as usize) =
                            MaybeLocal::<Value>::v8_new_T_741_5ce1d::<Number>(ToApiHandle::<Number>(
                                DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
                                    FactoryBase::<Factory>::NewHeapNumber::<0>(
                                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                                        Object::NumberValue_Tagged_Number(
                                            internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
                                                internal_Union_e13b5<Smi, HeapNumber>,
                                            >(
                                                value.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()
                                            ),
                                        ),
                                    ),
                                ),
                            ));
                    }
                    i = i.wrapping_add(1);
                }
                if can_use_cached_map {
                    // Create the object from the cached map.
                    rt::check!(
                        !Map::is_deprecated(cached_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        V8_Fatal,
                        c"!cached_map->is_deprecated()"
                    );
                    let _cmp = CmpEQImpl_e869(
                        Context::object_function_prototype(
                            context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                        ),
                        Map::prototype(cached_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    );
                    rt::check!(_cmp, V8_Fatal, c"context->object_function_prototype() == cached_map->prototype()");
                    let object = Factory::NewJSObjectFromMap(
                        Isolate::factory(isolate),
                        cached_map,
                        allocation_type::kYoung,
                        MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
                    );
                    let mut i: i32 = 0;
                    while i < (*property_values).size() as i32 {
                        let mut property_value = MaybeLocal::<Value>::ToLocalChecked(
                            (*property_values).__Cr_op_index_usize_const_83f89(i as usize),
                        );
                        let value = Utils::OpenDirectHandle_Data_ptr(
                            Local::<Value>::op_deref(&raw const property_value) as *const Data,
                            false,
                        );
                        let index = FieldIndex::ForPropertyIndex(
                            cached_map.internal_op_deref_const_6bcd5(),
                            i,
                            Representation::Tagged(),
                        );
                        JSObject::FastPropertyAtPut(
                            object.internal_op_arrow_const_e867b().op_arrow(),
                            index,
                            value.internal_op_deref_const_1a7e3(),
                            SKIP_WRITE_BARRIER,
                        );
                        i = i.wrapping_add(1);
                    }
                    return DirectHandle::<JSObject>::internal_new_T_674_f08ef(object);
                }
            }
            // A cached map was either deprecated or the descriptors changed in
            // incompatible ways. We clear the cached map and continue with the generic
            // path.
            TemplateInfo::UncacheTemplateInstantiation(
                isolate,
                context,
                DirectHandle::<TemplateInfo>::new_T_669::<Self>(self_),
                template_info_caching_mode::kUnlimited,
            );
        }
        // General case: We either don't have a cached map, or it is unusable for the
        // values provided.
        let mut current_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::ObjectLiteralMapFromCache(
            Isolate::factory(isolate),
            context,
            num_properties_set as i32,
        ));
        let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            current_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        let mut current_property_index: i32 = 0;
        let mut i: i32 = 0;
        while i < (*property_values).size() as i32 {
            'next: {
                let mut property_value = Local::<Value>::new();
                if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                    (*property_values).__Cr_op_index_usize_const_83f89(i as usize),
                    &raw mut property_value,
                ) {
                    break 'next;
                }
                let name = internal_Cast_T_SourceLocation_520_d4b93::<Object, String_>(
                    handle_Object(
                        TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                            property_names.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_FixedArray_Object,
                            i as u32,
                        ),
                        isolate,
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
                let value = Utils::OpenDirectHandle_Data_ptr(
                    Local::<Value>::op_deref(&raw const property_value) as *const Data,
                    false,
                );
                let attributes = NONE;
                let constness = property_constness::kConst;
                current_map = Map::TransitionToDataProperty(
                    isolate,
                    current_map,
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(name),
                    value,
                    attributes,
                    constness,
                    store_origin::kNamed,
                );
                if Map::is_dictionary_map(current_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                    return CreateSlowJSObjectWithProperties(
                        isolate,
                        property_names,
                        property_values,
                        num_properties_set as i32,
                    );
                }
                JSObject::MigrateToMap(isolate, object, current_map, 0);
                let details =
                    Map::GetLastDescriptorDetails(current_map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
                JSObject::WriteToField(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    InternalIndex::new(current_property_index as usize),
                    details,
                    value.internal_op_deref_const_1a7e3(),
                );
                current_property_index = current_property_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if can_use_map_cache {
            TemplateInfo::CacheTemplateInstantiation(
                isolate,
                context,
                DirectHandle::<TemplateInfo>::new_T_669::<Self>(self_),
                template_info_caching_mode::kUnlimited,
                DirectHandle::<Object>::new_T_669::<Map>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                    HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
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
    pub unsafe fn call_MaybeLocal_Value(this: *const Self, maybe_value: MaybeLocal<Value>) -> bool {
        !maybe_value.IsEmpty()
    }
}

impl TemplateInfo {
    pub unsafe fn ProbeInstantiationsCache(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: TemplateInfo_CachingMode,
    ) -> MaybeHandle<Object> {
        let serial_number = Self::serial_number(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if serial_number == Self::kUninitializedSerialNumber as u32 {
            return MaybeHandle::<Object>::new();
        }
        if serial_number < Self::kFastTemplateInstantiationsCacheSize as u32 {
            let fast_cache = Context::fast_template_instantiations_cache(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            );
            let object = TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                fast_cache.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                serial_number,
            );
            if IsTheHole(object) {
                return MaybeHandle::<Object>::new();
            }
            return MaybeHandle::<Object>::new_T_39::<Object>(handle_Object(object, isolate));
        }
        let cache = Context::slow_template_instantiations_cache(
            native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        // Instead of detouring via Object::GetHash() load the hash directly.
        let hash = Self::GetHash(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let entry = HashTable::<EphemeronHashTable, EphemeronHashTableShape>::internal_FindEntry_ReadOnlyRoots_DirectHandle_Object_i32_eba04(cache.op_arrow() as *mut HashTable<EphemeronHashTable, EphemeronHashTableShape>, roots, DirectHandle::<Object>::new_T_669::<Self>(info), hash as i32);
        if entry.is_found() {
            return MaybeHandle::<Object>::new_T_39::<Object>(handle_Object(
                ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::ValueAt(
                    cache.op_arrow() as *mut ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
                    entry,
                ),
                isolate,
            ));
        }
        MaybeHandle::<Object>::new()
    }

    pub unsafe fn CacheTemplateInstantiation(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: TemplateInfo_CachingMode,
        object: DirectHandle<Object>,
    ) {
        let serial_number =
            Self::EnsureHasSerialNumber(info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate);
        if serial_number < Self::kFastTemplateInstantiationsCacheSize as u32 {
            let fast_cache = internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
                Context::fast_template_instantiations_cache(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
                ),
                isolate,
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                fast_cache.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                serial_number,
                object.internal_op_deref_const_1a7e3(),
                kDefaultMode,
            );
            return;
        }
        let cache = internal_handle_T_Isolate_ptr_72_3c72b::<EphemeronHashTable>(
            Context::slow_template_instantiations_cache(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        if caching_mode == template_info_caching_mode::kUnlimited
            || HashTableBase::NumberOfElements(cache.internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase)
                < Self::kMaxTemplateInstantiationsCacheSize as u32
        {
            // Instead of detouring via Object::GetHash() load the hash directly.
            let hash = Self::GetHash(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let new_cache = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Put_Isolate_ptr_Handle_EphemeronHashTable_DirectHan_6a0a2(isolate, cache, DirectHandle::<Object>::new_T_669::<Self>(info), object, hash as i32);
            if new_cache
                .internal_op_deref_const_a21ff()
                .base
                .base
                .op_ne::<1>(cache.internal_op_deref_const_a21ff().base.base)
            {
                Context::set_slow_template_instantiations_cache(
                    native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                    new_cache.internal_op_deref_const_a21ff(),
                );
            }
        }
    }

    pub unsafe fn UncacheTemplateInstantiation(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: TemplateInfo_CachingMode,
    ) {
        let serial_number = Self::serial_number(info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
        if serial_number == Self::kUninitializedSerialNumber {
            return;
        }
        if serial_number < Self::kFastTemplateInstantiationsCacheSize {
            let fast_cache = Context::fast_template_instantiations_cache(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            );
            TaggedArrayBase_FixedArray_Object::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                fast_cache.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                serial_number as u32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
                ),
                SKIP_WRITE_BARRIER,
            );
            return;
        }
        let cache = internal_handle_T_Isolate_ptr_72_3c72b::<EphemeronHashTable>(
            Context::slow_template_instantiations_cache(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
            ),
            isolate,
        );
        // Instead of detouring via Object::GetHash() load the hash directly.
        let hash = Self::GetHash(info.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut was_present = false;
        let new_cache = ObjectHashTableBase::<EphemeronHashTable, EphemeronHashTableShape>::internal_Remove_Isolate_ptr_Handle_EphemeronHashTable_DirectHan_7aae8(isolate, cache, DirectHandle::<Object>::new_T_669::<Self>(info), &raw mut was_present, hash as i32);
        if !new_cache.base.is_identical_to(cache.base) {
            Context::set_slow_template_instantiations_cache(
                native_context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
                new_cache.internal_op_deref_const_a21ff(),
            );
        }
    }
}

impl FunctionTemplateInfo {
    pub unsafe fn BreakAtEntry(this: *mut Self, isolate: *mut Isolate) -> bool {
        let maybe_shared = Tagged_Object::new_TaggedImpl_1_usize(Self::shared_function_info(this).base.base);
        if IsSharedFunctionInfo(maybe_shared) {
            let shared = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SharedFunctionInfo>(
                maybe_shared,
                SourceLocation::CurrentIfDebug(),
            );
            return SharedFunctionInfo::BreakAtEntry(shared.op_arrow(), isolate);
        }
        false
    }
}

impl TemplateInfo {
    /// Initializes serial number if necessary and returns it.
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
    pub template_info_flags_: SmiBitFieldMember<TemplateInfo_Flags>,
}

impl TemplateInfo {
    pub const kFastTemplateInstantiationsCacheSize: i32 = 1 * KB;

    /// While we could grow the cache until we run out of memory, we put
    /// a limit on it anyway to not crash for embedders that re-create templates
    /// instead of caching them.
    pub const kMaxTemplateInstantiationsCacheSize: i32 = 1 * MB;

    /// Initial serial number value.
    pub const kUninitializedSerialNumber: i32 = 0;

    /// Serial numbers less than this must not be reused.
    pub const kFirstNonUniqueSerialNumber: i32 = Self::kFastTemplateInstantiationsCacheSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateInfo_Flags {
    pub base: BitFieldGroup<TemplateInfo_Flags, u32>,
}

impl TemplateInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn is_cacheable(self) -> bool {
        self.base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn with_is_cacheable(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_137c3::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn should_promote_to_read_only(self) -> bool {
        self.base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn with_should_promote_to_read_only(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_137c3::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn serial_number(self) -> u32 {
        self.base.internal_get_const_64_3de9d::<2, 29, { BitField_u32_2_29::base_kMask_80ef9 }, { base_kShift_e82a8 }>()
    }

    #[inline]
    pub unsafe fn with_serial_number(self, value: u32) -> Self {
        self.base.internal_with_BitField_u32_2_29_u32_const_70_80b6c(value)
    }
}

/// Whether or not to cache every instance: when we materialize a getter or
/// setter from an lazy AccessorPair, we rely on this cache to be able to
/// always return the same getter or setter. However, objects will be cloned
/// anyways, so it's not observable if we didn't cache an instance.
/// Furthermore, a badly behaved embedder might create an unlimited number of
/// objects, so we limit the cache for those cases.
pub type TemplateInfo_CachingMode = i32;
pub mod template_info_caching_mode {
    pub const kLimited: i32 = 0;
    pub const kUnlimited: i32 = 1;
}

impl TemplateInfo {
    #[inline]
    pub unsafe fn ProbeInstantiationsCache_93<ReturnType: Copy>(
        isolate: *mut Isolate,
        native_context: DirectHandle<NativeContext>,
        info: DirectHandle<Self>,
        caching_mode: TemplateInfo_CachingMode,
    ) -> MaybeHandle<ReturnType> {
        internal_Cast_T_SourceLocation_520_bf315::<Object, ReturnType>(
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
    pub flag_: __Cr_atomic_d82f7<FunctionTemplateInfo_Flags, __Cr___atomic_base_Flags_0_bec3c>,
    pub length_: i16,
    pub instance_type_: InstanceType,
    pub exception_context_: u32,
    pub callback_: internal_ExternalPointerMember_231d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTemplateInfo_Flags {
    pub base: BitFieldGroup<FunctionTemplateInfo_Flags, u32>,
}

impl FunctionTemplateInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn published(self) -> bool {
        self.base.internal_get_const_64_fa84f::<7, { BitField_bool_7_1::base_kMask_b92b5 }>()
    }

    #[inline]
    pub unsafe fn with_published(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_3af1f::<7, { BitField_bool_7_1::base_kMask_b92b5 }, { base_kShift_0b8df }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_start(self) -> InstanceType {
        self.base
            .internal_get_const_64_97d37::<8, { BitField_InstanceType_8_12::base_kMask_3874c }, { base_kShift_20d63 }>()
    }

    #[inline]
    pub unsafe fn with_allowed_receiver_instance_type_range_start(self, value: InstanceType) -> Self {
        self.base.with_InstanceType::<8, { BitField_InstanceType_8_12::base_kMask_3874c }, { base_kShift_20d63 }>(value)
    }

    #[inline]
    pub unsafe fn allowed_receiver_instance_type_range_end(self) -> InstanceType {
        self.base.internal_get_const_64_97d37::<20, { BitField_InstanceType_20_12::base_kMask_6099e }, { base_kShift_195f7 }>()
    }

    #[inline]
    pub unsafe fn with_allowed_receiver_instance_type_range_end(self, value: InstanceType) -> Self {
        self.base
            .with_InstanceType::<20, { BitField_InstanceType_20_12::base_kMask_6099e }, { base_kShift_195f7 }>(value)
    }
}

impl FunctionTemplateInfo {
    #[inline]
    pub unsafe fn GetOrCreateSharedFunctionInfo_LocalIsolate_ptr(
        isolate: *mut LocalIsolate,
        info: DirectHandle<Self>,
        maybe_name: DirectHandle<Name>,
    ) -> Handle<SharedFunctionInfo> {
        // We don't support streaming compilation of scripts with natives, so we
        // don't need an off-thread implementation of this.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub const kNoJSApiObjectType: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplateInfo {
    pub base: TemplateInfoWithProperties,
    pub constructor_: TaggedMember_42ea,
    pub data_: SmiBitFieldMember<ObjectTemplateInfo_Flags>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTemplateInfo_Flags {
    pub base: BitFieldGroup<ObjectTemplateInfo_Flags, u32>,
}

impl ObjectTemplateInfo_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn is_immutable_prototype(self) -> bool {
        self.base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn with_is_immutable_prototype(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_9d2a9::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn is_code_kind(self) -> bool {
        self.base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn with_is_code_kind(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_9d2a9::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                value,
            )
    }

    #[inline]
    pub unsafe fn embedder_field_count(self) -> i32 {
        self.base.internal_get_const_64_83e79::<2, 28, { BitField_i32_2_28::base_kMask_bce87 }, { base_kShift_e82a8 }>()
    }

    #[inline]
    pub unsafe fn with_embedder_field_count(self, value: i32) -> Self { self.base.with_BitField_i32_2_28(value) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateInfo {
    pub base: TemplateInfo,
    pub property_names_: TaggedMember_FixedArray,
}
