// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-descriptor.cc, src/objects/property-descriptor.h

use crate::instance_types;
use crate::include::v8_maybe::{New, just};
use crate::src::base::logging::{check, dcheck};
use crate::src::common::globals::{AllocationType, NewJSObjectType, ShouldThrow};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, indirect_handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, NULL_MAYBE_HANDLE};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::ENTRY;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_object::{
    BIT_FIELD_3, CAGE, DESCRIPTORS, DESCRIPTORS_MASK, DESCRIPTORS_SHIFT, ENTRIES, IS_DICTIONARY_MAP, PROPERTIES,
    PROTOTYPE, TAG, TYPE_AND_BITS, is_js_receiver, object_at, object_of, word,
};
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
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::{JSAny, UnionStringFunctionTemplateInfo};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor {
    pub bits: u8,
    /// TODO(42203211): When this class is only stack-allocated, the following
    /// fields can change to DirectHandle. So far, there is one vector of property
    /// descriptors used in JSReceiver::define_properties.
    pub value: Handle<JSAny>,
    pub get: Handle<UnionStringFunctionTemplateInfo>,
    pub set: Handle<UnionStringFunctionTemplateInfo>,
    pub name: Handle<JSAny>,
}

impl PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn enumerable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enumerable_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_enumerable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_enumerable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn configurable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_configurable_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_configurable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_configurable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn writable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_writable_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 4, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_writable_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_writable(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 5, 1, value as u8)
    }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { bits: 0, value: Handle::new(), get: Handle::new(), set: Handle::new(), name: Handle::new() }
    }

    /// ES6 6.2.4.1
    #[inline]
    pub unsafe fn is_accessor_descriptor(desc: Ptr<Self>) -> bool { desc.has_get() || desc.has_set() }

    /// ES6 6.2.4.2
    #[inline]
    pub unsafe fn is_data_descriptor(desc: Ptr<Self>) -> bool { desc.has_value() || desc.has_writable() }

    /// ES6 6.2.4.3
    #[inline]
    pub unsafe fn is_generic_descriptor(desc: Ptr<Self>) -> bool {
        !Self::is_accessor_descriptor(desc) && !Self::is_data_descriptor(desc)
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool {
        !self.has_enumerable()
            && !self.has_configurable()
            && !self.has_writable()
            && !self.has_value()
            && !self.has_get()
            && !self.has_set()
    }

    #[inline]
    pub unsafe fn is_regular_accessor_property(&self) -> bool {
        self.has_configurable()
            && self.has_enumerable()
            && !self.has_value()
            && !self.has_writable()
            && self.has_get()
            && self.has_set()
    }

    #[inline]
    pub unsafe fn is_regular_data_property(&self) -> bool {
        self.has_configurable()
            && self.has_enumerable()
            && self.has_value()
            && self.has_writable()
            && !self.has_get()
            && !self.has_set()
    }

    #[inline]
    pub unsafe fn enumerable(&self) -> bool { self.enumerable_bit() }

    #[inline]
    pub unsafe fn set_enumerable(&self, enumerable: bool) {
        self.set_enumerable_bits(enumerable);
        self.set_has_enumerable(true);
    }

    #[inline]
    pub unsafe fn has_enumerable(&self) -> bool { self.has_enumerable_bit() }

    #[inline]
    pub unsafe fn configurable(&self) -> bool { self.configurable_bit() }

    #[inline]
    pub unsafe fn set_configurable(&self, configurable: bool) {
        self.set_configurable_bits(configurable);
        self.set_has_configurable(true);
    }

    #[inline]
    pub unsafe fn has_configurable(&self) -> bool { self.has_configurable_bit() }

    #[inline]
    pub unsafe fn value(&self) -> Handle<JSAny> { self.value }

    #[inline]
    pub unsafe fn set_value(&self, value: DirectHandle<JSAny, Handle<JSAny>>) {
        self.m().value = indirect_handle(value);
    }

    #[inline]
    pub unsafe fn has_value(&self) -> bool { !self.value.is_null() }

    #[inline]
    pub unsafe fn writable(&self) -> bool { self.writable_bit() }

    #[inline]
    pub unsafe fn set_writable(&self, writable: bool) {
        self.set_writable_bits(writable);
        self.set_has_writable(true);
    }

    #[inline]
    pub unsafe fn has_writable(&self) -> bool { self.has_writable_bit() }

    #[inline]
    pub unsafe fn get(&self) -> Handle<UnionStringFunctionTemplateInfo> { self.get }

    #[inline]
    pub unsafe fn set_get(
        &self,
        get: DirectHandle<UnionStringFunctionTemplateInfo, Handle<UnionStringFunctionTemplateInfo>>,
    ) {
        self.m().get = indirect_handle(get);
    }

    #[inline]
    pub unsafe fn has_get(&self) -> bool { !self.get.is_null() }

    #[inline]
    pub unsafe fn set(&self) -> Handle<UnionStringFunctionTemplateInfo> { self.set }

    #[inline]
    pub unsafe fn set_set(
        &self,
        set: DirectHandle<UnionStringFunctionTemplateInfo, Handle<UnionStringFunctionTemplateInfo>>,
    ) {
        self.m().set = indirect_handle(set);
    }

    #[inline]
    pub unsafe fn has_set(&self) -> bool { !self.set.is_null() }

    #[inline]
    pub unsafe fn name(&self) -> DirectHandle<JSAny, Handle<JSAny>> { DirectHandle::from_handle(self.name) }

    #[inline]
    pub unsafe fn set_name(&self, name: DirectHandle<JSAny, Handle<JSAny>>) { self.m().name = indirect_handle(name); }

    #[inline]
    pub unsafe fn to_attributes(&self) -> PropertyAttributes {
        (if self.has_enumerable() && !self.enumerable() { DONT_ENUM } else { NONE })
            | if self.has_configurable() && !self.configurable() { DONT_DELETE } else { NONE }
            | if self.has_writable() && !self.writable() { READ_ONLY } else { NONE }
    }
}

rt::forward!(PropertyDescriptor as New: new() -> Self = Self::new);

/// Helper function for ToPropertyDescriptor. Comments describe steps for
/// "enumerable", other properties are handled the same way.
/// Returns false if an exception was thrown.
pub unsafe fn get_property_if_present(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    name: DirectHandle<String>,
    value: Ptr<Handle<JSAny>>,
) -> bool {
    rt::local!(
        it = LookupIterator::construct_with_lookup_start_object(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_direct_handle(name),
            DirectHandle::from_direct_handle_js_receiver(receiver),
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
    if has_property.from_just() == true {
        // 6a. Let enum be ToBoolean(Get(Obj, "enumerable")).
        // 6b. ReturnIfAbrupt(enum).
        if !cast::<JSAny, Object, _, MaybeHandle<JSAny>>(Object::get_property(it, false)).to_handle_2(value) {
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
        || Map::is_access_check_needed_raw((map - TAG) as *const Map)
    {
        return false;
    }
    let context =
        rt::bit_cast::<_, usize>(Isolate::raw_native_context_raw(isolate)).wrapping_sub(TAG) as *const Context;
    let prototype = word(map, PROTOTYPE);
    if prototype != rt::bit_cast::<_, usize>(Context::initial_object_prototype_raw(context)) as u32 {
        return false;
    }
    // During bootstrapping, the object_function_prototype_map hasn't been
    // set up yet.
    if Bootstrapper::is_active_raw(Isolate::bootstrapper_raw(isolate)) {
        return false;
    }
    if word(cage.wrapping_add(prototype as usize), 0)
        != rt::bit_cast::<_, usize>(Context::object_function_prototype_map_raw(context)) as u32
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
            value = object_of(JSObject::fast_property_at_raw(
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
            value_handle = rt::bit_cast(Handle::<Object>::new_raw(rt::bit_cast::<usize, TaggedObject>(value), isolate));
        } else if key == crate::static_roots::writable_string {
            set_flag(WRITABLE, truth(value, isolate));
        } else if key == crate::static_roots::get_string || key == crate::static_roots::set_string {
            // Bail out to slow path to throw an exception if necessary.
            if value & TAG == 0 || !Map::is_callable_raw((object_at(value, 0) - TAG) as *const Map) {
                is_simple = false;
                break;
            }
            let handle: usize =
                rt::bit_cast(Handle::<Object>::new_raw(rt::bit_cast::<usize, TaggedObject>(value), isolate));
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
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    name: Handle_2<String>,
    value: DirectHandle<Object, Handle<Object>>,
) {
    let result = JSObject::create_data_property(
        isolate,
        object,
        {
            rt::local!(v = PropertyKey::construct_handle(isolate, cast::<Name, String, _, _>(name)));
            *v
        },
        value,
        just(ShouldThrow::DontThrow),
    );
    check!(result.is_just() && result.from_just(), c"result.IsJust() && result.FromJust()");
}

impl PropertyDescriptor {
    /// ES6 6.2.4.4
    /// ES6 6.2.4.4 "FromPropertyDescriptor"
    pub unsafe fn to_object(&self, isolate: Ptr<Isolate>) -> DirectHandle<JSObject> {
        rt::dcheck!(!(Self::is_accessor_descriptor(self.p()) && Self::is_data_descriptor(self.p())));
        let factory = isolate.factory();
        if self.is_regular_accessor_property() {
            // Fast case for regular accessor properties.
            let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_from_map(
                DirectHandle::from_handle(isolate.accessor_property_descriptor_map()),
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            result.in_object_property_put_at_offset(
                JSAccessorPropertyDescriptor::GET_OFFSET as i32,
                self.get().deref().base,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            result.in_object_property_put_at_offset(
                JSAccessorPropertyDescriptor::SET_OFFSET as i32,
                self.set().deref().base,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            result.in_object_property_put_at_offset(
                JSAccessorPropertyDescriptor::ENUMERABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(self.enumerable()).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            result.in_object_property_put_at_offset(
                JSAccessorPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(self.configurable()).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return result;
        }
        if self.is_regular_data_property() {
            // Fast case for regular data properties.
            let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_from_map(
                DirectHandle::from_handle(isolate.data_property_descriptor_map()),
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ));
            result.in_object_property_put_at_offset(
                JSDataPropertyDescriptor::VALUE_OFFSET as i32,
                self.value().deref().base,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            result.in_object_property_put_at_offset(
                JSDataPropertyDescriptor::WRITABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(self.writable()).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            result.in_object_property_put_at_offset(
                JSDataPropertyDescriptor::ENUMERABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(self.enumerable()).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            result.in_object_property_put_at_offset(
                JSDataPropertyDescriptor::CONFIGURABLE_OFFSET as i32,
                TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(self.configurable()).base.base.base,
                ),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return result;
        }
        let result = <DirectHandle<JSObject>>::from_handle(factory.new_js_object(
            DirectHandle::from_handle(isolate.object_function()),
            AllocationType::Young,
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if self.has_value() {
            create_data_property(
                isolate,
                result,
                Handle_2::from_handle(factory.value_string()),
                DirectHandle::from_handle_js_any(self.value()),
            );
        }
        if self.has_writable() {
            create_data_property(
                isolate,
                result,
                Handle_2::from_handle(factory.writable_string()),
                DirectHandle::<Object, Handle<Object>>::from_handle_boolean(factory.to_boolean(self.writable())),
            );
        }
        if self.has_get() {
            create_data_property(
                isolate,
                result,
                Handle_2::from_handle(factory.get_string()),
                DirectHandle::<Object, Handle<Object>>::from_handle_smi_union_2(self.get()),
            );
        }
        if self.has_set() {
            create_data_property(
                isolate,
                result,
                Handle_2::from_handle(factory.set_string_2()),
                DirectHandle::<Object, Handle<Object>>::from_handle_smi_union_2(self.set()),
            );
        }
        if self.has_enumerable() {
            create_data_property(
                isolate,
                result,
                Handle_2::from_handle(factory.enumerable_string()),
                DirectHandle::<Object, Handle<Object>>::from_handle_boolean(factory.to_boolean(self.enumerable())),
            );
        }
        if self.has_configurable() {
            create_data_property(
                isolate,
                result,
                Handle_2::from_handle(factory.configurable_string()),
                DirectHandle::<Object, Handle<Object>>::from_handle_boolean(factory.to_boolean(self.configurable())),
            );
        }
        result
    }

    /// ES6 6.2.4.5
    /// ES6 6.2.4.5
    /// Returns false in case of exception.
    pub unsafe fn to_property_descriptor(isolate: Ptr<Isolate>, obj: Handle<JSAny>, desc: Ptr<Self>) -> bool {
        // 1. ReturnIfAbrupt(Obj).
        // 2. If Type(Obj) is not Object, throw a TypeError exception.
        if !is_js_receiver(obj.deref().base) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_js_any_handle(MessageTemplate::PropertyDescObject, obj)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return false;
        }
        // 3. Let desc be a new Property Descriptor that initially has no fields.
        rt::dcheck!(desc.is_empty());
        let receiver = <DirectHandle<JSReceiver>>::from_handle(cast::<JSReceiver, JSAny, _, Handle_2<JSReceiver>>(obj));
        if to_property_descriptor_fast_path(isolate.raw(), receiver, desc.raw()) {
            return true;
        }
        // enumerable?
        let mut enumerable = Handle::<JSAny>::new();
        // 4 through 6b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::from_handle_internalized_string(isolate.factory().enumerable_string()),
            enumerable.p(),
        ) {
            return false;
        }
        // 6c. Set the [[Enumerable]] field of desc to enum.
        if !enumerable.is_null() {
            desc.set_enumerable(Object::boolean_value(enumerable.deref().base, isolate));
        }
        // configurable?
        let mut configurable = Handle::<JSAny>::new();
        // 7 through 9b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::from_handle_internalized_string(isolate.factory().configurable_string()),
            configurable.p(),
        ) {
            return false;
        }
        // 9c. Set the [[Configurable]] field of desc to conf.
        if !configurable.is_null() {
            desc.set_configurable(Object::boolean_value(configurable.deref().base, isolate));
        }
        // value?
        let mut value = Handle::<JSAny>::new();
        // 10 through 12b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::from_handle_internalized_string(isolate.factory().value_string()),
            value.p(),
        ) {
            return false;
        }
        // 12c. Set the [[Value]] field of desc to value.
        if !value.is_null() {
            desc.set_value(DirectHandle::from_handle(value));
        }
        // writable?
        let mut writable = Handle::<JSAny>::new();
        // 13 through 15b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::from_handle_internalized_string(isolate.factory().writable_string()),
            writable.p(),
        ) {
            return false;
        }
        // 15c. Set the [[Writable]] field of desc to writable.
        if !writable.is_null() {
            desc.set_writable(Object::boolean_value(writable.deref().base, isolate));
        }
        // getter?
        let mut getter = Handle::<JSAny>::new();
        // 16 through 18b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::from_handle_internalized_string(isolate.factory().get_string()),
            getter.p(),
        ) {
            return false;
        }
        if !getter.is_null() {
            // 18c. If IsCallable(getter) is false and getter is not undefined,
            // throw a type_error exception.
            if !is_callable(getter.deref().base) && !is_undefined_object(getter.deref().base) {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_js_any_handle(MessageTemplate::ObjectGetterCallable, getter)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return false;
            }
            // 18d. Set the [[Get]] field of desc to getter.
            desc.set_get(DirectHandle::from_handle_js_any(getter));
        }
        // setter?
        let mut setter = Handle::<JSAny>::new();
        // 19 through 21b.
        if !get_property_if_present(
            isolate,
            receiver,
            DirectHandle::from_handle_internalized_string(isolate.factory().set_string_2()),
            setter.p(),
        ) {
            return false;
        }
        if !setter.is_null() {
            // 21c. If IsCallable(setter) is false and setter is not undefined,
            // throw a type_error exception.
            if !is_callable(setter.deref().base) && !is_undefined_object(setter.deref().base) {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_js_any_handle(MessageTemplate::ObjectSetterCallable, setter)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return false;
            }
            // 21d. Set the [[Set]] field of desc to setter.
            desc.set_set(DirectHandle::from_handle_js_any(setter));
        }
        // 22. If either desc.[[Get]] or desc.[[Set]] is present, then
        // 22a. If either desc.[[Value]] or desc.[[Writable]] is present,
        // throw a type_error exception.
        if (desc.has_get() || desc.has_set()) && (desc.has_value() || desc.has_writable()) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_js_any_handle(MessageTemplate::ValueAndAccessor, obj)
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return false;
        }
        // 23. Return desc.
        true
    }

    /// ES6 6.2.4.6
    pub unsafe fn complete_property_descriptor(isolate: Ptr<Isolate>, desc: Ptr<Self>) {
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
            if !desc.has_value() {
                desc.set_value(DirectHandle::from_handle_undefined(isolate.factory().undefined_value()));
            }
            // 4b. If Desc does not have a [[Writable]] field, set Desc.[[Writable]]
            //     to like.[[Writable]].
            if !desc.has_writable() {
                desc.set_writable(false);
            }
        } else {
            // 5. Else,
            // 5a. If Desc does not have a [[Get]] field, set Desc.[[Get]] to
            //     like.[[Get]].
            if !desc.has_get() {
                desc.set_get(DirectHandle::from_handle_undefined(isolate.factory().undefined_value()));
            }
            // 5b. If Desc does not have a [[Set]] field, set Desc.[[Set]] to
            //     like.[[Set]].
            if !desc.has_set() {
                desc.set_set(DirectHandle::from_handle_undefined(isolate.factory().undefined_value()));
            }
        }
        // 6. If Desc does not have an [[Enumerable]] field, set
        //    Desc.[[Enumerable]] to like.[[Enumerable]].
        if !desc.has_enumerable() {
            desc.set_enumerable(false);
        }
        // 7. If Desc does not have a [[Configurable]] field, set
        //    Desc.[[Configurable]] to like.[[Configurable]].
        if !desc.has_configurable() {
            desc.set_configurable(false);
        }
        // 8. Return Desc.
    }

    pub unsafe fn to_property_descriptor_object(
        &self,
        isolate: Ptr<Isolate>,
    ) -> DirectHandle<PropertyDescriptorObject> {
        let obj = isolate.factory().new_property_descriptor_object();
        let flags = PropertyDescriptorObjectFlags::new()
            .with_is_enumerable(self.enumerable_bit())
            .with_has_enumerable(self.has_enumerable_bit())
            .with_is_configurable(self.configurable_bit())
            .with_has_configurable(self.has_configurable_bit())
            .with_is_writable(self.writable_bit())
            .with_has_writable(self.has_writable_bit())
            .with_has_value(self.has_value())
            .with_has_get(self.has_get())
            .with_has_set(self.has_set());
        obj.set_flags(flags);
        if self.has_value() {
            obj.arrow().arrow().arrow().set_value(
                TaggedUnion::from_tagged_union_3(self.value.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if self.has_get() {
            obj.set_get(TaggedUnion::from_tagged_union_3(self.get.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        if self.has_set() {
            obj.set_set(TaggedUnion::from_tagged_union_3(self.set.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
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
        Object::boolean_value_raw(rt::bit_cast::<usize, TaggedObject>(value), isolate)
    }
}
