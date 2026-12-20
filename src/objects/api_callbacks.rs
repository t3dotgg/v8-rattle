// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/api-callbacks-inl.h, src/objects/api-callbacks.h

use crate::include::v8_internal::{
    Internals, kAccessorInfoGetterTag, kAccessorInfoSetterTag, kApiIndexedPropertyDefinerCallbackTag,
    kApiIndexedPropertyDeleterCallbackTag, kApiIndexedPropertyDescriptorCallbackTag,
    kApiIndexedPropertyEnumeratorCallbackTag, kApiIndexedPropertyGetterCallbackTag,
    kApiIndexedPropertyIndexOfCallbackTag, kApiIndexedPropertyQueryCallbackTag, kApiIndexedPropertySetterCallbackTag,
    kApiNamedPropertyDefinerCallbackTag, kApiNamedPropertyDeleterCallbackTag, kApiNamedPropertyDescriptorCallbackTag,
    kApiNamedPropertyEnumeratorCallbackTag, kApiNamedPropertyGetterCallbackTag, kApiNamedPropertySetterCallbackTag,
    kNullAddress,
};
use crate::include::v8_object::{SideEffectType, side_effect_type};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::bit_field::{
    BitField_SideEffectType_2_2, BitField_SideEffectType_4_2, BitField_bool_0_1, BitField_bool_1_1, BitField_bool_2_1,
    BitField_bool_3_1, BitField_bool_5_1, BitField_u32_6_3, base_kShift_148a0, base_kShift_185f4, base_kShift_1b599,
    base_kShift_26d4c, base_kShift_41d33, base_kShift_aba77, base_kShift_e82a8,
};
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_301d5};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_u8_ptr_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{TryCast_JSGlobalObject_JSObject_Tagged, internal_Cast_T_SourceLocation_520_d1ea1};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::property_details::PropertyAttributes;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::{Union_Smi_Foreign_Undefined, Union_Smi_InterceptorInfo_Undefined};
use crate::src::sandbox::external_pointer::{internal_ExternalPointerMember_231d9, internal_ExternalPointerMember_b9afb};
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::offset_of;

// Make sure that Api can read Data value from both AccessorInfo and
// InterceptorInfo without checking the type.
const _: () = assert!(Internals::kCallbackInfoDataOffset as usize == offset_of!(AccessorInfo, data_));

const _: () = assert!(Internals::kCallbackInfoDataOffset as usize == offset_of!(InterceptorInfo, data_));

impl AccessCheckInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).access_check_info_map());
        <TaggedMember<Union_Smi_Foreign_Undefined>>::internal_ctor_T_77_4f343::<Undefined>(
            &raw mut (*this).callback_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        <TaggedMember<Union_Smi_InterceptorInfo_Undefined>>::internal_ctor_Tagged_Smi_111e7(
            &raw mut (*this).named_interceptor_,
            Smi::zero(),
        );
        <TaggedMember<Union_Smi_InterceptorInfo_Undefined>>::internal_ctor_Tagged_Smi_111e7(
            &raw mut (*this).indexed_interceptor_,
            Smi::zero(),
        );
        <TaggedMember<Object>>::internal_ctor_T_77_39d19::<Undefined>(
            &raw mut (*this).data_,
            AllocationWitness::roots(witness).undefined_value(),
        );
    }

    #[inline]
    pub unsafe fn callback(this: *const Self) -> internal_Tagged_351e1<Union_Smi_Foreign_Undefined, Tagged_Object> {
        (*this).callback_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_callback(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_Foreign_Undefined, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_Foreign_Undefined>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).callback_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn named_interceptor(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_Smi_InterceptorInfo_Undefined, Tagged_Object> {
        (*this).named_interceptor_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_named_interceptor(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_InterceptorInfo_Undefined, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_InterceptorInfo_Undefined>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).named_interceptor_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn indexed_interceptor(
        this: *const Self,
    ) -> internal_Tagged_351e1<Union_Smi_InterceptorInfo_Undefined, Tagged_Object> {
        (*this).indexed_interceptor_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_indexed_interceptor(
        this: *mut Self,
        value: internal_Tagged_351e1<Union_Smi_InterceptorInfo_Undefined, Tagged_Object>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union_Smi_InterceptorInfo_Undefined>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).indexed_interceptor_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> Tagged_Object { (*this).data_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(&raw mut (*this).data_, &raw mut (*this).base.base, value, mode);
    }
}

impl AccessorInfo {
    /// AccessorInfo.
    #[inline]
    pub unsafe fn data(this: *const Self) -> Tagged_Object { (*this).data_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(&raw mut (*this).data_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> internal_Tagged_c3d49<Name> { (*this).name_.internal_load_const_2c95f() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: internal_Tagged_c3d49<Name>, mode: WriteBarrierMode) {
        <TaggedMember<Name>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).name_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> AccessorInfo_Flags { (*this).flags_ }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: AccessorInfo_Flags) { (*this).flags_ = value; }
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(&raw mut (*this).data_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> InterceptorInfo_Flags { (*this).flags_ }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: InterceptorInfo_Flags) { (*this).flags_ = value; }
}

impl AccessorInfo {
    /// C function pointer that can be called from native code.
    #[inline]
    pub unsafe fn getter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let value = Self::getter_raw(this, isolate);
        if value == kNullAddress {
            return kNullAddress;
        }
        ExternalReference::UnwrapRedirection(value)
    }

    #[inline]
    pub unsafe fn getter_raw(this: *const Self, isolate: IsolateForSandbox) -> usize {
        HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<{ kAccessorInfoGetterTag }>(
            this as *const HeapObject,
            offset_of!(Self, getter_),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn init_getter(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        HeapObject::InitExternalPointerField::<59>(
            this as *mut HeapObject,
            offset_of!(Self, getter_),
            isolate,
            initial_value,
            UPDATE_WRITE_BARRIER,
        );
        Self::init_getter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn init_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::getter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::Redirect(value, ExternalReference::DIRECT_GETTER_CALL);
        HeapObject::WriteExternalPointerField::<59>(this as *mut HeapObject, offset_of!(Self, getter_), isolate, value);
    }

    #[inline]
    pub unsafe fn remove_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::getter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::UnwrapRedirection(value);
        HeapObject::WriteExternalPointerField::<59>(this as *mut HeapObject, offset_of!(Self, getter_), isolate, value);
    }

    #[inline]
    pub unsafe fn set_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::WriteExternalPointerField::<59>(this as *mut HeapObject, offset_of!(Self, getter_), isolate, value);
        Self::init_getter_redirection(this, isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo_set_setter_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo_init_setter_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo_setter_C2440 {
    pub _empty: u8,
}

impl AccessorInfo {
    /// The field contains the address of the C function.
    #[inline]
    pub unsafe fn init_setter(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        let the_value = initial_value as *const AccessorInfo_init_setter_C2440 as usize;
        HeapObject::InitExternalPointerField::<60>(
            this as *mut HeapObject,
            offset_of!(Self, setter_),
            isolate,
            the_value,
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_setter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const AccessorInfo_set_setter_C2440 as usize;
        HeapObject::WriteExternalPointerField::<60>(
            this as *mut HeapObject,
            offset_of!(Self, setter_),
            isolate,
            the_value,
        );
    }

    #[inline]
    pub unsafe fn setter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kAccessorInfoSetterTag },
        >(this as *const HeapObject, offset_of!(Self, setter_), isolate);
        result as *mut AccessorInfo_setter_C2440 as usize
    }

    #[inline]
    pub unsafe fn has_getter(this: *mut Self, isolate: *mut Isolate) -> bool {
        Self::getter(this, IsolateForSandbox::new_Isolate(isolate)) != kNullAddress
    }

    #[inline]
    pub unsafe fn has_setter(this: *mut Self, isolate: *mut Isolate) -> bool {
        Self::setter(this, IsolateForSandbox::new_Isolate(isolate)) != kNullAddress
    }

    #[inline]
    pub unsafe fn replace_on_access(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn set_replace_on_access(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_583ef::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn is_sloppy(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn set_is_sloppy(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_583ef::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn getter_side_effect_type(this: *const Self) -> SideEffectType {
        Self::flags(this).base.internal_get_const_64_83e79::<2, 2, { BitField_SideEffectType_2_2::base_kMask_e64d5 }, { base_kShift_e82a8 }>()
    }

    #[inline]
    pub unsafe fn set_getter_side_effect_type(this: *mut Self, value: SideEffectType) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with_SideEffectType::<2, { BitField_SideEffectType_2_2::base_kMask_e64d5 }, { base_kShift_e82a8 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn setter_side_effect_type(this: *const Self) -> SideEffectType {
        Self::flags(this).setter_side_effect_type()
    }

    #[inline]
    pub unsafe fn set_setter_side_effect_type(this: *mut Self, value: SideEffectType) {
        // We do not support describing setters as having no side effect, since
        // calling set accessors must go through a store bytecode. Store bytecodes
        // support checking receivers for temporary objects, but still expect
        // the receiver to be written to.
        let _cmp = base_CmpNEImpl_T_T_425_301d5(value, side_effect_type::kHasNoSideEffect);
        rt::check!(_cmp, V8_Fatal, c"value != SideEffectType::kHasNoSideEffect");
        Self::set_flags(this, Self::flags(this).with_setter_side_effect_type(value));
    }

    /// The property attributes used when an API object template is instantiated
    /// for the first time. Changing of this value afterwards does not affect
    /// the actual attributes of a property.
    #[inline]
    pub unsafe fn initial_property_attributes(this: *const Self) -> PropertyAttributes {
        Self::flags(this)
            .base
            .internal_get_const_64_3de9d::<6, 3, { BitField_u32_6_3::base_kMask_31512 }, { base_kShift_1b599 }>()
    }

    #[inline]
    pub unsafe fn set_initial_property_attributes(this: *mut Self, value: PropertyAttributes) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_PropertyAttributes_6_3(value));
    }

    #[inline]
    pub unsafe fn RemoveCallbackRedirectionForSerialization(this: *mut Self, isolate: IsolateForSandbox) {
        Self::remove_getter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn RestoreCallbackRedirectionAfterDeserialization(this: *mut Self, isolate: IsolateForSandbox) {
        Self::init_getter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        if Self::kOptionalPaddingOffsetEnd + 1 - Self::kOptionalPaddingOffset == 0 {
            return;
        }
        fill_n_u8_ptr_i32_i32(
            HeapObject::address(this as *const HeapObject).wrapping_add(Self::kOptionalPaddingOffset as usize)
                as *mut u8,
            Self::kOptionalPaddingOffsetEnd + 1 - Self::kOptionalPaddingOffset,
            &0,
        );
    }
}

impl InterceptorInfo {
    /// Convenient predicates without named/indexed prefix.
    #[inline]
    pub unsafe fn has_getter(this: *const Self) -> bool { Self::has_named_getter(this) }

    #[inline]
    pub unsafe fn has_setter(this: *const Self) -> bool { Self::has_named_setter(this) }

    #[inline]
    pub unsafe fn has_query(this: *const Self) -> bool { Self::has_named_query(this) }

    #[inline]
    pub unsafe fn has_descriptor(this: *const Self) -> bool { Self::has_named_descriptor(this) }

    #[inline]
    pub unsafe fn has_deleter(this: *const Self) -> bool { Self::has_named_deleter(this) }

    #[inline]
    pub unsafe fn has_definer(this: *const Self) -> bool { Self::has_named_definer(this) }

    #[inline]
    pub unsafe fn has_enumerator(this: *const Self) -> bool { Self::has_named_enumerator(this) }

    #[inline]
    pub unsafe fn has_index_of(this: *const Self) -> bool { Self::has_indexed_index_of(this) }

    /// Accessor callbacks for named interceptors.
    #[inline]
    pub unsafe fn has_named_getter(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, getter_),
        )
    }

    #[inline]
    pub unsafe fn init_named_getter(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, getter_));
    }

    #[inline]
    pub unsafe fn init_named_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_getter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::Redirect(value, ExternalReference::DIRECT_GETTER_CALL);
        HeapObject::WriteLazilyInitializedExternalPointerField::<62>(
            this as *mut HeapObject,
            offset_of!(Self, getter_),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn named_getter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = Self::named_getter_raw(this, isolate);
        if result == kNullAddress {
            return kNullAddress;
        }
        ExternalReference::UnwrapRedirection(result)
    }

    #[inline]
    pub unsafe fn named_getter_raw(this: *const Self, isolate: IsolateForSandbox) -> usize {
        HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiNamedPropertyGetterCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, getter_), isolate)
    }

    #[inline]
    pub unsafe fn remove_named_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_getter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::UnwrapRedirection(value);
        HeapObject::WriteLazilyInitializedExternalPointerField::<62>(
            this as *mut HeapObject,
            offset_of!(Self, getter_),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_named_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::WriteLazilyInitializedExternalPointerField::<62>(
            this as *mut HeapObject,
            offset_of!(Self, getter_),
            isolate,
            value,
        );
        Self::init_named_getter_redirection(this, isolate);
    }

    #[inline]
    pub unsafe fn has_named_setter(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, setter_),
        )
    }

    #[inline]
    pub unsafe fn init_named_setter(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, setter_));
    }

    #[inline]
    pub unsafe fn init_named_setter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_setter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::Redirect(value, ExternalReference::DIRECT_SETTER_CALL);
        HeapObject::WriteLazilyInitializedExternalPointerField::<63>(
            this as *mut HeapObject,
            offset_of!(Self, setter_),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn named_setter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = Self::named_setter_raw(this, isolate);
        if result == kNullAddress {
            return kNullAddress;
        }
        ExternalReference::UnwrapRedirection(result)
    }

    #[inline]
    pub unsafe fn named_setter_raw(this: *const Self, isolate: IsolateForSandbox) -> usize {
        HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiNamedPropertySetterCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, setter_), isolate)
    }

    #[inline]
    pub unsafe fn remove_named_setter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_setter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::UnwrapRedirection(value);
        HeapObject::WriteLazilyInitializedExternalPointerField::<63>(
            this as *mut HeapObject,
            offset_of!(Self, setter_),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_named_setter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::WriteLazilyInitializedExternalPointerField::<63>(
            this as *mut HeapObject,
            offset_of!(Self, setter_),
            isolate,
            value,
        );
        Self::init_named_setter_redirection(this, isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_named_query_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_named_query_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_query(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, query_),
        )
    }

    #[inline]
    pub unsafe fn init_named_query(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, query_));
    }

    #[inline]
    pub unsafe fn named_query(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_3847b::<61>(
            this as *const HeapObject,
            offset_of!(Self, query_),
            isolate,
        );
        result as *mut InterceptorInfo_named_query_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_query(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_query_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<61>(
            this as *mut HeapObject,
            offset_of!(Self, query_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_named_descriptor_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_named_descriptor_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_descriptor(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, descriptor_),
        )
    }

    #[inline]
    pub unsafe fn init_named_descriptor(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, descriptor_));
    }

    #[inline]
    pub unsafe fn named_descriptor(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiNamedPropertyDescriptorCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, descriptor_), isolate);
        result as *mut InterceptorInfo_named_descriptor_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_descriptor(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_descriptor_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<64>(
            this as *mut HeapObject,
            offset_of!(Self, descriptor_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_named_deleter_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_named_deleter_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_deleter(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, deleter_),
        )
    }

    #[inline]
    pub unsafe fn init_named_deleter(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, deleter_));
    }

    #[inline]
    pub unsafe fn named_deleter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiNamedPropertyDeleterCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, deleter_), isolate);
        result as *mut InterceptorInfo_named_deleter_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_deleter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_deleter_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<66>(
            this as *mut HeapObject,
            offset_of!(Self, deleter_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_named_enumerator_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_named_enumerator_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_enumerator(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, enumerator_),
        )
    }

    #[inline]
    pub unsafe fn init_named_enumerator(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, enumerator_));
    }

    #[inline]
    pub unsafe fn named_enumerator(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiNamedPropertyEnumeratorCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, enumerator_), isolate);
        result as *mut InterceptorInfo_named_enumerator_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_enumerator(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_enumerator_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<67>(
            this as *mut HeapObject,
            offset_of!(Self, enumerator_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_named_definer_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_named_definer_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_named_definer(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, definer_),
        )
    }

    #[inline]
    pub unsafe fn init_named_definer(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, definer_));
    }

    #[inline]
    pub unsafe fn named_definer(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiNamedPropertyDefinerCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, definer_), isolate);
        result as *mut InterceptorInfo_named_definer_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_definer(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_definer_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<65>(
            this as *mut HeapObject,
            offset_of!(Self, definer_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_getter_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_getter_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    /// Accessor callbacks for indexed interceptors.
    #[inline]
    pub unsafe fn indexed_getter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiIndexedPropertyGetterCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, getter_), isolate);
        result as *mut InterceptorInfo_indexed_getter_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_getter_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<69>(
            this as *mut HeapObject,
            offset_of!(Self, getter_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_setter_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_setter_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_setter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiIndexedPropertySetterCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, setter_), isolate);
        result as *mut InterceptorInfo_indexed_setter_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_setter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_setter_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<70>(
            this as *mut HeapObject,
            offset_of!(Self, setter_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_query_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_query_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_query(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiIndexedPropertyQueryCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, query_), isolate);
        result as *mut InterceptorInfo_indexed_query_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_query(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_query_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<68>(
            this as *mut HeapObject,
            offset_of!(Self, query_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_descriptor_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_descriptor_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_descriptor(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiIndexedPropertyDescriptorCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, descriptor_), isolate);
        result as *mut InterceptorInfo_indexed_descriptor_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_descriptor(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_descriptor_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<71>(
            this as *mut HeapObject,
            offset_of!(Self, descriptor_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_deleter_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_deleter_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_deleter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiIndexedPropertyDeleterCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, deleter_), isolate);
        result as *mut InterceptorInfo_indexed_deleter_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_deleter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_deleter_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<73>(
            this as *mut HeapObject,
            offset_of!(Self, deleter_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_enumerator_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_enumerator_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_enumerator(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiIndexedPropertyEnumeratorCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, enumerator_), isolate);
        result as *mut InterceptorInfo_indexed_enumerator_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_enumerator(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_enumerator_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<74>(
            this as *mut HeapObject,
            offset_of!(Self, enumerator_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_definer_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_definer_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn indexed_definer(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiIndexedPropertyDefinerCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, definer_), isolate);
        result as *mut InterceptorInfo_indexed_definer_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_definer(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_definer_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<72>(
            this as *mut HeapObject,
            offset_of!(Self, definer_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_index_of_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_index_of_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    /// Indexed interceptor-only callbacks.
    #[inline]
    pub unsafe fn has_indexed_index_of(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, index_of_),
        )
    }

    #[inline]
    pub unsafe fn indexed_index_of(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_ca5bd::<
            { kApiIndexedPropertyIndexOfCallbackTag },
        >(this as *const HeapObject, offset_of!(Self, index_of_), isolate);
        result as *mut InterceptorInfo_indexed_index_of_C2440 as usize
    }

    #[inline]
    pub unsafe fn init_indexed_index_of(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, index_of_));
    }

    #[inline]
    pub unsafe fn set_indexed_index_of(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_index_of_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<75>(
            this as *mut HeapObject,
            offset_of!(Self, index_of_),
            isolate,
            the_value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_indexed_iterable_to_list_C2440 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_set_indexed_iterable_to_list_C2440 {
    pub _empty: u8,
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn has_indexed_iterable_to_list(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, iterable_to_list_),
        )
    }

    #[inline]
    pub unsafe fn indexed_iterable_to_list(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result = HeapObject::internal_ReadExternalPointerField_usize_IsolateForSandbox_const_75_3847b::<76>(
            this as *const HeapObject,
            offset_of!(Self, iterable_to_list_),
            isolate,
        );
        result as *mut InterceptorInfo_indexed_iterable_to_list_C2440 as usize
    }

    #[inline]
    pub unsafe fn init_indexed_iterable_to_list(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(
            this as *mut HeapObject,
            offset_of!(Self, iterable_to_list_),
        );
    }

    #[inline]
    pub unsafe fn set_indexed_iterable_to_list(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_iterable_to_list_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField::<76>(
            this as *mut HeapObject,
            offset_of!(Self, iterable_to_list_),
            isolate,
            the_value,
        );
    }

    #[inline]
    pub unsafe fn can_intercept_symbols(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<0, { BitField_bool_0_1::base_kMask_7f9bd }>()
    }

    #[inline]
    pub unsafe fn set_can_intercept_symbols(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_50523::<0, { BitField_bool_0_1::base_kMask_7f9bd }, { base_kShift_185f4 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn non_masking(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<1, { BitField_bool_1_1::base_kMask_abb4b }>()
    }

    #[inline]
    pub unsafe fn set_non_masking(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_50523::<1, { BitField_bool_1_1::base_kMask_abb4b }, { base_kShift_41d33 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn is_named(this: *const Self) -> bool { Self::flags(this).named() }

    #[inline]
    pub unsafe fn has_no_side_effect(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<3, { BitField_bool_3_1::base_kMask_5ca20 }>()
    }

    #[inline]
    pub unsafe fn set_has_no_side_effect(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_50523::<3, { BitField_bool_3_1::base_kMask_5ca20 }, { base_kShift_26d4c }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn has_dont_delete_property(this: *const Self) -> bool {
        Self::flags(this).base.internal_get_const_64_fa84f::<5, { BitField_bool_5_1::base_kMask_1b288 }>()
    }

    #[inline]
    pub unsafe fn set_has_dont_delete_property(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .internal_with_bool_const_70_50523::<5, { BitField_bool_5_1::base_kMask_1b288 }, { base_kShift_aba77 }>(
                    value,
                ),
        );
    }

    #[inline]
    pub unsafe fn RemoveCallbackRedirectionForSerialization(this: *mut Self, isolate: IsolateForSandbox) {
        if Self::is_named(this) {
            Self::remove_named_getter_redirection(this, isolate);
            Self::remove_named_setter_redirection(this, isolate);
        }
    }

    #[inline]
    pub unsafe fn RestoreCallbackRedirectionAfterDeserialization(this: *mut Self, isolate: IsolateForSandbox) {
        if Self::is_named(this) {
            Self::init_named_getter_redirection(this, isolate);
            Self::init_named_setter_redirection(this, isolate);
        }
    }

    #[inline]
    pub unsafe fn clear_padding(this: *mut Self) {
        if Self::kOptionalPaddingOffsetEnd + 1 - Self::kOptionalPaddingOffset == 0 {
            return;
        }
        fill_n_u8_ptr_i32_i32(
            HeapObject::address(this as *const HeapObject).wrapping_add(Self::kOptionalPaddingOffset as usize)
                as *mut u8,
            Self::kOptionalPaddingOffsetEnd + 1 - Self::kOptionalPaddingOffset,
            &0,
        );
    }
}

/// Returns holder object suitable for Api callbacks - in case the holder is
/// JSGlobalObject returns respective JSGlobalProxy.
#[inline]
pub unsafe fn GetHolderForApi(holder: internal_Tagged_c3d49<JSObject>) -> internal_Tagged_c3d49<JSObject> {
    let mut global_object = <internal_Tagged_c3d49<JSGlobalObject>>::new();
    if TryCast_JSGlobalObject_JSObject_Tagged(holder, &raw mut global_object) {
        let global_proxy = JSGlobalObject::global_proxy_for_api(global_object.op_arrow());
        return <internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<JSGlobalProxy>(global_proxy);
    }
    internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSObject>(holder, SourceLocation::CurrentIfDebug())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo {
    pub base: HeapObject,
    pub data_: TaggedMember<Object>,
    pub name_: TaggedMember<Name>,
    pub getter_: internal_ExternalPointerMember_231d9,
    pub setter_: internal_ExternalPointerMember_b9afb,
    pub flags_: AccessorInfo_Flags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo_Flags {
    pub base: BitFieldGroup<AccessorInfo_Flags, u32>,
}

impl AccessorInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn setter_side_effect_type(self) -> SideEffectType {
        self.base.internal_get_const_64_83e79::<4, 2, { BitField_SideEffectType_4_2::base_kMask_7d49d }, { base_kShift_148a0 }>()
    }

    #[inline]
    pub unsafe fn with_setter_side_effect_type(self, value: SideEffectType) -> Self {
        self.base
            .with_SideEffectType::<4, { BitField_SideEffectType_4_2::base_kMask_7d49d }, { base_kShift_148a0 }>(value)
    }
}

impl AccessorInfo {
    pub const kOptionalPaddingOffset: i32 = (offset_of!(Self, flags_) + size_of::<u32>()) as i32;

    pub const kOptionalPaddingOffsetEnd: i32 = Self::kOptionalPaddingOffset - 1;

    pub const kEndOfStrongFieldsOffset: i32 = offset_of!(Self, getter_) as i32;

    pub const kSize: i32 = size_of::<Self>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessCheckInfo {
    pub base: Struct,
    pub callback_: TaggedMember<Union_Smi_Foreign_Undefined>,
    pub named_interceptor_: TaggedMember<Union_Smi_InterceptorInfo_Undefined>,
    pub indexed_interceptor_: TaggedMember<Union_Smi_InterceptorInfo_Undefined>,
    pub data_: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo {
    pub base: HeapObject,
    pub data_: TaggedMember<Object>,
    pub flags_: InterceptorInfo_Flags,
    pub getter_: internal_ExternalPointerMember_231d9,
    pub setter_: internal_ExternalPointerMember_231d9,
    pub query_: internal_ExternalPointerMember_b9afb,
    pub descriptor_: internal_ExternalPointerMember_b9afb,
    pub deleter_: internal_ExternalPointerMember_b9afb,
    pub enumerator_: internal_ExternalPointerMember_b9afb,
    pub definer_: internal_ExternalPointerMember_b9afb,
    pub index_of_: internal_ExternalPointerMember_b9afb,
    pub iterable_to_list_: internal_ExternalPointerMember_b9afb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_Flags {
    pub base: BitFieldGroup<InterceptorInfo_Flags, u32>,
}

impl InterceptorInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn named(self) -> bool {
        self.base.internal_get_const_64_fa84f::<2, { BitField_bool_2_1::base_kMask_79836 }>()
    }

    #[inline]
    pub unsafe fn with_named(self, value: bool) -> Self {
        self.base
            .internal_with_bool_const_70_50523::<2, { BitField_bool_2_1::base_kMask_79836 }, { base_kShift_e82a8 }>(
                value,
            )
    }
}

impl InterceptorInfo {
    pub const kOptionalPaddingOffset: i32 = (offset_of!(Self, flags_) + size_of::<u32>()) as i32;

    pub const kOptionalPaddingOffsetEnd: i32 = Self::kOptionalPaddingOffset - 1;

    pub const kEndOfStrongFieldsOffset: i32 = offset_of!(Self, flags_) as i32;

    pub const kSize: i32 = size_of::<Self>() as i32;
}
