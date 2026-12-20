// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/api-callbacks-inl.h, src/objects/api-callbacks.h

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_object::{SideEffectType, side_effect_type};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::copies::base::logging::CmpNEImpl_SideEffectType_SideEffectType;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_u8_ptr_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::bit_field_group::{internal_BitFieldGroup_Flags_u32_6c21d, internal_BitFieldGroup_Flags_u32_e05de};
use crate::src::objects::casting::{Cast_JSObject_JSObject_Tagged, TryCast_JSGlobalObject_JSObject_Tagged};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::js_objects::JSGlobalObject;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::property_details::PropertyAttributes;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_JSGlobalObject, Tagged_JSObject, Tagged_Name, Tagged_Object, Tagged_Union_Smi_Foreign_Undefined, Tagged_a613,
};
use crate::src::objects::tagged_field::{
    TaggedMember_4598, TaggedMember_Name, TaggedMember_Object, TaggedMember_Union_Smi_Foreign_Undefined,
};
use crate::src::sandbox::external_pointer::{
    ExternalPointerMember_59_59, ExternalPointerMember_60_60, ExternalPointerMember_61_61, ExternalPointerMember_62_62,
    ExternalPointerMember_63_63, ExternalPointerMember_64_64, ExternalPointerMember_65_65, ExternalPointerMember_66_66,
    ExternalPointerMember_67_67, ExternalPointerMember_75_75, ExternalPointerMember_76_76,
};
use crate::src::sandbox::isolate::IsolateForSandbox;
use std::mem::offset_of;

impl AccessCheckInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).access_check_info_map());
        TaggedMember_Union_Smi_Foreign_Undefined::ctor_Undefined(
            &raw mut (*this).callback_,
            AllocationWitness::roots(witness).undefined_value(),
        );
        TaggedMember_4598::ctor(&raw mut (*this).named_interceptor_, Smi::zero());
        TaggedMember_4598::ctor(&raw mut (*this).indexed_interceptor_, Smi::zero());
        TaggedMember_Object::ctor_Undefined(
            &raw mut (*this).data_,
            AllocationWitness::roots(witness).undefined_value(),
        );
    }

    #[inline]
    pub unsafe fn callback(this: *const Self) -> Tagged_Union_Smi_Foreign_Undefined { (*this).callback_.load() }

    #[inline]
    pub unsafe fn set_callback(this: *mut Self, value: Tagged_Union_Smi_Foreign_Undefined, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_Foreign_Undefined::store(
            &raw mut (*this).callback_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn named_interceptor(this: *const Self) -> Tagged_a613 { (*this).named_interceptor_.load() }

    #[inline]
    pub unsafe fn set_named_interceptor(this: *mut Self, value: Tagged_a613, mode: WriteBarrierMode) {
        TaggedMember_4598::store(&raw mut (*this).named_interceptor_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn indexed_interceptor(this: *const Self) -> Tagged_a613 { (*this).indexed_interceptor_.load() }

    #[inline]
    pub unsafe fn set_indexed_interceptor(this: *mut Self, value: Tagged_a613, mode: WriteBarrierMode) {
        TaggedMember_4598::store(&raw mut (*this).indexed_interceptor_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> Tagged_Object { (*this).data_.load() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).data_, &raw mut (*this).base.base, value, mode);
    }
}

impl AccessorInfo {
    // AccessorInfo.
    #[inline]
    pub unsafe fn data(this: *const Self) -> Tagged_Object { (*this).data_.load() }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).data_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> Tagged_Name { (*this).name_.load() }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, value: Tagged_Name, mode: WriteBarrierMode) {
        TaggedMember_Name::store(&raw mut (*this).name_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> AccessorInfo_Flags { (*this).flags_ }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: AccessorInfo_Flags) { (*this).flags_ = value; }
}

impl InterceptorInfo {
    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).data_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> InterceptorInfo_Flags { (*this).flags_ }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: InterceptorInfo_Flags) { (*this).flags_ = value; }
}

impl AccessorInfo {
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
        HeapObject::ReadExternalPointerField_59_59(this as *const HeapObject, offset_of!(Self, getter_), isolate)
    }

    #[inline]
    pub unsafe fn init_getter(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        HeapObject::InitExternalPointerField_59(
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
        HeapObject::WriteExternalPointerField_59(this as *mut HeapObject, offset_of!(Self, getter_), isolate, value);
    }

    #[inline]
    pub unsafe fn remove_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::getter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::UnwrapRedirection(value);
        HeapObject::WriteExternalPointerField_59(this as *mut HeapObject, offset_of!(Self, getter_), isolate, value);
    }

    #[inline]
    pub unsafe fn set_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::WriteExternalPointerField_59(this as *mut HeapObject, offset_of!(Self, getter_), isolate, value);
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
    #[inline]
    pub unsafe fn init_setter(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        let the_value = initial_value as *const AccessorInfo_init_setter_C2440 as usize;
        HeapObject::InitExternalPointerField_60(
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
        HeapObject::WriteExternalPointerField_60(
            this as *mut HeapObject,
            offset_of!(Self, setter_),
            isolate,
            the_value,
        );
    }

    #[inline]
    pub unsafe fn setter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result =
            HeapObject::ReadExternalPointerField_60_60(this as *const HeapObject, offset_of!(Self, setter_), isolate);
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
    pub unsafe fn replace_on_access(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn set_replace_on_access(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_1_1(value));
    }

    #[inline]
    pub unsafe fn is_sloppy(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn set_is_sloppy(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_0_1(value));
    }

    #[inline]
    pub unsafe fn getter_side_effect_type(this: *const Self) -> SideEffectType {
        Self::flags(this).base.get_BitField_SideEffectType_2_2()
    }

    #[inline]
    pub unsafe fn set_getter_side_effect_type(this: *mut Self, value: SideEffectType) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_SideEffectType_2_2(value));
    }

    #[inline]
    pub unsafe fn setter_side_effect_type(this: *const Self) -> SideEffectType {
        Self::flags(this).setter_side_effect_type()
    }

    #[inline]
    pub unsafe fn set_setter_side_effect_type(this: *mut Self, value: SideEffectType) {
        let _cmp = CmpNEImpl_SideEffectType_SideEffectType(value, side_effect_type::kHasNoSideEffect);
        rt::check!(_cmp, V8_Fatal, c"value != SideEffectType::kHasNoSideEffect");
        Self::set_flags(this, Self::flags(this).with_setter_side_effect_type(value));
    }

    #[inline]
    pub unsafe fn initial_property_attributes(this: *const Self) -> PropertyAttributes {
        Self::flags(this).base.get_BitField_PropertyAttributes_6_3()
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
        HeapObject::WriteLazilyInitializedExternalPointerField_62(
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
        HeapObject::ReadExternalPointerField_62_62(this as *const HeapObject, offset_of!(Self, getter_), isolate)
    }

    #[inline]
    pub unsafe fn remove_named_getter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_getter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::UnwrapRedirection(value);
        HeapObject::WriteLazilyInitializedExternalPointerField_62(
            this as *mut HeapObject,
            offset_of!(Self, getter_),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_named_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::WriteLazilyInitializedExternalPointerField_62(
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
        HeapObject::WriteLazilyInitializedExternalPointerField_63(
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
        HeapObject::ReadExternalPointerField_63_63(this as *const HeapObject, offset_of!(Self, setter_), isolate)
    }

    #[inline]
    pub unsafe fn remove_named_setter_redirection(this: *mut Self, isolate: IsolateForSandbox) {
        let mut value = Self::named_setter_raw(this, isolate);
        if value == kNullAddress {
            return;
        }
        value = ExternalReference::UnwrapRedirection(value);
        HeapObject::WriteLazilyInitializedExternalPointerField_63(
            this as *mut HeapObject,
            offset_of!(Self, setter_),
            isolate,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_named_setter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        HeapObject::WriteLazilyInitializedExternalPointerField_63(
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
        let result =
            HeapObject::ReadExternalPointerField_61_61(this as *const HeapObject, offset_of!(Self, query_), isolate);
        result as *mut InterceptorInfo_named_query_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_query(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_query_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_61(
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
        let result = HeapObject::ReadExternalPointerField_64_64(
            this as *const HeapObject,
            offset_of!(Self, descriptor_),
            isolate,
        );
        result as *mut InterceptorInfo_named_descriptor_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_descriptor(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_descriptor_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_64(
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
        let result =
            HeapObject::ReadExternalPointerField_66_66(this as *const HeapObject, offset_of!(Self, deleter_), isolate);
        result as *mut InterceptorInfo_named_deleter_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_deleter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_deleter_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_66(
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
        let result = HeapObject::ReadExternalPointerField_67_67(
            this as *const HeapObject,
            offset_of!(Self, enumerator_),
            isolate,
        );
        result as *mut InterceptorInfo_named_enumerator_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_enumerator(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_enumerator_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_67(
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
        let result =
            HeapObject::ReadExternalPointerField_65_65(this as *const HeapObject, offset_of!(Self, definer_), isolate);
        result as *mut InterceptorInfo_named_definer_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_named_definer(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_named_definer_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_65(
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
    #[inline]
    pub unsafe fn indexed_getter(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result =
            HeapObject::ReadExternalPointerField_69_69(this as *const HeapObject, offset_of!(Self, getter_), isolate);
        result as *mut InterceptorInfo_indexed_getter_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_getter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_getter_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_69(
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
        let result =
            HeapObject::ReadExternalPointerField_70_70(this as *const HeapObject, offset_of!(Self, setter_), isolate);
        result as *mut InterceptorInfo_indexed_setter_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_setter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_setter_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_70(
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
        let result =
            HeapObject::ReadExternalPointerField_68_68(this as *const HeapObject, offset_of!(Self, query_), isolate);
        result as *mut InterceptorInfo_indexed_query_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_query(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_query_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_68(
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
        let result = HeapObject::ReadExternalPointerField_71_71(
            this as *const HeapObject,
            offset_of!(Self, descriptor_),
            isolate,
        );
        result as *mut InterceptorInfo_indexed_descriptor_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_descriptor(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_descriptor_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_71(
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
        let result =
            HeapObject::ReadExternalPointerField_73_73(this as *const HeapObject, offset_of!(Self, deleter_), isolate);
        result as *mut InterceptorInfo_indexed_deleter_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_deleter(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_deleter_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_73(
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
        let result = HeapObject::ReadExternalPointerField_74_74(
            this as *const HeapObject,
            offset_of!(Self, enumerator_),
            isolate,
        );
        result as *mut InterceptorInfo_indexed_enumerator_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_enumerator(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_enumerator_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_74(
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
        let result =
            HeapObject::ReadExternalPointerField_72_72(this as *const HeapObject, offset_of!(Self, definer_), isolate);
        result as *mut InterceptorInfo_indexed_definer_C2440 as usize
    }

    #[inline]
    pub unsafe fn set_indexed_definer(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_definer_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_72(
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
    #[inline]
    pub unsafe fn has_indexed_index_of(this: *const Self) -> bool {
        HeapObject::IsLazilyInitializedExternalPointerFieldInitialized(
            this as *const HeapObject,
            offset_of!(Self, index_of_),
        )
    }

    #[inline]
    pub unsafe fn indexed_index_of(this: *const Self, isolate: IsolateForSandbox) -> usize {
        let result =
            HeapObject::ReadExternalPointerField_75_75(this as *const HeapObject, offset_of!(Self, index_of_), isolate);
        result as *mut InterceptorInfo_indexed_index_of_C2440 as usize
    }

    #[inline]
    pub unsafe fn init_indexed_index_of(this: *mut Self) {
        HeapObject::SetupLazilyInitializedExternalPointerField(this as *mut HeapObject, offset_of!(Self, index_of_));
    }

    #[inline]
    pub unsafe fn set_indexed_index_of(this: *mut Self, isolate: IsolateForSandbox, value: usize) {
        let the_value = value as *const InterceptorInfo_set_indexed_index_of_C2440 as usize;
        HeapObject::WriteLazilyInitializedExternalPointerField_75(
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
        let result = HeapObject::ReadExternalPointerField_76_76(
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
        HeapObject::WriteLazilyInitializedExternalPointerField_76(
            this as *mut HeapObject,
            offset_of!(Self, iterable_to_list_),
            isolate,
            the_value,
        );
    }

    #[inline]
    pub unsafe fn can_intercept_symbols(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_0_1() }

    #[inline]
    pub unsafe fn set_can_intercept_symbols(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_0_1(value));
    }

    #[inline]
    pub unsafe fn non_masking(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_1_1() }

    #[inline]
    pub unsafe fn set_non_masking(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_1_1(value));
    }

    #[inline]
    pub unsafe fn is_named(this: *const Self) -> bool { Self::flags(this).named() }

    #[inline]
    pub unsafe fn has_no_side_effect(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_3_1() }

    #[inline]
    pub unsafe fn set_has_no_side_effect(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_3_1(value));
    }

    #[inline]
    pub unsafe fn has_dont_delete_property(this: *const Self) -> bool { Self::flags(this).base.get_BitField_bool_5_1() }

    #[inline]
    pub unsafe fn set_has_dont_delete_property(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_5_1(value));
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

// Returns holder object suitable for Api callbacks - in case the holder is
// JSGlobalObject returns respective JSGlobalProxy.
#[inline]
pub unsafe fn GetHolderForApi(holder: Tagged_JSObject) -> Tagged_JSObject {
    let mut global_object = Tagged_JSGlobalObject::new();
    if TryCast_JSGlobalObject_JSObject_Tagged(holder, &raw mut global_object) {
        let global_proxy = JSGlobalObject::global_proxy_for_api(global_object.op_arrow());
        return Tagged_JSObject::new_JSGlobalProxy(global_proxy);
    }
    Cast_JSObject_JSObject_Tagged(holder, SourceLocation::CurrentIfDebug())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo {
    pub base: HeapObject,
    pub data_: TaggedMember_Object,
    pub name_: TaggedMember_Name,
    pub getter_: ExternalPointerMember_59_59,
    pub setter_: ExternalPointerMember_60_60,
    pub flags_: AccessorInfo_Flags,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_6c21d,
}

impl AccessorInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_6c21d::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_6c21d::new() } }

    #[inline]
    pub unsafe fn setter_side_effect_type(self) -> SideEffectType { self.base.get_BitField_SideEffectType_4_2() }

    #[inline]
    pub unsafe fn with_setter_side_effect_type(self, value: SideEffectType) -> Self {
        self.base.with_BitField_SideEffectType_4_2(value)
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
    pub callback_: TaggedMember_Union_Smi_Foreign_Undefined,
    pub named_interceptor_: TaggedMember_4598,
    pub indexed_interceptor_: TaggedMember_4598,
    pub data_: TaggedMember_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo {
    pub base: HeapObject,
    pub data_: TaggedMember_Object,
    pub flags_: InterceptorInfo_Flags,
    pub getter_: ExternalPointerMember_62_62,
    pub setter_: ExternalPointerMember_63_63,
    pub query_: ExternalPointerMember_61_61,
    pub descriptor_: ExternalPointerMember_64_64,
    pub deleter_: ExternalPointerMember_66_66,
    pub enumerator_: ExternalPointerMember_67_67,
    pub definer_: ExternalPointerMember_65_65,
    pub index_of_: ExternalPointerMember_75_75,
    pub iterable_to_list_: ExternalPointerMember_76_76,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterceptorInfo_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_e05de,
}

impl InterceptorInfo_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_e05de::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_e05de::new() } }

    #[inline]
    pub unsafe fn named(self) -> bool { self.base.get_BitField_bool_2_1() }

    #[inline]
    pub unsafe fn with_named(self, value: bool) -> Self { self.base.with_BitField_bool_2_1(value) }
}

impl InterceptorInfo {
    pub const kOptionalPaddingOffset: i32 = (offset_of!(Self, flags_) + size_of::<u32>()) as i32;

    pub const kOptionalPaddingOffsetEnd: i32 = Self::kOptionalPaddingOffset - 1;

    pub const kEndOfStrongFieldsOffset: i32 = offset_of!(Self, flags_) as i32;

    pub const kSize: i32 = size_of::<Self>() as i32;
}
