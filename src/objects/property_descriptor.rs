// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-descriptor.cc, src/objects/property-descriptor.h

use crate::instance_types;
use crate::experimental::redline::fast::scope::New;
use crate::include::v8_maybe::{Maybe, just_move};
use crate::src::base::logging::{check, dcheck};
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::ENTRY;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_object::{
    BIT_FIELD_3, CAGE, DESCRIPTORS, DESCRIPTORS_MASK, DESCRIPTORS_SHIFT, ENTRIES, IS_DICTIONARY_MAP, PROPERTIES,
    PROTOTYPE, TAG, TYPE_AND_BITS, is_js_receiver, object_at, object_of, word,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSAccessorPropertyDescriptor, JSDataPropertyDescriptor, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode, is_callable};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::property_descriptor_object::{PropertyDescriptorObject, PropertyDescriptorObjectFlags};
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, PropertyDetails, PropertyKind, PropertyLocation, READ_ONLY,
};
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::{
    UnionFunctionTemplateInfo, UnionHeapNumberBigInt, UnionHeapNumberFunctionTemplateInfo, UnionHeapNumberTheHole,
};
use crate::src::roots::roots::ReadOnlyRoots;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor {
    pub bits: u8,
    /// TODO(42203211): When this class is only stack-allocated, the following
    /// fields can change to DirectHandle. So far, there is one vector of property
    /// descriptors used in JSReceiver::define_properties.
    pub value: Handle<UnionHeapNumberBigInt>,
    pub get: Handle<UnionHeapNumberFunctionTemplateInfo>,
    pub set: Handle<UnionHeapNumberFunctionTemplateInfo>,
    pub name: Handle<UnionHeapNumberBigInt>,
}

impl PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn enumerable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enumerable_bits(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_enumerable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_enumerable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn configurable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_configurable_bits(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_configurable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_configurable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn writable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_writable_bits(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_writable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_writable(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 5, 1, value as u8) }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bits: 0,
            value: Handle::<UnionHeapNumberBigInt>::new(),
            get: Handle::<UnionHeapNumberFunctionTemplateInfo>::new(),
            set: Handle::<UnionHeapNumberFunctionTemplateInfo>::new(),
            name: Handle::<UnionHeapNumberBigInt>::new(),
        }
    }

    /// ES6 6.2.4.1
    #[inline]
    pub unsafe fn is_accessor_descriptor(desc: *mut Self) -> bool { Self::has_get(desc) || Self::has_set(desc) }

    /// ES6 6.2.4.2
    #[inline]
    pub unsafe fn is_data_descriptor(desc: *mut Self) -> bool { Self::has_value(desc) || Self::has_writable(desc) }

    /// ES6 6.2.4.3
    #[inline]
    pub unsafe fn is_generic_descriptor(desc: *mut Self) -> bool {
        !Self::is_accessor_descriptor(desc) && !Self::is_data_descriptor(desc)
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        !Self::has_enumerable(this)
            && !Self::has_configurable(this)
            && !Self::has_writable(this)
            && !Self::has_value(this)
            && !Self::has_get(this)
            && !Self::has_set(this)
    }

    #[inline]
    pub unsafe fn is_regular_accessor_property(this: *const Self) -> bool {
        Self::has_configurable(this)
            && Self::has_enumerable(this)
            && !Self::has_value(this)
            && !Self::has_writable(this)
            && Self::has_get(this)
            && Self::has_set(this)
    }

    #[inline]
    pub unsafe fn is_regular_data_property(this: *const Self) -> bool {
        Self::has_configurable(this)
            && Self::has_enumerable(this)
            && Self::has_value(this)
            && Self::has_writable(this)
            && !Self::has_get(this)
            && !Self::has_set(this)
    }

    #[inline]
    pub unsafe fn enumerable(this: *const Self) -> bool { (*this).enumerable_bit() }

    #[inline]
    pub unsafe fn set_enumerable(this: *mut Self, enumerable: bool) {
        (*this).set_enumerable_bits(enumerable);
        (*this).set_has_enumerable(true);
    }

    #[inline]
    pub unsafe fn has_enumerable(this: *const Self) -> bool { (*this).has_enumerable_bit() }

    #[inline]
    pub unsafe fn configurable(this: *const Self) -> bool { (*this).configurable_bit() }

    #[inline]
    pub unsafe fn set_configurable(this: *mut Self, configurable: bool) {
        (*this).set_configurable_bits(configurable);
        (*this).set_has_configurable(true);
    }

    #[inline]
    pub unsafe fn has_configurable(this: *const Self) -> bool { (*this).has_configurable_bit() }

    #[inline]
    pub unsafe fn value(this: *const Self) -> Handle<UnionHeapNumberBigInt> { (*this).value }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: DirectHandle<UnionHeapNumberBigInt>) {
        (*this).value = indirect_handle::<UnionHeapNumberBigInt>(value);
    }

    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { !(*this).value.base.is_null() }

    #[inline]
    pub unsafe fn writable(this: *const Self) -> bool { (*this).writable_bit() }

    #[inline]
    pub unsafe fn set_writable(this: *mut Self, writable: bool) {
        (*this).set_writable_bits(writable);
        (*this).set_has_writable(true);
    }

    #[inline]
    pub unsafe fn has_writable(this: *const Self) -> bool { (*this).has_writable_bit() }

    #[inline]
    pub unsafe fn get(this: *const Self) -> Handle<UnionHeapNumberFunctionTemplateInfo> { (*this).get }

    #[inline]
    pub unsafe fn set_get(this: *mut Self, get: DirectHandle<UnionHeapNumberFunctionTemplateInfo>) {
        (*this).get = indirect_handle::<UnionHeapNumberFunctionTemplateInfo>(get);
    }

    #[inline]
    pub unsafe fn has_get(this: *const Self) -> bool { !(*this).get.base.is_null() }

    #[inline]
    pub unsafe fn set(this: *const Self) -> Handle<UnionHeapNumberFunctionTemplateInfo> { (*this).set }

    #[inline]
    pub unsafe fn set_set(this: *mut Self, set: DirectHandle<UnionHeapNumberFunctionTemplateInfo>) {
        (*this).set = indirect_handle::<UnionHeapNumberFunctionTemplateInfo>(set);
    }

    #[inline]
    pub unsafe fn has_set(this: *const Self) -> bool { !(*this).set.base.is_null() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> DirectHandle<UnionHeapNumberBigInt> {
        DirectHandle::<UnionHeapNumberBigInt>::from_handle((*this).name)
    }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: DirectHandle<UnionHeapNumberBigInt>) {
        (*this).name = indirect_handle::<UnionHeapNumberBigInt>(name);
    }

    #[inline]
    pub unsafe fn to_attributes(this: *mut Self) -> PropertyAttributes {
        (if Self::has_enumerable(this) && !Self::enumerable(this) { DONT_ENUM } else { NONE })
            | if Self::has_configurable(this) && !Self::configurable(this) { DONT_DELETE } else { NONE }
            | if Self::has_writable(this) && !Self::writable(this) { READ_ONLY } else { NONE }
    }
}

impl New for PropertyDescriptor {
    #[inline(always)]
    unsafe fn new() -> Self { PropertyDescriptor::new() }
}

/// Helper function for ToPropertyDescriptor. Comments describe steps for
/// "enumerable", other properties are handled the same way.
/// Returns false if an exception was thrown.
pub unsafe fn get_property_if_present(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    name: DirectHandle<String>,
    value: *mut Handle<UnionHeapNumberBigInt>,
) -> bool {
    rt::local!(
        it = LookupIterator::construct_with_lookup_start_object(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(receiver),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    // 4. Let hasEnumerable be HasProperty(Obj, "enumerable").
    let has_property = JSReceiver::has_property(it);
    // 5. ReturnIfAbrupt(hasEnumerable).
    if has_property.is_nothing() {
        return false;
    }
    // 6. If hasEnumerable is true, then
    if Maybe::<bool>::from_just(&raw const has_property) == true {
        // 6a. Let enum be ToBoolean(Get(Obj, "enumerable")).
        // 6b. ReturnIfAbrupt(enum).
        if !cast::<MaybeHandle<Object>, MaybeHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
            Object::get_property(it, false),
        )
        .to_handle(value)
        {
            return false;
        }
    }
    true
}

// Helper function for ToPropertyDescriptor. Handles the case of "simple"
// objects: nothing on the prototype chain, just own fast data properties.
// Must not have observable side effects, because the slow path will restart
// the entire conversion!
pub unsafe fn to_property_descriptor_fast_path(
    isolate: *mut Isolate,
    obj: DirectHandle<JSReceiver>,
    desc: *mut PropertyDescriptor,
) -> bool {
    let object = object_of(obj);
    let cage = object & CAGE;
    let map = object_at(object, 0);
    if word(map, TYPE_AND_BITS) & 0xffff != instance_types::JS_OBJECT_TYPE as u32
        || Map::is_access_check_needed((map - TAG) as *const Map)
    {
        return false;
    }
    let context = rt::bit_cast::<_, usize>(Isolate::raw_native_context(isolate)).wrapping_sub(TAG) as *const Context;
    let prototype = word(map, PROTOTYPE);
    if prototype != rt::bit_cast::<_, usize>(Context::initial_object_prototype(context)) as u32 {
        return false;
    }
    // During bootstrapping, the object_function_prototype_map hasn't been
    // set up yet.
    if Bootstrapper::is_active(Isolate::bootstrapper(isolate)) {
        return false;
    }
    if word(cage.wrapping_add(prototype as usize), 0)
        != rt::bit_cast::<_, usize>(Context::object_function_prototype_map(context)) as u32
    {
        return false;
    }
    let bits = word(map, BIT_FIELD_3);
    // TODO(jkummerow): support dictionary properties?
    if bits & IS_DICTIONARY_MAP != 0 {
        return false;
    }

    let count = (bits >> DESCRIPTORS_SHIFT & DESCRIPTORS_MASK) as usize;
    let mut flags: u32 = 0;
    let mut set_flag = |at: u32, value: bool| flags |= (2 | value as u32) << at;
    // The value, the getter and the setter.
    let (mut value_handle, mut get, mut set): (usize, usize, usize) = (0, 0, 0);
    let (mut object, mut map) = (object, map);
    let mut is_simple = true;
    let mut i: usize = 0;
    while i < count {
        let mut entry = cage
            .wrapping_add(word(map, DESCRIPTORS) as usize)
            .wrapping_add(ENTRIES - TAG)
            .wrapping_add(ENTRY.wrapping_mul(i));
        i = i.wrapping_add(1);
        let details = rt::bit_cast::<i32, PropertyDetails>(*(entry.wrapping_add(4) as *const i32) >> 1);
        if details.kind() != PropertyKind::Data {
            // Bail out to slow path.
            is_simple = false;
            break;
        }
        let value: usize;
        if details.location() != PropertyLocation::Field {
            value = cage.wrapping_add(*(entry.wrapping_add(8) as *const u32) as usize);
        } else if !details.representation().is_double() {
            let storage =
                if details.is_in_object() { object } else { cage.wrapping_add(word(object, PROPERTIES) as usize) };
            value = cage.wrapping_add(word(storage, (details.field_offset() as usize).wrapping_mul(4)) as usize);
        } else {
            // A new number, and everything may have moved.
            value = object_of(JSObject::fast_property_at(
                isolate,
                rt::bit_cast(obj),
                details.representation(),
                FieldIndex::for_details(rt::bit_cast::<usize, Tagged<Map>>(map), details),
            ));
            object = object_of(obj);
            map = object_at(object, 0);
            entry = cage
                .wrapping_add(word(map, DESCRIPTORS) as usize)
                .wrapping_add(ENTRIES - TAG)
                .wrapping_add(ENTRY.wrapping_mul(i.wrapping_sub(1)));
        }
        let key = *(entry as *const u32);
        if key == crate::static_roots::enumerable_string {
            set_flag(ENUMERABLE, truth(value, isolate));
        } else if key == crate::static_roots::configurable_string {
            set_flag(CONFIGURABLE, truth(value, isolate));
        } else if key == crate::static_roots::value_string {
            // C++'s Cast<JSAny>: anything but V8's own objects, such as a hole that a test has got hold of.
            dcheck!(
                value & TAG == 0
                    || !(instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE as u32 + 1
                        ..instance_types::FIRST_JS_RECEIVER_TYPE as u32)
                        .contains(&(word(object_at(value, 0), TYPE_AND_BITS) & 0xffff)),
                c"Is<JSAny>(value)"
            );
            value_handle =
                rt::bit_cast(Handle::<Object>::with_object_object(rt::bit_cast::<usize, TaggedObject>(value), isolate));
        } else if key == crate::static_roots::writable_string {
            set_flag(WRITABLE, truth(value, isolate));
        } else if key == crate::static_roots::get_string || key == crate::static_roots::set_string {
            // Bail out to slow path to throw an exception if necessary.
            if value & TAG == 0 || !Map::is_callable((object_at(value, 0) - TAG) as *const Map) {
                is_simple = false;
                break;
            }
            let handle: usize =
                rt::bit_cast(Handle::<Object>::with_object_object(rt::bit_cast::<usize, TaggedObject>(value), isolate));
            if key == crate::static_roots::get_string {
                get = handle;
            } else {
                set = handle;
            }
        }
    }
    if (get | set) != 0 && (value_handle != 0 || flags & 2 << WRITABLE != 0) {
        // Bail out to slow path to throw an exception.
        is_simple = false;
    }
    // Also for the slow path, which writes only what it finds: if a getter there deletes a property that was seen here, the descriptor keeps it, as in C++.
    (*desc).bits = flags as u8;
    (*desc).value = rt::bit_cast(value_handle);
    (*desc).get = rt::bit_cast(get);
    (*desc).set = rt::bit_cast(set);
    is_simple
}

pub unsafe fn create_data_property(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    name: Handle<String>,
    value: DirectHandle<Object>,
) {
    let result = JSObject::create_data_property(
        isolate,
        object,
        {
            rt::local!(
                v = PropertyKey::construct_handle(isolate, cast::<Handle<String>, Handle<Name>, Name, String>(name))
            );
            *v
        },
        value,
        just_move::<ShouldThrow>(ShouldThrow::DontThrow),
    );
    check!(result.is_just() && Maybe::<bool>::from_just(&raw const result), c"result.IsJust() && result.FromJust()");
}

impl PropertyDescriptor {
    /// ES6 6.2.4.4
    /// ES6 6.2.4.4 "FromPropertyDescriptor"
    pub unsafe fn to_object(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        if Self::is_regular_accessor_property(this) {
            // Fast case for regular accessor properties.
            let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
                factory,
                DirectHandle::<Map>::from_handle(Isolate::accessor_property_descriptor_map(isolate)),
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::in_object_property_put_at_offset(
                result.arrow().arrow().arrow(),
                JSAccessorPropertyDescriptor::GET_OFFSET as i32,
                Self::get(this).deref_3().base,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSObject::in_object_property_put_at_offset(
                result.arrow().arrow().arrow(),
                JSAccessorPropertyDescriptor::SET_OFFSET as i32,
                Self::set(this).deref_3().base,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSObject::in_object_property_put_at_offset(
                result.arrow().arrow().arrow(),
                JSAccessorPropertyDescriptor::ENUMERABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(Self::enumerable(this)).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSObject::in_object_property_put_at_offset(
                result.arrow().arrow().arrow(),
                JSAccessorPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(Self::configurable(this)).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return result;
        }
        if Self::is_regular_data_property(this) {
            // Fast case for regular data properties.
            let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
                factory,
                DirectHandle::<Map>::from_handle(Isolate::data_property_descriptor_map(isolate)),
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::in_object_property_put_at_offset(
                result.arrow().arrow().arrow(),
                JSDataPropertyDescriptor::VALUE_OFFSET as i32,
                Self::value(this).deref_3().base,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSObject::in_object_property_put_at_offset(
                result.arrow().arrow().arrow(),
                JSDataPropertyDescriptor::WRITABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(Self::writable(this)).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSObject::in_object_property_put_at_offset(
                result.arrow().arrow().arrow(),
                JSDataPropertyDescriptor::ENUMERABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(Self::enumerable(this)).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            JSObject::in_object_property_put_at_offset(
                result.arrow().arrow().arrow(),
                JSDataPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(Self::configurable(this)).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return result;
        }
        let result = DirectHandle::<JSObject>::from_handle(Factory::new_js_object(
            factory,
            DirectHandle::<JSFunction>::from_handle(Isolate::object_function(isolate)),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if Self::has_value(this) {
            create_data_property(
                isolate,
                result,
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::value_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_handle_js_any(Self::value(this)),
            );
        }
        if Self::has_writable(this) {
            create_data_property(
                isolate,
                result,
                Handle::<String>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::writable_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
                    factory as *mut FactoryBase<Factory>,
                    Self::writable(this),
                )),
            );
        }
        if Self::has_get(this) {
            create_data_property(
                isolate,
                result,
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::get_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_handle_smi_union_2(Self::get(this)),
            );
        }
        if Self::has_set(this) {
            create_data_property(
                isolate,
                result,
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::set_string_2(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::from_handle_smi_union_2(Self::set(this)),
            );
        }
        if Self::has_enumerable(this) {
            create_data_property(
                isolate,
                result,
                Handle::<String>::from_handle::<InternalizedString>(
                    FactoryBase::<Factory>::enumerable_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
                    factory as *mut FactoryBase<Factory>,
                    Self::enumerable(this),
                )),
            );
        }
        if Self::has_configurable(this) {
            create_data_property(
                isolate,
                result,
                Handle::<String>::from_handle::<InternalizedString>(FactoryBase::<Factory>::configurable_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_handle_boolean(FactoryBase::<Factory>::to_boolean(
                    factory as *mut FactoryBase<Factory>,
                    Self::configurable(this),
                )),
            );
        }
        result
    }

    /// ES6 6.2.4.5
    /// ES6 6.2.4.5
    /// Returns false in case of exception.
    /// static
    pub unsafe fn to_property_descriptor(
        isolate: *mut Isolate,
        obj: Handle<UnionHeapNumberBigInt>,
        desc: *mut Self,
    ) -> bool {
        // 1. ReturnIfAbrupt(Obj).
        // 2. If Type(Obj) is not Object, throw a TypeError exception.
        if !is_js_receiver(obj.deref_3().base) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_js_any(
                        Isolate::factory(isolate),
                        MessageTemplate::PropertyDescObject,
                        obj,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // 3. Let desc be a new Property Descriptor that initially has no fields.
        let receiver = DirectHandle::<JSReceiver>::from_handle(cast::<
            Handle<UnionHeapNumberBigInt>,
            Handle<JSReceiver>,
            JSReceiver,
            UnionHeapNumberBigInt,
        >(obj));
        if to_property_descriptor_fast_path(isolate, receiver, desc) {
            return true;
        }
        // enumerable?
        let mut enumerable = Handle::<UnionHeapNumberBigInt>::new();
        // 4 through 6b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::enumerable_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut enumerable,
        ) {
            return false;
        }
        // 6c. Set the [[Enumerable]] field of desc to enum.
        if !enumerable.base.is_null() {
            Self::set_enumerable(desc, Object::boolean_value::<Isolate>(enumerable.deref_3().base, isolate));
        }
        // configurable?
        let mut configurable = Handle::<UnionHeapNumberBigInt>::new();
        // 7 through 9b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::configurable_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            &raw mut configurable,
        ) {
            return false;
        }
        // 9c. Set the [[Configurable]] field of desc to conf.
        if !configurable.base.is_null() {
            Self::set_configurable(desc, Object::boolean_value::<Isolate>(configurable.deref_3().base, isolate));
        }
        // value?
        let mut value = Handle::<UnionHeapNumberBigInt>::new();
        // 10 through 12b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::value_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            &raw mut value,
        ) {
            return false;
        }
        // 12c. Set the [[Value]] field of desc to value.
        if !value.base.is_null() {
            Self::set_value(desc, DirectHandle::<UnionHeapNumberBigInt>::from_handle(value));
        }
        // writable?
        let mut writable = Handle::<UnionHeapNumberBigInt>::new();
        // 13 through 15b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::writable_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut writable,
        ) {
            return false;
        }
        // 15c. Set the [[Writable]] field of desc to writable.
        if !writable.base.is_null() {
            Self::set_writable(desc, Object::boolean_value::<Isolate>(writable.deref_3().base, isolate));
        }
        // getter?
        let mut getter = Handle::<UnionHeapNumberBigInt>::new();
        // 16 through 18b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::get_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            &raw mut getter,
        ) {
            return false;
        }
        if !getter.base.is_null() {
            // 18c. If IsCallable(getter) is false and getter is not undefined,
            // throw a type_error exception.
            if !is_callable(getter.deref_3().base) && !is_undefined_object(getter.deref_3().base) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_js_any(
                            Isolate::factory(isolate),
                            MessageTemplate::ObjectGetterCallable,
                            getter,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return false;
            }
            // 18d. Set the [[Get]] field of desc to getter.
            Self::set_get(desc, DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_handle_js_any(getter));
        }
        // setter?
        let mut setter = Handle::<UnionHeapNumberBigInt>::new();
        // 19 through 21b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::set_string_2(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            &raw mut setter,
        ) {
            return false;
        }
        if !setter.base.is_null() {
            // 21c. If IsCallable(setter) is false and setter is not undefined,
            // throw a type_error exception.
            if !is_callable(setter.deref_3().base) && !is_undefined_object(setter.deref_3().base) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_js_any(
                            Isolate::factory(isolate),
                            MessageTemplate::ObjectSetterCallable,
                            setter,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return false;
            }
            // 21d. Set the [[Set]] field of desc to setter.
            Self::set_set(desc, DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_handle_js_any(setter));
        }
        // 22. If either desc.[[Get]] or desc.[[Set]] is present, then
        // 22a. If either desc.[[Value]] or desc.[[Writable]] is present,
        // throw a type_error exception.
        if (Self::has_get(desc) || Self::has_set(desc)) && (Self::has_value(desc) || Self::has_writable(desc)) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_js_any(
                        Isolate::factory(isolate),
                        MessageTemplate::ValueAndAccessor,
                        obj,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // 23. Return desc.
        true
    }

    /// ES6 6.2.4.6
    /// ES6 6.2.4.6
    /// static
    pub unsafe fn complete_property_descriptor(isolate: *mut Isolate, desc: *mut Self) {
        // 1. ReturnIfAbrupt(Desc).
        // 2. Assert: Desc is a Property Descriptor.
        // 3. Let like be Record{
        //        [[Value]]: undefined, [[Writable]]: false,
        //        [[Get]]: undefined, [[Set]]: undefined,
        //        [[Enumerable]]: false, [[Configurable]]: false}.
        // 4. If either IsGenericDescriptor(Desc) or IsDataDescriptor(Desc) is true,
        // then:
        if !Self::is_accessor_descriptor(desc) {
            // 4a. If Desc does not have a [[Value]] field, set Desc.[[Value]] to
            //     like.[[Value]].
            if !Self::has_value(desc) {
                Self::set_value(
                    desc,
                    DirectHandle::<UnionHeapNumberBigInt>::from_handle_undefined(
                        FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                    ),
                );
            }
            // 4b. If Desc does not have a [[Writable]] field, set Desc.[[Writable]]
            //     to like.[[Writable]].
            if !Self::has_writable(desc) {
                Self::set_writable(desc, false);
            }
        } else {
            // 5. Else,
            // 5a. If Desc does not have a [[Get]] field, set Desc.[[Get]] to
            //     like.[[Get]].
            if !Self::has_get(desc) {
                Self::set_get(
                    desc,
                    DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_handle_undefined(
                        FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                    ),
                );
            }
            // 5b. If Desc does not have a [[Set]] field, set Desc.[[Set]] to
            //     like.[[Set]].
            if !Self::has_set(desc) {
                Self::set_set(
                    desc,
                    DirectHandle::<UnionHeapNumberFunctionTemplateInfo>::from_handle_undefined(
                        FactoryBase::<Factory>::undefined_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                    ),
                );
            }
        }
        // 6. If Desc does not have an [[Enumerable]] field, set
        //    Desc.[[Enumerable]] to like.[[Enumerable]].
        if !Self::has_enumerable(desc) {
            Self::set_enumerable(desc, false);
        }
        // 7. If Desc does not have a [[Configurable]] field, set
        //    Desc.[[Configurable]] to like.[[Configurable]].
        if !Self::has_configurable(desc) {
            Self::set_configurable(desc, false);
        }
        // 8. Return Desc.
    }

    pub unsafe fn to_property_descriptor_object(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> DirectHandle<PropertyDescriptorObject> {
        let obj = Factory::new_property_descriptor_object(Isolate::factory(isolate));
        let flags = PropertyDescriptorObjectFlags::new()
            .with_is_enumerable((*this).enumerable_bit())
            .with_has_enumerable((*this).has_enumerable_bit())
            .with_is_configurable((*this).configurable_bit())
            .with_has_configurable((*this).has_configurable_bit())
            .with_is_writable((*this).writable_bit())
            .with_has_writable((*this).has_writable_bit())
            .with_has_value(Self::has_value(this))
            .with_has_get(Self::has_get(this))
            .with_has_set(Self::has_set(this));
        PropertyDescriptorObject::set_flags(obj.arrow().arrow().arrow(), flags);
        if Self::has_value(this) {
            PropertyDescriptorObject::set_value(
                obj.arrow().arrow().arrow(),
                TaggedUnion::<UnionHeapNumberTheHole, TaggedObject>::from_tagged_union_2::<UnionHeapNumberBigInt>(
                    (*this).value.deref_3(),
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if Self::has_get(this) {
            PropertyDescriptorObject::set_get(
                obj.arrow().arrow().arrow(),
                TaggedUnion::<UnionFunctionTemplateInfo, TaggedObject>::from_tagged_union_2::<
                    UnionHeapNumberFunctionTemplateInfo,
                >((*this).get.deref_3()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if Self::has_set(this) {
            PropertyDescriptorObject::set_set(
                obj.arrow().arrow().arrow(),
                TaggedUnion::<UnionFunctionTemplateInfo, TaggedObject>::from_tagged_union_2::<
                    UnionHeapNumberFunctionTemplateInfo,
                >((*this).set.deref_3()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        obj
    }
}

// The bits of a PropertyDescriptor: a value and whether it is there, for each of the three.
const ENUMERABLE: u32 = 0;

const CONFIGURABLE: u32 = 2;

const WRITABLE: u32 = 4;

#[inline(always)]
unsafe fn truth(value: usize, isolate: *mut Isolate) -> bool {
    if value as u32 == crate::static_roots::TrueValue {
        true
    } else if value as u32 == crate::static_roots::FalseValue {
        false
    } else {
        Object::boolean_value::<Isolate>(rt::bit_cast::<usize, TaggedObject>(value), isolate)
    }
}
