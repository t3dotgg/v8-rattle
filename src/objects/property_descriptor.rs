// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/property-descriptor.cc, src/objects/property-descriptor.h

use crate::include::v8_maybe::{Just_ShouldThrow_148, Maybe_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{allocation_type, kDontThrow, new_js_object_type};
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_DescriptorArray, DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object,
    DirectHandle_PropertyDescriptorObject, DirectHandle_String_, DirectHandle_e0a8, Handle_JSAny, Handle_String_,
    Handle_f729, direct_handle_Object, indirect_handle_0bac, indirect_handle_JSAny,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_AllocationSite, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::objects::casting::{
    Cast_JSAny_Object_DirectHandle, Cast_JSAny_Object_MaybeHandle, Cast_JSObject_JSPrototype_Tagged,
    Cast_JSObject_JSReceiver_DirectHandle, Cast_JSReceiver_JSAny_Handle, Cast_Name_String__Handle,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::heap_object::{HeapObject, IsJSObject_Tagged_HeapObject, IsJSReceiver};
use crate::src::objects::instance_type::JS_OBJECT_TYPE;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_objects::{JSAccessorPropertyDescriptor, JSDataPropertyDescriptor, JSObject, JSReceiver};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{IsCallable, Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::property_descriptor_object::{PropertyDescriptorObject, PropertyDescriptorObject_Flags};
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, NONE, PropertyAttributes, READ_ONLY, property_kind, property_location,
};
use crate::src::objects::tagged::{Tagged_1e08, Tagged_2663, Tagged_JSReceiver, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;

// Helper function for ToPropertyDescriptor. Comments describe steps for
// "enumerable", other properties are handled the same way.
// Returns false if an exception was thrown.
pub unsafe fn GetPropertyIfPresent(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    name: DirectHandle_String_,
    value: *mut Handle_JSAny,
) -> bool {
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        DirectHandle_Name::new_String__DirectHandle_String_(name),
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        LookupIterator::DEFAULT,
    );
    // 4. Let hasEnumerable be HasProperty(Obj, "enumerable").
    let has_property = JSReceiver::HasProperty(&raw mut it);
    // 5. ReturnIfAbrupt(hasEnumerable).
    if has_property.IsNothing() {
        return false;
    }
    // 6. If hasEnumerable is true, then
    if Maybe_bool::FromJust_const(&raw const has_property) == true {
        // 6a. Let enum be ToBoolean(Get(Obj, "enumerable")).
        // 6b. ReturnIfAbrupt(enum).
        if !Cast_JSAny_Object_MaybeHandle(Object::GetProperty(&raw mut it, false), SourceLocation::CurrentIfDebug())
            .ToHandle_JSAny(value)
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
    obj: DirectHandle_JSReceiver,
    desc: *mut PropertyDescriptor,
) -> bool {
    let raw_obj: Tagged_JSReceiver = obj.op_deref();
    if !IsJSObject_Tagged_HeapObject(raw_obj.base) {
        return false;
    }
    let raw_map = HeapObject::map(raw_obj.op_arrow() as *const HeapObject);
    if Map::instance_type(raw_map.op_arrow()) != JS_OBJECT_TYPE {
        return false;
    }
    if Map::is_access_check_needed(raw_map.op_arrow()) {
        return false;
    }
    if Map::prototype(raw_map.op_arrow())
        .base
        .base
        .op_ne_1_usize(Isolate::initial_object_prototype(isolate).op_deref().base.base)
    {
        return false;
    }
    // During bootstrapping, the object_function_prototype_map hasn't been
    // set up yet.
    if Bootstrapper::IsActive(Isolate::bootstrapper(isolate)) {
        return false;
    }
    if HeapObject::map(
        &raw const (*Cast_JSObject_JSPrototype_Tagged(
            Map::prototype(raw_map.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow())
        .base
        .base,
    )
    .base
    .base
    .op_ne_1_usize(
        Context::object_function_prototype_map(Isolate::raw_native_context(isolate).op_arrow() as *const Context)
            .base
            .base,
    ) {
        return false;
    }
    // TODO(jkummerow): support dictionary properties?
    if Map::is_dictionary_map(raw_map.op_arrow()) {
        return false;
    }
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(obj.op_arrow().op_arrow().op_arrow() as *const HeapObject),
        isolate,
    );
    let descs =
        DirectHandle_DescriptorArray::new(Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()), isolate);
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        let details = DescriptorArray::GetDetails(descs.op_arrow().op_arrow().op_arrow(), i);
        let mut value = DirectHandle_Object::new();
        if details.location() == property_location::kField {
            if details.kind() == property_kind::kData {
                value = DirectHandle_Object::new_JSAny(JSObject::FastPropertyAt(
                    isolate,
                    Cast_JSObject_JSReceiver_DirectHandle(obj, SourceLocation::CurrentIfDebug()),
                    details.representation(),
                    FieldIndex::ForDetails(map.op_deref(), details),
                ));
            } else {
                // Bail out to slow path.
                return false;
            }
        } else if details.kind() == property_kind::kData {
            value = direct_handle_Object(
                DescriptorArray::GetStrongValue(descs.op_arrow().op_arrow().op_arrow(), i),
                isolate,
            );
        } else {
            // Bail out to slow path.
            return false;
        }
        let key = DescriptorArray::GetKey(descs.op_arrow().op_arrow().op_arrow(), i);
        if key.base.base.op_eq_1_usize(roots.enumerable_string().base.base.base) {
            PropertyDescriptor::set_enumerable(desc, Object::BooleanValue_Isolate(value.op_deref(), isolate));
        } else if key.base.base.op_eq_1_usize(roots.configurable_string().base.base.base) {
            PropertyDescriptor::set_configurable(desc, Object::BooleanValue_Isolate(value.op_deref(), isolate));
        } else if key.base.base.op_eq_1_usize(roots.value_string().base.base.base) {
            PropertyDescriptor::set_value(
                desc,
                Cast_JSAny_Object_DirectHandle(value, SourceLocation::CurrentIfDebug()),
            );
        } else if key.base.base.op_eq_1_usize(roots.writable_string().base.base.base) {
            PropertyDescriptor::set_writable(desc, Object::BooleanValue_Isolate(value.op_deref(), isolate));
        } else if key.base.base.op_eq_1_usize(roots.get_string().base.base.base) {
            // Bail out to slow path to throw an exception if necessary.
            if !IsCallable(value.op_deref()) {
                return false;
            }
            PropertyDescriptor::set_get(
                desc,
                DirectHandle_e0a8::new_JSAny_DirectHandle_JSAny(Cast_JSAny_Object_DirectHandle(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        } else if key.base.base.op_eq_1_usize(roots.set_string().base.base.base) {
            // Bail out to slow path to throw an exception if necessary.
            if !IsCallable(value.op_deref()) {
                return false;
            }
            PropertyDescriptor::set_set(
                desc,
                DirectHandle_e0a8::new_JSAny_DirectHandle_JSAny(Cast_JSAny_Object_DirectHandle(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    if (PropertyDescriptor::has_get(desc) || PropertyDescriptor::has_set(desc))
        && (PropertyDescriptor::has_value(desc) || PropertyDescriptor::has_writable(desc))
    {
        // Bail out to slow path to throw an exception.
        return false;
    }
    true
}

pub unsafe fn CreateDataProperty(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    name: Handle_String_,
    value: DirectHandle_Object,
) {
    let result = JSObject::CreateDataProperty(
        isolate,
        object,
        {
            let mut v_1 = rt::room!(PropertyKey);
            PropertyKey::ctor_Handle(
                &raw mut v_1,
                isolate,
                Cast_Name_String__Handle(name, SourceLocation::CurrentIfDebug()),
            );
            v_1
        },
        value,
        Just_ShouldThrow_148(kDontThrow),
    );
    rt::check!(
        result.IsJust() && Maybe_bool::FromJust_const(&raw const result),
        V8_Fatal,
        c"result.IsJust() && result.FromJust()"
    );
}

impl PropertyDescriptor {
    // ES6 6.2.4.4 "FromPropertyDescriptor"
    pub unsafe fn ToObject(this: *mut Self, isolate: *mut Isolate) -> DirectHandle_JSObject {
        let factory = Isolate::factory(isolate);
        if Self::IsRegularAccessorProperty(this) {
            // Fast case for regular accessor properties.
            let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
                factory,
                DirectHandle_Map::new_Map(Isolate::accessor_property_descriptor_map(isolate)),
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().op_arrow().op_arrow(),
                JSAccessorPropertyDescriptor::kGetOffset as i32,
                Self::get(this).op_deref().base,
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().op_arrow().op_arrow(),
                JSAccessorPropertyDescriptor::kSetOffset as i32,
                Self::set(this).op_deref().base,
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().op_arrow().op_arrow(),
                JSAccessorPropertyDescriptor::kEnumerableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::enumerable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().op_arrow().op_arrow(),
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
            let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
                factory,
                DirectHandle_Map::new_Map(Isolate::data_property_descriptor_map(isolate)),
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            ));
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().op_arrow().op_arrow(),
                JSDataPropertyDescriptor::kValueOffset as i32,
                Self::value(this).op_deref().base,
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().op_arrow().op_arrow(),
                JSDataPropertyDescriptor::kWritableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::writable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().op_arrow().op_arrow(),
                JSDataPropertyDescriptor::kEnumerableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::enumerable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            JSObject::InObjectPropertyPutAtOffset(
                result.op_arrow().op_arrow().op_arrow(),
                JSDataPropertyDescriptor::kConfigurableOffset as i32,
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(Self::configurable(this)).base.base.base,
                ),
                UPDATE_WRITE_BARRIER,
            );
            return result;
        }
        let result = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
            factory,
            DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
            allocation_type::kYoung,
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        if Self::has_value(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle_String_::new_InternalizedString(FactoryBase_Factory::value_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_JSAny(Self::value(this)),
            );
        }
        if Self::has_writable(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle_String_::new_InternalizedString(FactoryBase_Factory::writable_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
                    factory as *mut FactoryBase_Factory,
                    Self::writable(this),
                )),
            );
        }
        if Self::has_get(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle_String_::new_InternalizedString(FactoryBase_Factory::get_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_7e4d(Self::get(this)),
            );
        }
        if Self::has_set(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle_String_::new_InternalizedString(FactoryBase_Factory::set_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_7e4d(Self::set(this)),
            );
        }
        if Self::has_enumerable(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle_String_::new_InternalizedString(FactoryBase_Factory::enumerable_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
                    factory as *mut FactoryBase_Factory,
                    Self::enumerable(this),
                )),
            );
        }
        if Self::has_configurable(this) {
            CreateDataProperty(
                isolate,
                result,
                Handle_String_::new_InternalizedString(FactoryBase_Factory::configurable_string(
                    factory as *mut FactoryBase_Factory,
                )),
                DirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
                    factory as *mut FactoryBase_Factory,
                    Self::configurable(this),
                )),
            );
        }
        result
    }

    // ES6 6.2.4.5
    // Returns false in case of exception.
    // static
    pub unsafe fn ToPropertyDescriptor(isolate: *mut Isolate, obj: Handle_JSAny, desc: *mut Self) -> bool {
        // 1. ReturnIfAbrupt(Obj).
        // 2. If Type(Obj) is not Object, throw a TypeError exception.
        if !IsJSReceiver(obj.op_deref().base) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_JSAny(
                        Isolate::factory(isolate),
                        message_template::kPropertyDescObject,
                        obj,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return false;
        }
        let receiver = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSAny_Handle(
            obj,
            SourceLocation::CurrentIfDebug(),
        ));
        if ToPropertyDescriptorFastPath(isolate, receiver, desc) {
            return true;
        }
        // enumerable?
        let mut enumerable = Handle_JSAny::new();
        // 4 through 6b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::enumerable_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            &raw mut enumerable,
        ) {
            return false;
        }
        // 6c. Set the [[Enumerable]] field of desc to enum.
        if !enumerable.base.is_null() {
            Self::set_enumerable(desc, Object::BooleanValue_Isolate(enumerable.op_deref().base, isolate));
        }
        // configurable?
        let mut configurable = Handle_JSAny::new();
        // 7 through 9b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::configurable_string(Isolate::factory(
                isolate,
            )
                as *mut FactoryBase_Factory)),
            &raw mut configurable,
        ) {
            return false;
        }
        // 9c. Set the [[Configurable]] field of desc to conf.
        if !configurable.base.is_null() {
            Self::set_configurable(desc, Object::BooleanValue_Isolate(configurable.op_deref().base, isolate));
        }
        // value?
        let mut value = Handle_JSAny::new();
        // 10 through 12b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::value_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            &raw mut value,
        ) {
            return false;
        }
        // 12c. Set the [[Value]] field of desc to value.
        if !value.base.is_null() {
            Self::set_value(desc, DirectHandle_JSAny::new_JSAny(value));
        }
        // writable?
        let mut writable = Handle_JSAny::new();
        // 13 through 15b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::writable_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            )),
            &raw mut writable,
        ) {
            return false;
        }
        // 15c. Set the [[Writable]] field of desc to writable.
        if !writable.base.is_null() {
            Self::set_writable(desc, Object::BooleanValue_Isolate(writable.op_deref().base, isolate));
        }
        // getter?
        let mut getter = Handle_JSAny::new();
        // 16 through 18b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::get_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            &raw mut getter,
        ) {
            return false;
        }
        if !getter.base.is_null() {
            // 18c. If IsCallable(getter) is false and getter is not undefined,
            // throw a TypeError exception.
            if !IsCallable(getter.op_deref().base) && !IsUndefined(getter.op_deref().base) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_JSAny(
                            Isolate::factory(isolate),
                            message_template::kObjectGetterCallable,
                            getter,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return false;
            }
            // 18d. Set the [[Get]] field of desc to getter.
            Self::set_get(desc, DirectHandle_e0a8::new_JSAny(getter));
        }
        // setter?
        let mut setter = Handle_JSAny::new();
        // 19 through 21b.
        if !GetPropertyIfPresent(
            isolate,
            receiver,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::set_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            &raw mut setter,
        ) {
            return false;
        }
        if !setter.base.is_null() {
            // 21c. If IsCallable(setter) is false and setter is not undefined,
            // throw a TypeError exception.
            if !IsCallable(setter.op_deref().base) && !IsUndefined(setter.op_deref().base) {
                Isolate::Throw(
                    isolate,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_JSAny(
                            Isolate::factory(isolate),
                            message_template::kObjectSetterCallable,
                            setter,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return false;
            }
            // 21d. Set the [[Set]] field of desc to setter.
            Self::set_set(desc, DirectHandle_e0a8::new_JSAny(setter));
        }
        // 22. If either desc.[[Get]] or desc.[[Set]] is present, then
        // 22a. If either desc.[[Value]] or desc.[[Writable]] is present,
        // throw a TypeError exception.
        if (Self::has_get(desc) || Self::has_set(desc)) && (Self::has_value(desc) || Self::has_writable(desc)) {
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_JSAny(
                        Isolate::factory(isolate),
                        message_template::kValueAndAccessor,
                        obj,
                    )
                    .op_deref()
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

    // ES6 6.2.4.6
    // static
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
                    DirectHandle_JSAny::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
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
                    DirectHandle_e0a8::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
                );
            }
            // 5b. If Desc does not have a [[Set]] field, set Desc.[[Set]] to
            //     like.[[Set]].
            if !Self::has_set(desc) {
                Self::set_set(
                    desc,
                    DirectHandle_e0a8::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory
                    )),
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
    }

    pub unsafe fn ToPropertyDescriptorObject(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> DirectHandle_PropertyDescriptorObject {
        let obj = Factory::NewPropertyDescriptorObject(Isolate::factory(isolate));
        let flags: PropertyDescriptorObject_Flags = PropertyDescriptorObject_Flags::new()
            .with_is_enumerable((*this).enumerable_())
            .with_has_enumerable((*this).has_enumerable_())
            .with_is_configurable((*this).configurable_())
            .with_has_configurable((*this).has_configurable_())
            .with_is_writable((*this).writable_())
            .with_has_writable((*this).has_writable_())
            .with_has_value(Self::has_value(this))
            .with_has_get(Self::has_get(this))
            .with_has_set(Self::has_set(this));
        PropertyDescriptorObject::set_flags(obj.op_arrow().op_arrow().op_arrow(), flags);
        if Self::has_value(this) {
            PropertyDescriptorObject::set_value(
                obj.op_arrow().op_arrow().op_arrow(),
                Tagged_1e08::new_JSAny((*this).value_.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Self::has_get(this) {
            PropertyDescriptorObject::set_get(
                obj.op_arrow().op_arrow().op_arrow(),
                Tagged_2663::new_668d((*this).get_.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        if Self::has_set(this) {
            PropertyDescriptorObject::set_set(
                obj.op_arrow().op_arrow().op_arrow(),
                Tagged_2663::new_668d((*this).set_.op_deref()),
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
    // TODO(42203211): When this class is only stack-allocated, the following
    // fields can change to DirectHandle. So far, there is one vector of property
    // descriptors used in JSReceiver::DefineProperties.
    pub value_: Handle_JSAny,
    pub get_: Handle_f729,
    pub set_: Handle_f729,
    pub name_: Handle_JSAny,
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
            value_: Handle_JSAny::new(),
            get_: Handle_f729::new(),
            set_: Handle_f729::new(),
            name_: Handle_JSAny::new(),
        }
    }

    // ES6 6.2.4.1
    #[inline]
    pub unsafe fn IsAccessorDescriptor(desc: *mut Self) -> bool { Self::has_get(desc) || Self::has_set(desc) }

    // ES6 6.2.4.2
    #[inline]
    pub unsafe fn IsDataDescriptor(desc: *mut Self) -> bool { Self::has_value(desc) || Self::has_writable(desc) }

    // ES6 6.2.4.3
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
    pub unsafe fn value(this: *const Self) -> Handle_JSAny { (*this).value_ }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: DirectHandle_JSAny) {
        (*this).value_ = indirect_handle_JSAny(value);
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
    pub unsafe fn get(this: *const Self) -> Handle_f729 { (*this).get_ }

    #[inline]
    pub unsafe fn set_get(this: *mut Self, get: DirectHandle_e0a8) { (*this).get_ = indirect_handle_0bac(get); }

    #[inline]
    pub unsafe fn has_get(this: *const Self) -> bool { !(*this).get_.base.is_null() }

    #[inline]
    pub unsafe fn set(this: *const Self) -> Handle_f729 { (*this).set_ }

    #[inline]
    pub unsafe fn set_set(this: *mut Self, set: DirectHandle_e0a8) { (*this).set_ = indirect_handle_0bac(set); }

    #[inline]
    pub unsafe fn has_set(this: *const Self) -> bool { !(*this).set_.base.is_null() }

    #[inline]
    pub unsafe fn name(this: *const Self) -> DirectHandle_JSAny { DirectHandle_JSAny::new_JSAny((*this).name_) }

    #[inline]
    pub unsafe fn set_name(this: *mut Self, name: DirectHandle_JSAny) { (*this).name_ = indirect_handle_JSAny(name); }

    #[inline]
    pub unsafe fn ToAttributes(this: *mut Self) -> PropertyAttributes {
        (if Self::has_enumerable(this) && !Self::enumerable(this) { DONT_ENUM } else { NONE } as i32
            | if Self::has_configurable(this) && !Self::configurable(this) { DONT_DELETE } else { NONE } as i32
            | if Self::has_writable(this) && !Self::writable(this) { READ_ONLY } else { NONE } as i32)
            as PropertyAttributes
    }
}
