// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-property-iterator.cc, src/debug/debug-property-iterator.h

use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, just, just_4, nothing, nothing_2};
use crate::include::v8_object::PropertyAttribute;
use crate::include::v8_primitive::Name;
use crate::include::v8_value::Value;
use crate::lib::memory::{Delete, default_delete, unique_ptr};
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::WhereToStart;
use crate::src::debug::debug_interface::{NativeAccessorType, PropertyDescriptor, PropertyIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::{name, property_descriptor};
use crate::src::objects::api_callbacks::AccessorInfo;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    is_accessor_info, is_js_deferred_module_namespace_heap_object, is_js_proxy_heap_object,
    is_js_typed_array_heap_object,
};
use crate::src::objects::js_array_buffer::{JSArrayBufferView, JSTypedArray};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module, ModuleStatus};
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{ALL_PROPERTIES, ENUMERABLE_STRINGS, PropertyFilter};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::{JSAny, UnionStringFunctionTemplateInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIterator {
    pub base: PropertyIterator,
    pub isolate: *mut Isolate,
    pub prototype_iterator: PrototypeIterator,
    pub stage: DebugPropertyIteratorEnum,
    pub skip_indices: bool,
    pub current_key_index: usize,
    pub current_keys: Handle<FixedArray>,
    pub current_keys_length: usize,
    pub calculated_native_accessor_flags: bool,
    pub native_accessor_flags: i32,
    pub is_own: bool,
    pub is_done: bool,
}

pub type DebugPropertyIteratorEnum = u32;
impl DebugPropertyIterator {
    pub const EXOTIC_INDICES: DebugPropertyIteratorEnum = 0;
    pub const ENUMERABLE_STRINGS: DebugPropertyIteratorEnum = 1;
    pub const ALL_PROPERTIES: DebugPropertyIteratorEnum = 2;

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DebugPropertyIteratorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PropertyIterator::destroy(this as *mut PropertyIterator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugPropertyIteratorVtable {
    pub destroy: unsafe fn(*mut DebugPropertyIterator),
    pub delete: unsafe fn(*mut DebugPropertyIterator),
    pub done: unsafe fn(*const DebugPropertyIterator) -> bool,
    pub advance: unsafe fn(*mut DebugPropertyIterator) -> Maybe<bool>,
    pub name: unsafe fn(*const DebugPropertyIterator) -> Local<Name>,
    pub is_native_accessor: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub has_native_getter: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub has_native_setter: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub attributes: unsafe fn(*mut DebugPropertyIterator) -> Maybe<u32>,
    pub descriptor: unsafe fn(*mut DebugPropertyIterator) -> Maybe<PropertyDescriptor>,
    pub is_own: unsafe fn(*mut DebugPropertyIterator) -> bool,
    pub is_array_index: unsafe fn(*mut DebugPropertyIterator) -> bool,
}

pub static DEBUG_PROPERTY_ITERATOR_VTABLE: rt::Const<(rt::VTable<DebugPropertyIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugPropertyIteratorVtable {
            destroy: DebugPropertyIterator::destroy,
            delete: |p0| unsafe {
                DebugPropertyIterator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            done: DebugPropertyIterator::done,
            advance: DebugPropertyIterator::advance,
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

rt::forward!(DebugPropertyIterator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DebugPropertyIterator {
    pub unsafe fn create(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        skip_indices: bool,
    ) -> unique_ptr<Self, default_delete<Self>> {
        // Can't use std::make_unique as Ctor is private.
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, isolate, receiver, skip_indices);
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, iterator = unique_ptr::<Self, default_delete<Self>>::with_p(p));
        if is_js_proxy_heap_object(receiver.deref().base) {
            Self::advance_to_prototype(iterator.arrow());
        }
        if !Self::fill_keys_for_current_prototype_and_stage(iterator.arrow()) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if Self::should_move_to_next_stage(iterator.arrow()) && !Self::advance_internal(iterator.arrow()) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        unique_ptr::new_move(&raw mut iterator)
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        skip_indices: bool,
    ) {
        *(this as *mut PropertyIterator) = PropertyIterator::new();
        (*this).base.vptr = rt::table!(DEBUG_PROPERTY_ITERATOR_VTABLE);
        (*this).isolate = isolate;
        PrototypeIterator::construct(
            &raw mut (*this).prototype_iterator,
            isolate,
            receiver,
            WhereToStart::StartAtReceiver,
            WhereToEnd::END_AT_NULL,
        );
        (*this).stage = Self::EXOTIC_INDICES;
        (*this).skip_indices = skip_indices;
        (*this).current_key_index = 0;
        (*this).current_keys =
            FactoryBase::<Factory>::empty_fixed_array(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>);
        (*this).current_keys_length = 0;
        (*this).calculated_native_accessor_flags = false;
        (*this).native_accessor_flags = 0;
        (*this).is_own = true;
        (*this).is_done = false;
    }

    pub unsafe fn done(this: *const Self) -> bool { (*this).is_done }

    pub unsafe fn advance_to_prototype(this: *mut Self) {
        (*this).stage = Self::EXOTIC_INDICES;
        (*this).is_own = false;
        if !PrototypeIterator::has_access(&raw const (*this).prototype_iterator) {
            (*this).is_done = true;
        }
        PrototypeIterator::advance_ignoring_proxies(&raw mut (*this).prototype_iterator);
        while !PrototypeIterator::is_at_end(&raw const (*this).prototype_iterator)
            && is_js_proxy_heap_object(
                PrototypeIterator::get_current_with_iterator::<JSReceiver>(&raw const (*this).prototype_iterator)
                    .deref()
                    .base,
            )
        {
            PrototypeIterator::advance_ignoring_proxies(&raw mut (*this).prototype_iterator);
        }
        if PrototypeIterator::is_at_end(&raw const (*this).prototype_iterator) {
            (*this).is_done = true;
        }
    }

    pub unsafe fn advance_internal(this: *mut Self) -> bool {
        (*this).current_key_index = (*this).current_key_index.wrapping_add(1);
        (*this).calculated_native_accessor_flags = false;
        while Self::should_move_to_next_stage(this) {
            match (*this).stage {
                Self::EXOTIC_INDICES => {
                    (*this).stage = Self::ENUMERABLE_STRINGS;
                }
                Self::ENUMERABLE_STRINGS => {
                    (*this).stage = Self::ALL_PROPERTIES;
                }
                Self::ALL_PROPERTIES => {
                    Self::advance_to_prototype(this);
                }
                _ => {}
            }
            if !Self::fill_keys_for_current_prototype_and_stage(this) {
                return false;
            }
        }
        true
    }

    pub unsafe fn is_native_accessor(this: *mut Self) -> bool {
        Self::calculate_native_accessor_flags(this);
        (*this).native_accessor_flags != 0
    }

    pub unsafe fn has_native_getter(this: *mut Self) -> bool {
        Self::calculate_native_accessor_flags(this);
        ((*this).native_accessor_flags & NativeAccessorType::HasGetter as i32) != 0
    }

    pub unsafe fn has_native_setter(this: *mut Self) -> bool {
        Self::calculate_native_accessor_flags(this);
        ((*this).native_accessor_flags & NativeAccessorType::HasSetter as i32) != 0
    }

    pub unsafe fn raw_name(this: *const Self) -> DirectHandle<name::Name> {
        if (*this).stage == Self::EXOTIC_INDICES {
            DirectHandle::<name::Name>::from_handle_string(Factory::size_to_string(
                Isolate::factory((*this).isolate),
                (*this).current_key_index,
                true,
            ))
        } else {
            cast::<DirectHandle<Object>, DirectHandle<name::Name>, name::Name, Object>(direct_handle_tagged::<
                TaggedObject,
                Object,
            >(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    (*this).current_keys.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    (*this).current_key_index as u32,
                ),
                (*this).isolate,
            ))
        }
    }

    pub unsafe fn name(this: *const Self) -> Local<Name> { Utils::to_local_name(Self::raw_name(this)) }

    pub unsafe fn attributes(this: *mut Self) -> Maybe<u32> {
        let receiver =
            PrototypeIterator::get_current_with_iterator::<JSReceiver>(&raw const (*this).prototype_iterator);
        let result = JSReceiver::get_property_attributes_isolate((*this).isolate, receiver, Self::raw_name(this));
        if result.is_nothing() {
            return nothing_2();
        }
        just::<PropertyAttribute>(Maybe::<u32>::from_just(&raw const result))
    }

    pub unsafe fn descriptor(this: *mut Self) -> Maybe<PropertyDescriptor> {
        let receiver =
            PrototypeIterator::get_current_with_iterator::<JSReceiver>(&raw const (*this).prototype_iterator);
        let mut descriptor = property_descriptor::PropertyDescriptor::new();
        let did_get_descriptor = JSReceiver::get_own_property_descriptor_isolate(
            (*this).isolate,
            receiver,
            DirectHandle::<Object>::from_direct_handle_name(Self::raw_name(this)),
            &raw mut descriptor,
        );
        if did_get_descriptor.is_nothing() {
            return nothing::<PropertyDescriptor>();
        }
        if !Maybe::<bool>::from_just(&raw const did_get_descriptor) {
            // enumerable
            // configurable
            // writable
            // value
            // get
            // set
            return just_4::<PropertyDescriptor>(&mut {
                let mut v = rt::room!(PropertyDescriptor);
                v.bits = 0;
                v.value = Local::<Value>::new();
                v.get = Local::<Value>::new();
                v.set = Local::<Value>::new();
                v
            });
        }
        just_4::<PropertyDescriptor>(&mut {
            let mut v = rt::room!(PropertyDescriptor);
            v.bits = 0;
            v.set_enumerable(property_descriptor::PropertyDescriptor::enumerable(&raw const descriptor));
            v.set_has_enumerable(property_descriptor::PropertyDescriptor::has_enumerable(&raw const descriptor));
            v.set_configurable(property_descriptor::PropertyDescriptor::configurable(&raw const descriptor));
            v.set_has_configurable(property_descriptor::PropertyDescriptor::has_configurable(&raw const descriptor));
            v.set_writable(property_descriptor::PropertyDescriptor::writable(&raw const descriptor));
            v.set_has_writable(property_descriptor::PropertyDescriptor::has_writable(&raw const descriptor));
            v.value = if property_descriptor::PropertyDescriptor::has_value(&raw const descriptor) {
                Utils::to_local_2::<JSAny>(property_descriptor::PropertyDescriptor::value(&raw const descriptor))
            } else {
                Local::<Value>::new()
            };
            v.get = if property_descriptor::PropertyDescriptor::has_get(&raw const descriptor) {
                Utils::to_local_2::<UnionStringFunctionTemplateInfo>(property_descriptor::PropertyDescriptor::get(
                    &raw const descriptor,
                ))
            } else {
                Local::<Value>::new()
            };
            v.set = if property_descriptor::PropertyDescriptor::has_set(&raw const descriptor) {
                Utils::to_local_2::<UnionStringFunctionTemplateInfo>(property_descriptor::PropertyDescriptor::set(
                    &raw const descriptor,
                ))
            } else {
                Local::<Value>::new()
            };
            v
        })
    }

    pub unsafe fn is_own(this: *mut Self) -> bool { (*this).is_own }

    pub unsafe fn is_array_index(this: *mut Self) -> bool {
        if (*this).stage == Self::EXOTIC_INDICES {
            return true;
        }
        rt::local!(key = PropertyKey::construct_direct_handle((*this).isolate, Self::raw_name(this)));
        (*key).is_element()
    }

    pub unsafe fn fill_keys_for_current_prototype_and_stage(this: *mut Self) -> bool {
        (*this).current_key_index = 0;
        (*this).current_keys =
            FactoryBase::<Factory>::empty_fixed_array(Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>);
        (*this).current_keys_length = 0;
        if (*this).is_done {
            return true;
        }
        let receiver =
            PrototypeIterator::get_current_with_iterator::<JSReceiver>(&raw const (*this).prototype_iterator);
        if (*this).stage == Self::EXOTIC_INDICES {
            if (*this).skip_indices || !is_js_typed_array_heap_object(receiver.deref().base) {
                return true;
            }
            let typed_array =
                cast::<DirectHandle<JSReceiver>, DirectHandle<JSTypedArray>, JSTypedArray, JSReceiver>(receiver);
            (*this).current_keys_length =
                if JSArrayBufferView::was_detached(typed_array.arrow().arrow().arrow() as *const JSArrayBufferView) {
                    0
                } else {
                    JSTypedArray::get_length(typed_array.arrow().arrow().arrow())
                };
            return true;
        }
        if is_js_deferred_module_namespace_heap_object(receiver.deref().base)
            && !matches!(
                Module::status(
                    JSModuleNamespace::module(
                        cast::<
                            DirectHandle<JSReceiver>,
                            DirectHandle<JSDeferredModuleNamespace>,
                            JSDeferredModuleNamespace,
                            JSReceiver,
                        >(receiver)
                        .arrow()
                        .arrow()
                        .arrow() as *const JSModuleNamespace
                    )
                    .arrow()
                ),
                ModuleStatus::Evaluated
            )
        {
            return true;
        }
        let filter: PropertyFilter =
            if (*this).stage == Self::ENUMERABLE_STRINGS { ENUMERABLE_STRINGS } else { ALL_PROPERTIES };
        if KeyAccumulator::get_keys_isolate(
            (*this).isolate,
            receiver,
            KeyCollectionMode::OwnOnly,
            filter,
            GetKeysConversion::ConvertToString,
            false,
            (*this).skip_indices || is_js_typed_array_heap_object(receiver.deref().base),
        )
        .to_handle(&raw mut (*this).current_keys)
        {
            (*this).current_keys_length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                (*this).current_keys.arrow().arrow() as *const FixedArrayBase,
            )) as usize;
            return true;
        }
        false
    }

    pub unsafe fn should_move_to_next_stage(this: *const Self) -> bool {
        !(*this).is_done && (*this).current_key_index >= (*this).current_keys_length
    }
}

pub unsafe fn get_native_accessor_descriptor_internal(
    object: DirectHandle<JSReceiver>,
    name: DirectHandle<name::Name>,
) -> Flags<NativeAccessorType, i32> {
    let isolate = Isolate::Current();
    rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
    if (*key).is_element() {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(object),
            *key,
            LookupIteratorConfiguration::OWN
        )
    );
    if !LookupIterator::is_found(it) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if !matches!(LookupIterator::state(it), LookupIteratorState::ACCESSOR) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    let structure = LookupIterator::get_accessors(it);
    if !is_accessor_info(structure.deref_object()) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    let mut result = <Flags<NativeAccessorType, i32>>::new();
    if structure
        .deref_object()
        .base
        .eq(Factory::value_unavailable_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(
            NativeAccessorType::IsValueUnavailable,
        );
    }
    if structure
        .deref_object()
        .base
        .eq(Factory::arguments_iterator_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        // not used
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().base.eq(Factory::array_length_accessor(Isolate::factory(isolate)).deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure
        .deref_object()
        .base
        .eq(Factory::bound_function_length_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure
        .deref_object()
        .base
        .eq(Factory::bound_function_name_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().base.eq(Factory::function_name_accessor(Isolate::factory(isolate)).deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().base.eq(Factory::function_length_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure
        .deref_object()
        .base
        .eq(Factory::function_prototype_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure
        .deref_object()
        .base
        .eq(Factory::module_namespace_property_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().base.eq(Factory::string_length_accessor(Isolate::factory(isolate)).deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure
        .deref_object()
        .base
        .eq(Factory::value_unavailable_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure
        .deref_object()
        .base
        .eq(Factory::wrapped_function_length_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure
        .deref_object()
        .base
        .eq(Factory::wrapped_function_name_accessor(Isolate::factory(isolate)).deref().base.base)
    {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    if structure.deref_object().base.eq(Factory::lazy_closure_accessor(Isolate::factory(isolate)).deref().base.base) {
        return <Flags<NativeAccessorType, i32>>::from_flag_native_accessor_type(NativeAccessorType::None_);
    }
    let accessor_info = cast::<DirectHandle<Object>, DirectHandle<AccessorInfo>, AccessorInfo, Object>(structure);
    if AccessorInfo::has_getter(accessor_info.arrow().arrow().arrow(), isolate) {
        <Flags<NativeAccessorType, i32>>::bitor_assign(&raw mut result, NativeAccessorType::HasGetter);
    }
    if AccessorInfo::has_setter(accessor_info.arrow().arrow().arrow(), isolate) {
        <Flags<NativeAccessorType, i32>>::bitor_assign(&raw mut result, NativeAccessorType::HasSetter);
    }
    result
}

impl DebugPropertyIterator {
    pub unsafe fn calculate_native_accessor_flags(this: *mut Self) {
        if (*this).calculated_native_accessor_flags {
            return;
        }
        if (*this).stage == Self::EXOTIC_INDICES {
            (*this).native_accessor_flags = 0;
        } else {
            let receiver =
                PrototypeIterator::get_current_with_iterator::<JSReceiver>(&raw const (*this).prototype_iterator);
            (*this).native_accessor_flags =
                get_native_accessor_descriptor_internal(receiver, Self::raw_name(this)).to_i32();
        }
        (*this).calculated_native_accessor_flags = true;
    }
}
