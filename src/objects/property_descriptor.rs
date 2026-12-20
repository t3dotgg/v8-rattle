// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-descriptor.cc, src/objects/property-descriptor.h

use crate::instance_types;
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{ShouldThrow, allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_bf315, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::ENTRY;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_object::{
    BIT_FIELD_3, CAGE, DESCRIPTORS, DESCRIPTORS_MASK, DESCRIPTORS_SHIFT, ENTRIES, IS_DICTIONARY_MAP, IsJSReceiver,
    PROPERTIES, PROTOTYPE, TAG, TYPE_AND_BITS, object_at, object_of, word,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSAccessorPropertyDescriptor, JSDataPropertyDescriptor, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::property_descriptor_object::{PropertyDescriptorObject, PropertyDescriptorObject_Flags};
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, PropertyDetails, READ_ONLY, property_kind, property_location,
};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::union::{JSAny, Union_Smi_57b0, Union_Smi_HeapNumber_7edb, Union_Smi_HeapNumber_912c};
use crate::src::roots::roots::ReadOnlyRoots;

/// Helper function for ToPropertyDescriptor. Comments describe steps for
/// "enumerable", other properties are handled the same way.
/// Returns false if an exception was thrown.
pub unsafe fn GetPropertyIfPresent(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    name: DirectHandle<String_>,
    value: *mut Handle<JSAny>,
) -> bool {
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
        DirectHandle::<Name>::new_T_669::<String_>(name),
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
        LookupIterator::DEFAULT,
    );
    // 4. Let hasEnumerable be HasProperty(Obj, "enumerable").
    let has_property = JSReceiver::HasProperty(it);
    // 5. ReturnIfAbrupt(hasEnumerable).
    if has_property.v8_IsNothing_const_179c1() {
        return false;
    }
    // 6. If hasEnumerable is true, then
    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const has_property) == true {
        // 6a. Let enum be ToBoolean(Get(Obj, "enumerable")).
        // 6b. ReturnIfAbrupt(enum).
        if !internal_Cast_T_SourceLocation_520_bf315::<Object, JSAny>(
            Object::GetProperty(it, false),
            SourceLocation::CurrentIfDebug(),
        )
        .internal_ToHandle_T_const_64_1503d(value)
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
pub unsafe fn ToPropertyDescriptorFastPath(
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
    if Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) {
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
        if details.kind() != property_kind::kData {
            // Bail out to slow path.
            is_simple = false;
            break;
        }
        let value: usize;
        if details.location() != property_location::kField {
            value = cage.wrapping_add(*(entry.wrapping_add(8) as *const u32) as usize);
        } else if !details.representation().IsDouble() {
            let storage =
                if details.is_in_object() { object } else { cage.wrapping_add(word(object, PROPERTIES) as usize) };
            value = cage.wrapping_add(word(storage, (details.field_offset() as usize).wrapping_mul(4)) as usize);
        } else {
            // A new number, and everything may have moved.
            value = object_of(JSObject::FastPropertyAt(
                isolate,
                rt::bit_cast(obj),
                details.representation(),
                FieldIndex::ForDetails(rt::bit_cast::<usize, internal_Tagged_c3d49<Map>>(map), details),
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
            value_handle = rt::bit_cast(Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                rt::bit_cast::<usize, Tagged_Object>(value),
                isolate,
            ));
        } else if key == crate::static_roots::writable_string {
            set_flag(WRITABLE, truth(value, isolate));
        } else if key == crate::static_roots::get_string || key == crate::static_roots::set_string {
            // Bail out to slow path to throw an exception if necessary.
            if value & TAG == 0 || !Map::is_callable((object_at(value, 0) - TAG) as *const Map) {
                is_simple = false;
                break;
            }
            let handle: usize = rt::bit_cast(Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                rt::bit_cast::<usize, Tagged_Object>(value),
                isolate,
            ));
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
    (*desc).value_ = rt::bit_cast(value_handle);
    (*desc).get_ = rt::bit_cast(get);
    (*desc).set_ = rt::bit_cast(set);
    is_simple
}

pub unsafe fn CreateDataProperty(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    name: Handle<String_>,
    value: DirectHandle<Object>,
) {
    let result = JSObject::CreateDataProperty(
        isolate,
        object,
        {
            rt::local!(v_1, PropertyKey);
            PropertyKey::ctor_Handle(
                v_1,
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<String_, Name>(name, SourceLocation::CurrentIfDebug()),
            );
            *v_1
        },
        value,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
    );
    rt::check!(
        result.v8_IsJust_const_90e4f() && Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result),
        V8_Fatal,
        c"result.IsJust() && result.FromJust()"
    );
}

impl PropertyDescriptor {
    /// ES6 6.2.4.4
    /// ES6 6.2.4.4 "FromPropertyDescriptor"
    pub unsafe fn ToObject(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<JSObject> {
        let factory = Isolate::factory(isolate);
        if Self::IsRegularAccessorProperty(this) {
            // Fast case for regular accessor properties.
            let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
                factory,
                DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::accessor_property_descriptor_map(isolate)),
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSAccessorPropertyDescriptor::kGetOffset as i32,
                Self::get(this).internal_op_deref_const_fd519().base,
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSAccessorPropertyDescriptor::kSetOffset as i32,
                Self::set(this).internal_op_deref_const_fd519().base,
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSAccessorPropertyDescriptor::kEnumerableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::enumerable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSAccessorPropertyDescriptor::kConfigurableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::configurable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            return result;
        }
        if Self::IsRegularDataProperty(this) {
            // Fast case for regular data properties.
            let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
                factory,
                DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::data_property_descriptor_map(isolate)),
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSDataPropertyDescriptor::kValueOffset as i32,
                Self::value(this).internal_op_deref_const_fd519().base,
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSDataPropertyDescriptor::kWritableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::writable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSDataPropertyDescriptor::kEnumerableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::enumerable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                JSDataPropertyDescriptor::kConfigurableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::configurable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            return result;
        }
        let result = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
            factory,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if Self::has_value(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_value_string_cbbd6(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<JSAny>(Self::value(this)),
            );
        }
        if Self::has_writable(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_writable_string_3c86d(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
                    FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                        factory as *mut FactoryBase<Factory>,
                        Self::writable(this),
                    ),
                ),
            );
        }
        if Self::has_get(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_get_string_1626c(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Union_Smi_HeapNumber_7edb>(Self::get(this)),
            );
        }
        if Self::has_set(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle::<String_>::new_T_172::<InternalizedString>(FactoryBase::<Factory>::internal_set_string_62e8c(
                    factory as *mut FactoryBase<Factory>,
                )),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Union_Smi_HeapNumber_7edb>(Self::set(this)),
            );
        }
        if Self::has_enumerable(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_enumerable_string_7d458(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
                    FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                        factory as *mut FactoryBase<Factory>,
                        Self::enumerable(this),
                    ),
                ),
            );
        }
        if Self::has_configurable(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle::<String_>::new_T_172::<InternalizedString>(
                    FactoryBase::<Factory>::internal_configurable_string_a048c(factory as *mut FactoryBase<Factory>),
                ),
                DirectHandle::<Object>::internal_new_T_674_84c5b::<Boolean>(
                    FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
                        factory as *mut FactoryBase<Factory>,
                        Self::configurable(this),
                    ),
                ),
            );
        }
        result
    }

    /// ES6 6.2.4.5
    /// ES6 6.2.4.5
    /// Returns false in case of exception.
    /// static
    pub unsafe fn ToPropertyDescriptor(isolate: *mut Isolate, obj: Handle<JSAny>, desc: *mut Self) -> bool {
        // 1. ReturnIfAbrupt(Obj).
        // 2. If Type(Obj) is not Object, throw a TypeError exception.
        if !IsJSReceiver(obj.internal_op_deref_const_fd519().base) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<JSAny>(
                        Isolate::factory(isolate),
                        message_template::kPropertyDescObject,
                        obj,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        // 3. Let desc be a new Property Descriptor that initially has no fields.
        let receiver =
            DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                JSAny,
                JSReceiver,
            >(obj, SourceLocation::CurrentIfDebug()));
        if ToPropertyDescriptorFastPath(isolate, receiver, desc) {
            return true;
        }
        // enumerable?
        let mut enumerable = Handle::<JSAny>::new();
        // 4 through 6b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_enumerable_string_7d458(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut enumerable,
        ) {
            return false;
        }
        // 6c. Set the [[Enumerable]] field of desc to enum.
        if !enumerable.base.is_null() {
            Self::set_enumerable(
                desc,
                Object::BooleanValue::<Isolate>(enumerable.internal_op_deref_const_fd519().base, isolate),
            );
        }
        // configurable?
        let mut configurable = Handle::<JSAny>::new();
        // 7 through 9b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_configurable_string_a048c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut configurable,
        ) {
            return false;
        }
        // 9c. Set the [[Configurable]] field of desc to conf.
        if !configurable.base.is_null() {
            Self::set_configurable(
                desc,
                Object::BooleanValue::<Isolate>(configurable.internal_op_deref_const_fd519().base, isolate),
            );
        }
        // value?
        let mut value = Handle::<JSAny>::new();
        // 10 through 12b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_value_string_cbbd6(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut value,
        ) {
            return false;
        }
        // 12c. Set the [[Value]] field of desc to value.
        if !value.base.is_null() {
            Self::set_value(desc, DirectHandle::<JSAny>::internal_new_T_674_f08ef(value));
        }
        // writable?
        let mut writable = Handle::<JSAny>::new();
        // 13 through 15b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_writable_string_3c86d(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut writable,
        ) {
            return false;
        }
        // 15c. Set the [[Writable]] field of desc to writable.
        if !writable.base.is_null() {
            Self::set_writable(
                desc,
                Object::BooleanValue::<Isolate>(writable.internal_op_deref_const_fd519().base, isolate),
            );
        }
        // getter?
        let mut getter = Handle::<JSAny>::new();
        // 16 through 18b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_get_string_1626c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut getter,
        ) {
            return false;
        }
        if !getter.base.is_null() {
            // 18c. If IsCallable(getter) is false and getter is not undefined,
            // throw a TypeError exception.
            if !IsCallable(getter.internal_op_deref_const_fd519().base)
                && !IsUndefined(getter.internal_op_deref_const_fd519().base)
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<JSAny>(
                            Isolate::factory(isolate),
                            message_template::kObjectGetterCallable,
                            getter,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return false;
            }
            // 18d. Set the [[Get]] field of desc to getter.
            Self::set_get(desc, DirectHandle::<Union_Smi_HeapNumber_7edb>::internal_new_T_674_84c5b::<JSAny>(getter));
        }
        // setter?
        let mut setter = Handle::<JSAny>::new();
        // 19 through 21b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_set_string_62e8c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            &raw mut setter,
        ) {
            return false;
        }
        if !setter.base.is_null() {
            // 21c. If IsCallable(setter) is false and setter is not undefined,
            // throw a TypeError exception.
            if !IsCallable(setter.internal_op_deref_const_fd519().base)
                && !IsUndefined(setter.internal_op_deref_const_fd519().base)
            {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<JSAny>(
                            Isolate::factory(isolate),
                            message_template::kObjectSetterCallable,
                            setter,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return false;
            }
            // 21d. Set the [[Set]] field of desc to setter.
            Self::set_set(desc, DirectHandle::<Union_Smi_HeapNumber_7edb>::internal_new_T_674_84c5b::<JSAny>(setter));
        }
        // 22. If either desc.[[Get]] or desc.[[Set]] is present, then
        // 22a. If either desc.[[Value]] or desc.[[Writable]] is present,
        // throw a TypeError exception.
        if (Self::has_get(desc) || Self::has_set(desc)) && (Self::has_value(desc) || Self::has_writable(desc)) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<JSAny>(
                        Isolate::factory(isolate),
                        message_template::kValueAndAccessor,
                        obj,
                    )
                    .internal_op_deref_const_a21ff()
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
    pub unsafe fn CompletePropertyDescriptor(isolate: *mut Isolate, desc: *mut Self) {
        // 1. ReturnIfAbrupt(Desc).
        // 2. Assert: Desc is a Property Descriptor.
        // 3. Let like be Record{
        //        [[Value]]: undefined, [[Writable]]: false,
        //        [[Get]]: undefined, [[Set]]: undefined,
        //        [[Enumerable]]: false, [[Configurable]]: false}.
        // 4. If either IsGenericDescriptor(Desc) or IsDataDescriptor(Desc) is true,
        // then:
        if !Self::IsAccessorDescriptor(desc) {
            // 4a. If Desc does not have a [[Value]] field, set Desc.[[Value]] to
            //     like.[[Value]].
            if !Self::has_value(desc) {
                Self::set_value(
                    desc,
                    DirectHandle::<JSAny>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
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
                    DirectHandle::<Union_Smi_HeapNumber_7edb>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    ),
                );
            }
            // 5b. If Desc does not have a [[Set]] field, set Desc.[[Set]] to
            //     like.[[Set]].
            if !Self::has_set(desc) {
                Self::set_set(
                    desc,
                    DirectHandle::<Union_Smi_HeapNumber_7edb>::internal_new_T_674_84c5b::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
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

    pub unsafe fn ToPropertyDescriptorObject(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> DirectHandle<PropertyDescriptorObject> {
        let obj = Factory::NewPropertyDescriptorObject(Isolate::factory(isolate));
        let flags = PropertyDescriptorObject_Flags::new()
            .with_is_enumerable((*this).enumerable_())
            .with_has_enumerable((*this).has_enumerable_())
            .with_is_configurable((*this).configurable_())
            .with_has_configurable((*this).has_configurable_())
            .with_is_writable((*this).writable_())
            .with_has_writable((*this).has_writable_())
            .with_has_value(Self::has_value(this))
            .with_has_get(Self::has_get(this))
            .with_has_set(Self::has_set(this));
        PropertyDescriptorObject::set_flags(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), flags);
        if Self::has_value(this) {
            PropertyDescriptorObject::set_value(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_351e1::<Union_Smi_HeapNumber_912c, Tagged_Object>::internal_new_T_674_ebd87::<JSAny>(
                    (*this).value_.internal_op_deref_const_fd519(),
                ),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Self::has_get(this) {
            PropertyDescriptorObject::set_get(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_351e1::<Union_Smi_57b0, Tagged_Object>::internal_new_T_674_ebd87::<
                    Union_Smi_HeapNumber_7edb,
                >((*this).get_.internal_op_deref_const_fd519()),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Self::has_set(this) {
            PropertyDescriptorObject::set_set(
                obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_351e1::<Union_Smi_57b0, Tagged_Object>::internal_new_T_674_ebd87::<
                    Union_Smi_HeapNumber_7edb,
                >((*this).set_.internal_op_deref_const_fd519()),
                UPDATE_WRITE_BARRIER,
            );
        }
        obj
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDescriptor {
    pub bits: u8,
    /// TODO(42203211): When this class is only stack-allocated, the following
    /// fields can change to DirectHandle. So far, there is one vector of property
    /// descriptors used in JSReceiver::DefineProperties.
    pub value_: Handle<JSAny>,
    pub get_: Handle<Union_Smi_HeapNumber_7edb>,
    pub set_: Handle<Union_Smi_HeapNumber_7edb>,
    pub name_: Handle<JSAny>,
}

impl PropertyDescriptor {
    #[inline(always)]
    pub unsafe fn enumerable_(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_enumerable_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_enumerable_(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_enumerable_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn configurable_(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_configurable_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_configurable_(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_configurable_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn writable_(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_writable_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn has_writable_(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_writable_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 5, 1, value as u8) }
}

impl PropertyDescriptor {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bits: 0,
            value_: Handle::<JSAny>::new(),
            get_: Handle::<Union_Smi_HeapNumber_7edb>::new(),
            set_: Handle::<Union_Smi_HeapNumber_7edb>::new(),
            name_: Handle::<JSAny>::new(),
        }
    }

    /// ES6 6.2.4.1
    #[inline]
    pub unsafe fn IsAccessorDescriptor(desc: *mut Self) -> bool { Self::has_get(desc) || Self::has_set(desc) }

    /// ES6 6.2.4.2
    #[inline]
    pub unsafe fn IsDataDescriptor(desc: *mut Self) -> bool { Self::has_value(desc) || Self::has_writable(desc) }

    /// ES6 6.2.4.3
    #[inline]
    pub unsafe fn IsGenericDescriptor(desc: *mut Self) -> bool {
        !Self::IsAccessorDescriptor(desc) && !Self::IsDataDescriptor(desc)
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
    pub unsafe fn IsRegularAccessorProperty(this: *const Self) -> bool {
        Self::has_configurable(this)
            && Self::has_enumerable(this)
            && !Self::has_value(this)
            && !Self::has_writable(this)
            && Self::has_get(this)
            && Self::has_set(this)
    }

    #[inline]
    pub unsafe fn IsRegularDataProperty(this: *const Self) -> bool {
        Self::has_configurable(this)
            && Self::has_enumerable(this)
            && Self::has_value(this)
            && Self::has_writable(this)
            && !Self::has_get(this)
            && !Self::has_set(this)
    }

    #[inline]
    pub unsafe fn enumerable(this: *const Self) -> bool { (*this).enumerable_() }

    #[inline]
    pub unsafe fn set_enumerable(this: *mut Self, enumerable: bool) {
        (*this).set_enumerable_(enumerable);
        (*this).set_has_enumerable_(true);
    }

    #[inline]
    pub unsafe fn has_enumerable(this: *const Self) -> bool { (*this).has_enumerable_() }

    #[inline]
    pub unsafe fn configurable(this: *const Self) -> bool { (*this).configurable_() }

    #[inline]
    pub unsafe fn set_configurable(this: *mut Self, configurable: bool) {
        (*this).set_configurable_(configurable);
        (*this).set_has_configurable_(true);
    }

    #[inline]
    pub unsafe fn has_configurable(this: *const Self) -> bool { (*this).has_configurable_() }

    #[inline]
    pub unsafe fn value(this: *const Self) -> Handle<JSAny> { (*this).value_ }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: DirectHandle<JSAny>) {
        (*this).value_ = indirect_handle::<JSAny>(value);
    }

    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { !(*this).value_.base.is_null() }

    #[inline]
    pub unsafe fn writable(this: *const Self) -> bool { (*this).writable_() }

    #[inline]
    pub unsafe fn set_writable(this: *mut Self, writable: bool) {
        (*this).set_writable_(writable);
        (*this).set_has_writable_(true);
    }

    #[inline]
    pub unsafe fn has_writable(this: *const Self) -> bool { (*this).has_writable_() }

    #[inline]
    pub unsafe fn get(this: *const Self) -> Handle<Union_Smi_HeapNumber_7edb> { (*this).get_ }

    #[inline]
    pub unsafe fn set_get(this: *mut Self, get: DirectHandle<Union_Smi_HeapNumber_7edb>) {
        (*this).get_ = indirect_handle::<Union_Smi_HeapNumber_7edb>(get);
    }

    #[inline]
    pub unsafe fn has_get(this: *const Self) -> bool { !(*this).get_.base.is_null() }

    #[inline]
    pub unsafe fn set(this: *const Self) -> Handle<Union_Smi_HeapNumber_7edb> { (*this).set_ }

    #[inline]
    pub unsafe fn set_set(this: *mut Self, set: DirectHandle<Union_Smi_HeapNumber_7edb>) {
        (*this).set_ = indirect_handle::<Union_Smi_HeapNumber_7edb>(set);
    }

    #[inline]
    pub unsafe fn has_set(this: *const Self) -> bool { !(*this).set_.base.is_null() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> DirectHandle<JSAny> {
        DirectHandle::<JSAny>::internal_new_T_674_f08ef((*this).name_)
    }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: DirectHandle<JSAny>) {
        (*this).name_ = indirect_handle::<JSAny>(name);
    }

    #[inline]
    pub unsafe fn ToAttributes(this: *mut Self) -> PropertyAttributes {
        (if Self::has_enumerable(this) && !Self::enumerable(this) { DONT_ENUM } else { NONE })
            | if Self::has_configurable(this) && !Self::configurable(this) { DONT_DELETE } else { NONE }
            | if Self::has_writable(this) && !Self::writable(this) { READ_ONLY } else { NONE }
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
        Object::BooleanValue::<Isolate>(rt::bit_cast::<usize, Tagged_Object>(value), isolate)
    }
}
