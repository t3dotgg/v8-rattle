// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-property-iterator.cc, src/debug/debug-property-iterator.h

use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{
    Maybe, Nothing_PropertyDescriptor, v8_Just_T_148_a65d7, v8_Just_T_148_b0ff5, v8_Nothing_135_f3b17,
};
use crate::include::v8_object::PropertyAttribute;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::unique_ptr::unique_ptr_DebugPropertyIterator;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::kStartAtReceiver;
use crate::src::debug::debug_interface::{PropertyDescriptor, PropertyIterator, native_accessor_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    IsAccessorInfo, IsJSDeferredModuleNamespace_Tagged_HeapObject, IsJSProxy_Tagged_HeapObject,
    IsJSTypedArray_Tagged_HeapObject,
};
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module};
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{ALL_PROPERTIES, ENUMERABLE_STRINGS, PropertyFilter};
use crate::src::objects::prototype::PrototypeIterator;
use crate::src::objects::string::String_;
use crate::src::objects::union::{JSAny, Union_Smi_HeapNumber_7edb};

impl DebugPropertyIterator {
    pub unsafe fn Create(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        skip_indices: bool,
    ) -> unique_ptr_DebugPropertyIterator {
        // Can't use std::make_unique as Ctor is private.
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, isolate, receiver, skip_indices);
        let mut iterator = unique_ptr_DebugPropertyIterator::new_165(p_1);
        let _iterator = rt::guard(&raw mut iterator);
        if IsJSProxy_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
            Self::AdvanceToPrototype(iterator.op_arrow());
        }
        if !Self::FillKeysForCurrentPrototypeAndStage(iterator.op_arrow()) {
            return unique_ptr_DebugPropertyIterator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if Self::should_move_to_next_stage(iterator.op_arrow()) && !Self::AdvanceInternal(iterator.op_arrow()) {
            return unique_ptr_DebugPropertyIterator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr_DebugPropertyIterator::new(&raw mut iterator)
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, receiver: DirectHandle<JSReceiver>, skip_indices: bool) {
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
        (*this).current_keys_ = FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(Isolate::factory(
            (*this).isolate_,
        )
            as *mut FactoryBase<Factory>);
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
                PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSReceiver>(
                    &raw const (*this).prototype_iterator_,
                )
                .internal_op_deref_const_6bcd5()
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

    pub unsafe fn raw_name(this: *const Self) -> DirectHandle<Name> {
        if (*this).stage_ == Self::kExoticIndices {
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(Factory::SizeToString(
                Isolate::factory((*this).isolate_),
                (*this).current_key_index_,
                true,
            ))
        } else {
            internal_Cast_T_SourceLocation_520_cef79::<Object, Name>(
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                        (*this).current_keys_.internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_FixedArray_Object,
                        (*this).current_key_index_ as u32,
                    ),
                    (*this).isolate_,
                ),
                SourceLocation::CurrentIfDebug(),
            )
        }
    }

    pub unsafe fn name(this: *const Self) -> Local<crate::include::v8_primitive::Name> {
        Utils::ToLocal(Self::raw_name(this))
    }

    pub unsafe fn attributes(this: *mut Self) -> Maybe<u32> {
        let receiver =
            PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSReceiver>(&raw const (*this).prototype_iterator_);
        let result = JSReceiver::GetPropertyAttributes_Isolate_ptr((*this).isolate_, receiver, Self::raw_name(this));
        if result.v8_IsNothing_const_179c1() {
            return v8_Nothing_135_f3b17();
        }
        v8_Just_T_148_b0ff5::<PropertyAttribute>(Maybe::<u32>::v8_FromJust_const_fc48b(&raw const result))
    }

    pub unsafe fn descriptor(this: *mut Self) -> Maybe<PropertyDescriptor> {
        let receiver =
            PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSReceiver>(&raw const (*this).prototype_iterator_);
        let mut descriptor = crate::src::objects::property_descriptor::PropertyDescriptor::new();
        let did_get_descriptor = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
            (*this).isolate_,
            receiver,
            DirectHandle::<Object>::new_T_669::<Name>(Self::raw_name(this)),
            &raw mut descriptor,
        );
        if did_get_descriptor.v8_IsNothing_const_179c1() {
            return Nothing_PropertyDescriptor();
        }
        if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const did_get_descriptor) {
            // enumerable
            // configurable
            // writable
            // value
            // get
            // set
            return v8_Just_T_148_a65d7::<PropertyDescriptor>(&mut {
                let mut v_1 = rt::room!(PropertyDescriptor);
                v_1.bits = 0;
                v_1.value = Local::<Value>::new();
                v_1.get = Local::<Value>::new();
                v_1.set = Local::<Value>::new();
                v_1
            });
        }
        v8_Just_T_148_a65d7::<PropertyDescriptor>(&mut {
            let mut v_2 = rt::room!(PropertyDescriptor);
            v_2.bits = 0;
            v_2.set_enumerable(crate::src::objects::property_descriptor::PropertyDescriptor::enumerable(
                &raw const descriptor,
            ));
            v_2.set_has_enumerable(crate::src::objects::property_descriptor::PropertyDescriptor::has_enumerable(
                &raw const descriptor,
            ));
            v_2.set_configurable(crate::src::objects::property_descriptor::PropertyDescriptor::configurable(
                &raw const descriptor,
            ));
            v_2.set_has_configurable(crate::src::objects::property_descriptor::PropertyDescriptor::has_configurable(
                &raw const descriptor,
            ));
            v_2.set_writable(crate::src::objects::property_descriptor::PropertyDescriptor::writable(
                &raw const descriptor,
            ));
            v_2.set_has_writable(crate::src::objects::property_descriptor::PropertyDescriptor::has_writable(
                &raw const descriptor,
            ));
            v_2.value =
                if crate::src::objects::property_descriptor::PropertyDescriptor::has_value(&raw const descriptor) {
                    Utils::ToLocal_T::<JSAny>(crate::src::objects::property_descriptor::PropertyDescriptor::value(
                        &raw const descriptor,
                    ))
                } else {
                    Local::<Value>::new()
                };
            v_2.get = if crate::src::objects::property_descriptor::PropertyDescriptor::has_get(&raw const descriptor) {
                Utils::ToLocal_T::<Union_Smi_HeapNumber_7edb>(
                    crate::src::objects::property_descriptor::PropertyDescriptor::get(&raw const descriptor),
                )
            } else {
                Local::<Value>::new()
            };
            v_2.set = if crate::src::objects::property_descriptor::PropertyDescriptor::has_set(&raw const descriptor) {
                Utils::ToLocal_T::<Union_Smi_HeapNumber_7edb>(
                    crate::src::objects::property_descriptor::PropertyDescriptor::set(&raw const descriptor),
                )
            } else {
                Local::<Value>::new()
            };
            v_2
        })
    }

    pub unsafe fn is_own(this: *mut Self) -> bool { (*this).is_own_ }

    pub unsafe fn is_array_index(this: *mut Self) -> bool {
        if (*this).stage_ == Self::kExoticIndices {
            return true;
        }
        rt::local!(key, PropertyKey);
        PropertyKey::ctor_DirectHandle(key, (*this).isolate_, Self::raw_name(this));
        (*key).is_element()
    }

    pub unsafe fn FillKeysForCurrentPrototypeAndStage(this: *mut Self) -> bool {
        (*this).current_key_index_ = 0;
        (*this).current_keys_ = FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(Isolate::factory(
            (*this).isolate_,
        )
            as *mut FactoryBase<Factory>);
        (*this).current_keys_length_ = 0;
        if (*this).is_done_ {
            return true;
        }
        let receiver =
            PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSReceiver>(&raw const (*this).prototype_iterator_);
        if (*this).stage_ == Self::kExoticIndices {
            if (*this).skip_indices_ || !IsJSTypedArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
            {
                return true;
            }
            let typed_array = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSTypedArray>(
                receiver,
                SourceLocation::CurrentIfDebug(),
            );
            (*this).current_keys_length_ = if JSArrayBufferView::WasDetached(
                typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView,
            ) {
                0
            } else {
                JSTypedArray::GetLength(typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            };
            return true;
        }
        if IsJSDeferredModuleNamespace_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base)
            && Module::status(
                JSModuleNamespace::module(
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSDeferredModuleNamespace>(
                        receiver,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow() as *const JSModuleNamespace,
                )
                .op_arrow(),
            ) != Module::kEvaluated
        {
            return true;
        }
        let filter: PropertyFilter =
            if (*this).stage_ == Self::kEnumerableStrings { ENUMERABLE_STRINGS } else { ALL_PROPERTIES };
        if KeyAccumulator::GetKeys_Isolate_ptr(
            (*this).isolate_,
            receiver,
            key_collection_mode::kOwnOnly,
            filter,
            get_keys_conversion::kConvertToString,
            false,
            (*this).skip_indices_ || IsJSTypedArray_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base),
        )
        .internal_ToHandle_T_const_64_1503d(&raw mut (*this).current_keys_)
        {
            (*this).current_keys_length_ =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    (*this).current_keys_.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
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
    object: DirectHandle<JSReceiver>,
    name: DirectHandle<Name>,
) -> Flags<i32, i32> {
    let isolate = Isolate::Current();
    rt::local!(key, PropertyKey);
    PropertyKey::ctor_DirectHandle(key, isolate, name);
    if (*key).is_element() {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
        *key,
        LookupIterator::OWN,
    );
    if !LookupIterator::IsFound(it) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if LookupIterator::state(it) != LookupIterator::ACCESSOR {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    let structure = LookupIterator::GetAccessors(it);
    if !IsAccessorInfo(structure.internal_op_deref_const_1a7e3()) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    let mut result = Flags::<i32, i32>::base_new_c6769();
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::value_unavailable_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::IsValueUnavailable);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::arguments_iterator_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        // not used
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure
        .internal_op_deref_const_1a7e3()
        .base
        .op_eq::<1>(Factory::array_length_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base)
    {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::bound_function_length_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::bound_function_name_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::function_name_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::function_length_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::function_prototype_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::module_namespace_property_accessor(Isolate::factory(isolate))
            .internal_op_deref_const_a21ff()
            .base
            .base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::string_length_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::value_unavailable_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::wrapped_function_length_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure.internal_op_deref_const_1a7e3().base.op_eq::<1>(
        Factory::wrapped_function_name_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base,
    ) {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    if structure
        .internal_op_deref_const_1a7e3()
        .base
        .op_eq::<1>(Factory::lazy_closure_accessor(Isolate::factory(isolate)).internal_op_deref_const_a21ff().base.base)
    {
        return Flags::<i32, i32>::base_new_T_a7beb(native_accessor_type::None_);
    }
    let accessor_info =
        internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorInfo>(structure, SourceLocation::CurrentIfDebug());
    if AccessorInfo::has_getter(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) {
        Flags::<i32, i32>::base_op_or_assign_T_4c4fb(&raw mut result, native_accessor_type::HasGetter);
    }
    if AccessorInfo::has_setter(accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) {
        Flags::<i32, i32>::base_op_or_assign_T_4c4fb(&raw mut result, native_accessor_type::HasSetter);
    }
    result
}

impl DebugPropertyIterator {
    pub unsafe fn CalculateNativeAccessorFlags(this: *mut Self) {
        if (*this).calculated_native_accessor_flags_ {
            return;
        }
        if (*this).stage_ == Self::kExoticIndices {
            (*this).native_accessor_flags_ = 0;
        } else {
            let receiver = PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSReceiver>(
                &raw const (*this).prototype_iterator_,
            );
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
    pub current_keys_: Handle<FixedArray>,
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
    pub Advance: unsafe fn(*mut DebugPropertyIterator) -> Maybe<bool>,
    pub name: unsafe fn(*const DebugPropertyIterator) -> Local<crate::include::v8_primitive::Name>,
    pub is_native_accessor: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub has_native_getter: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub has_native_setter: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub attributes: unsafe fn(*mut DebugPropertyIterator) -> Maybe<u32>,
    pub descriptor: unsafe fn(*mut DebugPropertyIterator) -> Maybe<PropertyDescriptor>,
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
