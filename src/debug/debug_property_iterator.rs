// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-property-iterator.cc, src/debug/debug-property-iterator.h

use crate::include::v8_local_handle::{Local_Name, Local_Value};
use crate::include::v8_maybe::{
    Just_PropertyAttribute_148, Just_PropertyDescriptor, Maybe_PropertyAttribute, Maybe_PropertyAttributes,
    Maybe_PropertyDescriptor, Maybe_bool, Nothing_PropertyAttribute, Nothing_PropertyDescriptor,
};
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api::Utils;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::kStartAtReceiver;
use crate::src::copies::base::flags::Flags_NativeAccessorType_i32;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_DebugPropertyIterator;
use crate::src::debug::debug_interface::{PropertyIterator, native_accessor_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_JSAny, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Object, Handle_FixedArray,
    direct_handle_Object,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::{
    Cast_9359, Cast_AccessorInfo_Object_DirectHandle, Cast_JSTypedArray_a076, Cast_Name_Object_DirectHandle,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    IsAccessorInfo, IsJSDeferredModuleNamespace_Tagged_HeapObject, IsJSProxy_Tagged_HeapObject,
    IsJSTypedArray_Tagged_HeapObject,
};
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{ALL_PROPERTIES, ENUMERABLE_STRINGS, PropertyFilter};
use crate::src::objects::prototype::PrototypeIterator;

impl DebugPropertyIterator {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        skip_indices: bool,
    ) -> unique_ptr_DebugPropertyIterator {
        // Can't use std::make_unique as Ctor is private.
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, isolate, receiver, skip_indices);
        let mut iterator = unique_ptr_DebugPropertyIterator::new_a8b5(p_1);
        let _iterator = rt::guard(&raw mut iterator);
        if IsJSProxy_Tagged_HeapObject(receiver.op_deref().base) {
            Self::AdvanceToPrototype(iterator.op_arrow());
        }
        if !Self::FillKeysForCurrentPrototypeAndStage(iterator.op_arrow()) {
            return unique_ptr_DebugPropertyIterator::new_2e0b(std::ptr::null_mut::<rt::c_void>());
        }
        if Self::should_move_to_next_stage(iterator.op_arrow()) && !Self::AdvanceInternal(iterator.op_arrow()) {
            return unique_ptr_DebugPropertyIterator::new_2e0b(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_DebugPropertyIterator::new(&raw mut iterator)
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, receiver: DirectHandle_JSReceiver, skip_indices: bool) {
        *(this as *mut PropertyIterator) = PropertyIterator::new();
        (*this).base.vptr = &raw const DebugPropertyIterator_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        PrototypeIterator::ctor_DirectHandle_JSReceiver(
            &raw mut (*this).prototype_iterator_,
            isolate,
            receiver,
            kStartAtReceiver,
            PrototypeIterator::END_AT_NULL,
        );
        (*this).stage_ = Self::kExoticIndices;
        (*this).skip_indices_ = skip_indices;
        (*this).current_key_index_ = 0;
        (*this).current_keys_ =
            FactoryBase_Factory::empty_fixed_array(Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory);
        (*this).current_keys_length_ = 0;
        (*this).calculated_native_accessor_flags_ = false;
        (*this).native_accessor_flags_ = 0;
        (*this).is_own_ = true;
        (*this).is_done_ = false;
    }

    pub unsafe fn Done(this: *const Self) -> bool { (*this).is_done_ }

    pub unsafe fn AdvanceToPrototype(this: *mut Self) {
        (*this).stage_ = Self::kExoticIndices;
        (*this).is_own_ = false;
        if !PrototypeIterator::HasAccess(&raw const (*this).prototype_iterator_) {
            (*this).is_done_ = true;
        }
        PrototypeIterator::AdvanceIgnoringProxies(&raw mut (*this).prototype_iterator_);
        while !PrototypeIterator::IsAtEnd(&raw const (*this).prototype_iterator_)
            && IsJSProxy_Tagged_HeapObject(
                PrototypeIterator::GetCurrent_JSReceiver_PrototypeIterator_ref(&raw const (*this).prototype_iterator_)
                    .op_deref()
                    .base,
            )
        {
            PrototypeIterator::AdvanceIgnoringProxies(&raw mut (*this).prototype_iterator_);
        }
        if PrototypeIterator::IsAtEnd(&raw const (*this).prototype_iterator_) {
            (*this).is_done_ = true;
        }
    }

    pub unsafe fn AdvanceInternal(this: *mut Self) -> bool {
        (*this).current_key_index_ = (*this).current_key_index_.wrapping_add(1);
        (*this).calculated_native_accessor_flags_ = false;
        while Self::should_move_to_next_stage(this) {
            match (*this).stage_ {
                Self::kExoticIndices => {
                    (*this).stage_ = Self::kEnumerableStrings;
                }
                Self::kEnumerableStrings => {
                    (*this).stage_ = Self::kAllProperties;
                }
                Self::kAllProperties => {
                    Self::AdvanceToPrototype(this);
                }
                _ => {}
            }
            if !Self::FillKeysForCurrentPrototypeAndStage(this) {
                return false;
            }
        }
        true
    }

    pub unsafe fn is_native_accessor(this: *mut Self) -> bool {
        Self::CalculateNativeAccessorFlags(this);
        (*this).native_accessor_flags_ != 0
    }

    pub unsafe fn has_native_getter(this: *mut Self) -> bool {
        Self::CalculateNativeAccessorFlags(this);
        ((*this).native_accessor_flags_ & native_accessor_type::HasGetter) != 0
    }

    pub unsafe fn has_native_setter(this: *mut Self) -> bool {
        Self::CalculateNativeAccessorFlags(this);
        ((*this).native_accessor_flags_ & native_accessor_type::HasSetter) != 0
    }

    pub unsafe fn raw_name(this: *const Self) -> DirectHandle_Name {
        if (*this).stage_ as i32 == Self::kExoticIndices as i32 {
            DirectHandle_Name::new_String_(Factory::SizeToString(
                Isolate::factory((*this).isolate_),
                (*this).current_key_index_,
                true,
            ))
        } else {
            Cast_Name_Object_DirectHandle(
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::get(
                        (*this).current_keys_.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        (*this).current_key_index_ as u32,
                    ),
                    (*this).isolate_,
                ),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }

    pub unsafe fn name(this: *const Self) -> Local_Name { Utils::ToLocal(Self::raw_name(this)) }

    pub unsafe fn attributes(this: *mut Self) -> Maybe_PropertyAttribute {
        let receiver =
            PrototypeIterator::GetCurrent_JSReceiver_PrototypeIterator_ref(&raw const (*this).prototype_iterator_);
        let result = JSReceiver::GetPropertyAttributes_Isolate_ptr((*this).isolate_, receiver, Self::raw_name(this));
        if result.IsNothing() {
            return Nothing_PropertyAttribute();
        }
        Just_PropertyAttribute_148(Maybe_PropertyAttributes::FromJust(&raw const result))
    }

    pub unsafe fn descriptor(this: *mut Self) -> Maybe_PropertyDescriptor {
        let receiver =
            PrototypeIterator::GetCurrent_JSReceiver_PrototypeIterator_ref(&raw const (*this).prototype_iterator_);
        let mut descriptor = PropertyDescriptor::new();
        let did_get_descriptor = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
            (*this).isolate_,
            receiver,
            DirectHandle_Object::new_Name_DirectHandle_Name(Self::raw_name(this)),
            &raw mut descriptor,
        );
        if did_get_descriptor.IsNothing() {
            return Nothing_PropertyDescriptor();
        }
        if !Maybe_bool::FromJust_const(&raw const did_get_descriptor) {
            return Just_PropertyDescriptor(&mut {
                let mut v_1 = rt::room!(crate::src::debug::debug_interface::PropertyDescriptor);
                v_1.bits = 0;
                v_1.value = Local_Value::new();
                v_1.get = Local_Value::new();
                v_1.set = Local_Value::new();
                v_1
            });
        }
        Just_PropertyDescriptor(&mut {
            let mut v_2 = rt::room!(crate::src::debug::debug_interface::PropertyDescriptor);
            v_2.bits = 0;
            v_2.set_enumerable(PropertyDescriptor::enumerable(&raw const descriptor));
            v_2.set_has_enumerable(PropertyDescriptor::has_enumerable(&raw const descriptor));
            v_2.set_configurable(PropertyDescriptor::configurable(&raw const descriptor));
            v_2.set_has_configurable(PropertyDescriptor::has_configurable(&raw const descriptor));
            v_2.set_writable(PropertyDescriptor::writable(&raw const descriptor));
            v_2.set_has_writable(PropertyDescriptor::has_writable(&raw const descriptor));
            v_2.value = if PropertyDescriptor::has_value(&raw const descriptor) {
                Utils::ToLocal_Handle_JSAny(PropertyDescriptor::value(&raw const descriptor))
            } else {
                Local_Value::new()
            };
            v_2.get = if PropertyDescriptor::has_get(&raw const descriptor) {
                Utils::ToLocal_Handle_ba39(PropertyDescriptor::get(&raw const descriptor))
            } else {
                Local_Value::new()
            };
            v_2.set = if PropertyDescriptor::has_set(&raw const descriptor) {
                Utils::ToLocal_Handle_ba39(PropertyDescriptor::set(&raw const descriptor))
            } else {
                Local_Value::new()
            };
            v_2
        })
    }

    pub unsafe fn is_own(this: *mut Self) -> bool { (*this).is_own_ }

    pub unsafe fn is_array_index(this: *mut Self) -> bool {
        if (*this).stage_ as i32 == Self::kExoticIndices as i32 {
            return true;
        }
        let mut key = rt::room!(PropertyKey);
        PropertyKey::ctor_DirectHandle(&raw mut key, (*this).isolate_, Self::raw_name(this));
        key.is_element()
    }

    pub unsafe fn FillKeysForCurrentPrototypeAndStage(this: *mut Self) -> bool {
        (*this).current_key_index_ = 0;
        (*this).current_keys_ =
            FactoryBase_Factory::empty_fixed_array(Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory);
        (*this).current_keys_length_ = 0;
        if (*this).is_done_ {
            return true;
        }
        let receiver =
            PrototypeIterator::GetCurrent_JSReceiver_PrototypeIterator_ref(&raw const (*this).prototype_iterator_);
        if (*this).stage_ as i32 == Self::kExoticIndices as i32 {
            if (*this).skip_indices_ || !IsJSTypedArray_Tagged_HeapObject(receiver.op_deref().base) {
                return true;
            }
            let typed_array = Cast_JSTypedArray_a076(receiver, SourceLocation::CurrentIfDebug());
            (*this).current_keys_length_ = if JSArrayBufferView::WasDetached(
                typed_array.op_arrow().op_arrow().op_arrow() as *const JSArrayBufferView,
            ) {
                0
            } else {
                JSTypedArray::GetLength(typed_array.op_arrow().op_arrow().op_arrow())
            };
            return true;
        }
        if IsJSDeferredModuleNamespace_Tagged_HeapObject(receiver.op_deref().base)
            && Module::status(
                JSModuleNamespace::module(
                    Cast_9359(receiver, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow()
                        as *const JSModuleNamespace,
                )
                .op_arrow(),
            ) != Module::kEvaluated
        {
            return true;
        }
        let filter: PropertyFilter =
            if (*this).stage_ as i32 == Self::kEnumerableStrings as i32 { ENUMERABLE_STRINGS } else { ALL_PROPERTIES };
        if KeyAccumulator::GetKeys_Isolate_ptr(
            (*this).isolate_,
            receiver,
            key_collection_mode::kOwnOnly,
            filter,
            get_keys_conversion::kConvertToString,
            false,
            (*this).skip_indices_ || IsJSTypedArray_Tagged_HeapObject(receiver.op_deref().base),
        )
        .ToHandle_FixedArray(&raw mut (*this).current_keys_)
        {
            (*this).current_keys_length_ = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*(*this).current_keys_.op_arrow().op_arrow()).base.base,
            )) as usize;
            return true;
        }
        false
    }

    pub unsafe fn should_move_to_next_stage(this: *const Self) -> bool {
        !(*this).is_done_ && (*this).current_key_index_ >= (*this).current_keys_length_
    }
}

pub unsafe fn GetNativeAccessorDescriptorInternal(
    object: DirectHandle_JSReceiver,
    name: DirectHandle_Name,
) -> Flags_NativeAccessorType_i32 {
    let isolate = Isolate::Current();
    let mut key = rt::room!(PropertyKey);
    PropertyKey::ctor_DirectHandle(&raw mut key, isolate, name);
    if key.is_element() {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
        key,
        LookupIterator::OWN,
    );
    if !LookupIterator::IsFound(&raw const it) {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if LookupIterator::state(&raw const it) as i32 != LookupIterator::ACCESSOR as i32 {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    let structure = LookupIterator::GetAccessors(&raw const it);
    if !IsAccessorInfo(structure.op_deref()) {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    let mut result = Flags_NativeAccessorType_i32::new();
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::value_unavailable_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::IsValueUnavailable);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::arguments_iterator_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::array_length_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::bound_function_length_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::bound_function_name_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::function_name_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::function_length_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::function_prototype_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::module_namespace_property_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::string_length_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::value_unavailable_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::wrapped_function_length_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::wrapped_function_name_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    if structure
        .op_deref()
        .base
        .op_eq_1_usize(Factory::lazy_closure_accessor(Isolate::factory(isolate)).op_deref().base.base)
    {
        return Flags_NativeAccessorType_i32::new_NativeAccessorType(native_accessor_type::None_);
    }
    let accessor_info = Cast_AccessorInfo_Object_DirectHandle(structure, SourceLocation::CurrentIfDebug());
    if AccessorInfo::has_getter(accessor_info.op_arrow().op_arrow().op_arrow(), isolate) {
        Flags_NativeAccessorType_i32::op_or_assign(&raw mut result, native_accessor_type::HasGetter);
    }
    if AccessorInfo::has_setter(accessor_info.op_arrow().op_arrow().op_arrow(), isolate) {
        Flags_NativeAccessorType_i32::op_or_assign(&raw mut result, native_accessor_type::HasSetter);
    }
    result
}

impl DebugPropertyIterator {
    pub unsafe fn CalculateNativeAccessorFlags(this: *mut Self) {
        if (*this).calculated_native_accessor_flags_ {
            return;
        }
        if (*this).stage_ as i32 == Self::kExoticIndices as i32 {
            (*this).native_accessor_flags_ = 0;
        } else {
            let receiver =
                PrototypeIterator::GetCurrent_JSReceiver_PrototypeIterator_ref(&raw const (*this).prototype_iterator_);
            (*this).native_accessor_flags_ =
                GetNativeAccessorDescriptorInternal(receiver, Self::raw_name(this)).to_i32();
        }
        (*this).calculated_native_accessor_flags_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIterator {
    pub base: PropertyIterator,
    pub isolate_: *mut Isolate,
    pub prototype_iterator_: PrototypeIterator,
    pub stage_: DebugPropertyIterator_Enum,
    pub skip_indices_: bool,
    pub current_key_index_: usize,
    pub current_keys_: Handle_FixedArray,
    pub current_keys_length_: usize,
    pub calculated_native_accessor_flags_: bool,
    pub native_accessor_flags_: i32,
    pub is_own_: bool,
    pub is_done_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIterator_vtable {
    pub destroy: unsafe fn(*mut DebugPropertyIterator),
    pub delete: unsafe fn(*mut DebugPropertyIterator),
    pub Done: unsafe fn(*const DebugPropertyIterator) -> bool,
    pub Advance: unsafe fn(*mut DebugPropertyIterator) -> Maybe_bool,
    pub name: unsafe fn(*const DebugPropertyIterator) -> Local_Name,
    pub is_native_accessor: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub has_native_getter: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub has_native_setter: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub attributes: unsafe fn(*mut DebugPropertyIterator) -> Maybe_PropertyAttribute,
    pub descriptor: unsafe fn(*mut DebugPropertyIterator) -> Maybe_PropertyDescriptor,
    pub is_own: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub is_array_index: unsafe fn(*mut DebugPropertyIterator) -> bool,
}

pub static DebugPropertyIterator_VTABLE: rt::Const<(rt::VTable<DebugPropertyIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugPropertyIterator_vtable {
            destroy: DebugPropertyIterator::dtor,
            delete: |p0| unsafe {
                DebugPropertyIterator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Done: DebugPropertyIterator::Done,
            Advance: DebugPropertyIterator::Advance,
            name: DebugPropertyIterator::name,
            is_native_accessor: DebugPropertyIterator::is_native_accessor,
            has_native_getter: DebugPropertyIterator::has_native_getter,
            has_native_setter: DebugPropertyIterator::has_native_setter,
            attributes: DebugPropertyIterator::attributes,
            descriptor: DebugPropertyIterator::descriptor,
            is_own: DebugPropertyIterator::is_own,
            is_array_index: DebugPropertyIterator::is_array_index,
        },
    },));

impl DebugPropertyIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PropertyIterator::dtor(this as *mut PropertyIterator); }
}

pub type DebugPropertyIterator_Enum = u32;
impl DebugPropertyIterator {
    pub const kExoticIndices: DebugPropertyIterator_Enum = 0;
    pub const kEnumerableStrings: DebugPropertyIterator_Enum = 1;
    pub const kAllProperties: DebugPropertyIterator_Enum = 2;
}
