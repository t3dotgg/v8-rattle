// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-object.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137, v8_Nothing_135_f3b17};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__vector::vector::vector_PrivateMember;
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::flags::{Flags, base_op_and_T_T_10d27};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_f628d};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_260ef, base_Vector_02473, base_Vector_d161b};
use crate::src::common::globals::{
    IsPrivateMethodOrAccessorVariableMode, IsStaticFlag, LanguageMode, ShouldThrow, StoreOrigin, allocation_type,
    define_keyed_own_property_in_literal_flag, ic_check_type, inline_cache_state, is_static_flag, kAcquireLoad,
    kDontThrow, kEnumerationOrder, kPropertyAdditionOrder, kStartAtReceiver, kThrowOnError, new_js_object_type,
    store_origin, variable_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleVector, DirectHandle_JSPrototype, DirectHandle_Number, Handle, HandleScope,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Cast_Smi_Object_Tagged, TryCast_JSPrototype_Object_DirectHandle,
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{
    BaseNameDictionary, Dictionary, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::{
    HOLEY_ELEMENTS, IsDoubleElementsKind, IsFastPackedElementsKind, IsHoleyElementsKind, PACKED_ELEMENTS,
    TERMINAL_FAST_ELEMENTS_KIND,
};
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, FixedArray, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsCell, IsFunctionTemplateInfo, IsJSArray, IsJSFunction,
    IsJSFunction_Tagged_HeapObject, IsJSGlobalObject, IsJSGlobalObject_Tagged_HeapObject,
    IsJSGlobalProxy_Tagged_HeapObject, IsJSObject, IsJSObject_Tagged_HeapObject, IsJSReceiver, IsName,
    IsSharedFunctionInfo, IsString, IsSymbol,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::keys::{KeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::{IsUniqueName_Tagged_Object, Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    IsCallable, IsSpecialReceiverMap, KEEP_INOBJECT_PROPERTIES, Object, UPDATE_WRITE_BARRIER, enforce_define_semantics,
};
use crate::src::objects::oddball::{Boolean, Null, Undefined};
use crate::src::objects::oddball_predicates::{
    IsNull, IsNullOrUndefined, IsNull_Tagged_HeapObject, IsPropertyCellHole, IsTrue, IsUndefined,
    IsUndefined_Tagged_HeapObject,
};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, ENUMERABLE_STRINGS, NONE, PRIVATE_NAMES_ONLY, PropertyAttributes,
    PropertyAttributesFromInt, PropertyDetails, PropertyFilter, READ_ONLY, SKIP_SYMBOLS, property_constness,
    property_kind,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfoWithProperties};
use crate::src::objects::union::{JSAny, Union_e133, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl Runtime {
    pub unsafe fn GetObjectProperty(
        isolate: *mut Isolate,
        lookup_start_object: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        mut receiver: DirectHandle<JSAny>,
        is_found: *mut bool,
    ) -> MaybeDirectHandle<Object> {
        if receiver.is_null() {
            receiver = lookup_start_object;
        }
        if IsNullOrUndefined(lookup_start_object.internal_op_deref_const_8c205().base) {
            ErrorUtils::ThrowLoadFromNullOrUndefined(
                isolate,
                DirectHandle::<Object>::new_T_669::<JSAny>(lookup_start_object),
                MaybeDirectHandle::<Object>::new_T_259::<Object>(key),
            );
            return MaybeDirectHandle::<Object>::new();
        }
        let mut success = false;
        rt::local!(lookup_key, PropertyKey);
        PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key, &raw mut success);
        if !success {
            return MaybeDirectHandle::<Object>::new();
        }
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            isolate,
            receiver,
            *lookup_key,
            lookup_start_object,
            LookupIterator::DEFAULT,
        );
        let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Object::GetProperty(it, false));
        if result.is_null() {
            return result;
        }
        if !is_found.is_null() {
            *is_found = LookupIterator::state(it) != LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
                && LookupIterator::state(it) != LookupIterator::NOT_FOUND;
        }
        result
    }

    pub unsafe fn HasProperty(
        isolate: *mut Isolate,
        object: DirectHandle<Object>,
        key: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        // Check that {object} is actually a receiver.
        if !IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_f36f(
                        Isolate::factory(isolate_2),
                        message_template::kInvalidInOperatorUse,
                        key,
                        object,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        let receiver =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug());
        // Convert the {key} to a name.
        let mut name = DirectHandle::<Name>::new();
        if !Object::ToName_DirectHandle(isolate, key).internal_To_T_const_289_0bbc7(&raw mut name) {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        // Lookup the {name} on {receiver}.
        let maybe = JSReceiver::HasProperty_Isolate_ptr(isolate, receiver, name);
        if maybe.v8_IsNothing_const_179c1() {
            return MaybeDirectHandle::<Object>::new();
        }
        MaybeDirectHandle::<Object>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe),
        ))
    }

    pub unsafe fn DeleteObjectProperty(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        key: DirectHandle<Object>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        let mut success = false;
        rt::local!(lookup_key, PropertyKey);
        PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key, &raw mut success);
        if !success {
            return v8_Nothing_135_9b137();
        }
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
            *lookup_key,
            LookupIterator::OWN,
        );
        JSReceiver::DeleteProperty(it, language_mode)
    }
}

/// https://tc39.es/ecma262/#sec-object.keys
pub unsafe fn Runtime_ObjectKeys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // https://tc39.es/ecma262/#sec-object.keys
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectKeys(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectKeys(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // Collect the own keys for the {receiver}.
    let mut keys = DirectHandle::<FixedArray>::new();
    let isolate_3 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        ENUMERABLE_STRINGS,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .internal_To_T_const_85_50569(&raw mut keys)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(keys.internal_op_deref_const_6bcd5().base.base)
}

/// https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
pub unsafe fn Runtime_ObjectGetOwnPropertyNames(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectGetOwnPropertyNames(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectGetOwnPropertyNames(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // Collect the own keys for the {receiver}.
    // TODO(v8:9401): We should extend the fast path of KeyAccumulator::GetKeys to
    // also use fast path even when filter = SKIP_SYMBOLS.
    let mut keys = DirectHandle::<FixedArray>::new();
    let isolate_3 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        SKIP_SYMBOLS,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .internal_To_T_const_85_50569(&raw mut keys)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(keys.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_ObjectGetOwnPropertyNamesTryFast(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectGetOwnPropertyNamesTryFast(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectGetOwnPropertyNamesTryFast(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    let nod = Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    let mut keys = DirectHandle::<FixedArray>::new();
    if nod != 0 && Map::NumberOfEnumerableProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == nod {
        let isolate_3 = isolate;
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            receiver,
            key_collection_mode::kOwnOnly,
            ENUMERABLE_STRINGS,
            get_keys_conversion::kConvertToString,
            false,
            false,
        )
        .internal_To_T_const_85_50569(&raw mut keys)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    } else {
        let isolate_4 = isolate;
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            receiver,
            key_collection_mode::kOwnOnly,
            SKIP_SYMBOLS,
            get_keys_conversion::kConvertToString,
            false,
            false,
        )
        .internal_To_T_const_85_50569(&raw mut keys)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(keys.internal_op_deref_const_6bcd5().base.base)
}

/// ES6 19.1.3.2
pub unsafe fn Runtime_ObjectHasOwnProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 19.1.3.2
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectHasOwnProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectHasOwnProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let property = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    // TODO(ishell): To improve performance, consider performing the to-string
    // conversion of {property} before calling into the runtime.
    let mut success = false;
    rt::local!(key, PropertyKey);
    PropertyKey::ctor_Object_DirectHandle(key, isolate, property, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    if IsJSReceiver(object.internal_op_deref_const_8c205().base) {
        let receiver =
            internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSReceiver>(object, SourceLocation::CurrentIfDebug());
        let maybe: Maybe<bool> = if (*key).is_element() {
            JSReceiver::HasOwnProperty(isolate, receiver, (*key).index())
        } else {
            JSReceiver::HasOwnProperty_DirectHandle_Name(isolate, receiver, (*key).name())
        };
        if maybe.v8_IsNothing_const_179c1() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate)
                .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe))
                .base
                .base
                .base,
        );
    } else if IsString(object.internal_op_deref_const_8c205().base) {
        return Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(if (*key).is_element() { (*key).index() < String_::length(internal_Cast_T_SourceLocation_520_7b03b::<JSAny, String_>(object.internal_op_deref_const_8c205(), SourceLocation::CurrentIfDebug()).op_arrow()) as usize } else { Name::Equals((*key).name().op_arrow().internal_op_arrow_const_e867b().op_arrow(), internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_ad19d::<InternalizedString>(ReadOnlyRoots::new_Isolate_ptr(isolate).length_string())) }).base.base.base);
    } else if IsNullOrUndefined(object.internal_op_deref_const_8c205().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kUndefinedOrNullToObject)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base)
}

pub unsafe fn Runtime_HasOwnConstDataProperty(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HasOwnConstDataProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasOwnConstDataProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let property = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let mut success = false;
    rt::local!(key, PropertyKey);
    PropertyKey::ctor_Object_DirectHandle(key, isolate, property, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if IsJSObject(object.internal_op_deref_const_1a7e3()) {
        let js_obj =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(object, SourceLocation::CurrentIfDebug());
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(js_obj),
            *key,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(js_obj),
            LookupIterator::OWN,
        );
        match LookupIterator::state(it) {
            LookupIterator::NOT_FOUND => {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(false).base.base.base,
                );
            }
            LookupIterator::DATA => {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate)
                        .boolean_value(LookupIterator::constness(it) == property_constness::kConst)
                        .base
                        .base
                        .base,
                );
            }
            LookupIterator::INTERCEPTOR
            | LookupIterator::TRANSITION
            | LookupIterator::ACCESS_CHECK
            | LookupIterator::JSPROXY
            | LookupIterator::WASM_OBJECT
            | LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND
            | LookupIterator::ACCESSOR
            | LookupIterator::MODULE_NAMESPACE => {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
                );
            }
            LookupIterator::STRING_LOOKUP_START_OBJECT => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_IsDictPropertyConstTrackingEnabled(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsDictPropertyConstTrackingEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsDictPropertyConstTrackingEnabled(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(false).base.base.base)
}

pub unsafe fn Runtime_AddDictionaryProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AddDictionaryProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddDictionaryProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(1));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let property_details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
        property_kind::kData,
        NONE,
        PropertyDetails::kConstIfDictConstnessTracking,
        0,
    );
    let mut dictionary = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(
        JSReceiver::property_dictionary(
            receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ),
        isolate,
    );
    let isolate_2 = isolate;
    if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::Add_DirectHandle(
        isolate,
        dictionary,
        name,
        value,
        property_details,
        std::ptr::null_mut::<InternalIndex>(),
    )
    .internal_To_T_const_289_0bbc7(&raw mut dictionary)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    if Name::IsInteresting(name.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate) {
        NameDictionary::set_may_have_interesting_properties(
            dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
    }
    JSReceiver::SetProperties(
        receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut JSReceiver,
        internal_Tagged_351e1::<Union_e133, Tagged_HeapObject>::internal_new_T_674_418ab::<NameDictionary>(
            dictionary.internal_op_deref_const_6bcd5(),
        ),
    );
    value.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_AddPrivateBrand(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AddPrivateBrand(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddPrivateBrand(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let brand = DirectHandle::<Symbol>::internal_new_T_674_f08ef(args.at::<Symbol>(1));
    let mut context = DirectHandle::<Context>::internal_new_T_674_f08ef(args.at::<Context>(2));
    let mut depth = args.smi_value_at(3);
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
        DirectHandle::<Name>::new_T_669::<Symbol>(brand),
        LookupIterator::OWN,
    );
    // InitializeInstanceElements ( O, constructor )
    // 1. Let methods be the value of constructor.[[PrivateMethods]].
    // 2. If methods is not empty, then
    //   a. If the host is a web browser, then
    //     i. Perform ? HostEnsureCanAddPrivateElement(O).
    //   b. If ? IsExtensible(O) is false, throw a TypeError exception.
    //   c. For each PrivateElement method of methods, do
    //     i. Perform ? PrivateMethodOrAccessorAdd(O, method).
    if JSReceiver::CheckPrivateNameStore(it, true).v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let attributes = DONT_ENUM | DONT_DELETE | READ_ONLY;
    // Look for the context in |depth| in the context chain to store it
    // in the instance with the brand variable as key, which is needed by
    // the debugger for retrieving names of private methods.
    while depth > 0 {
        context = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Context>(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
                Context::GetNoCell(
                    context.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    Context::PREVIOUS_INDEX as i32,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        depth = depth.wrapping_sub(1);
    }
    let added_brand = Object::AddDataProperty(
        it,
        DirectHandle::<Object>::new_T_669::<Context>(context),
        attributes,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
        store_origin::kMaybeKeyed,
        enforce_define_semantics::kSet,
    );
    if added_brand.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(receiver.internal_op_deref_const_6bcd5().base.base)
}

/// ES6 section 19.1.2.2 Object.create ( O [ , Properties ] )
/// TODO(verwaest): Support the common cases with precached map directly in
/// an Object.create stub.
pub unsafe fn Runtime_ObjectCreate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 section 19.1.2.2 Object.create ( O [ , Properties ] )
    // TODO(verwaest): Support the common cases with precached map directly in
    // an Object.create stub.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectCreate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectCreate(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_prototype = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let properties = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let mut obj = DirectHandle::<JSObject>::new();
    // 1. If Type(O) is neither Object nor Null, throw a TypeError exception.
    let mut prototype = DirectHandle_JSPrototype::new();
    if !TryCast_JSPrototype_Object_DirectHandle(maybe_prototype, &raw mut prototype) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object_MessageTemplate_DirectHandle_Object_1094(
                    Isolate::factory(isolate_2),
                    message_template::kProtoObjectOrNull,
                    maybe_prototype,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // 2. Let obj be ObjectCreate(O).
    let isolate_3 = isolate;
    if !JSObject::ObjectCreate(isolate, prototype).internal_To_T_const_289_0bbc7(&raw mut obj) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 3. If Properties is not undefined, then
    if !IsUndefined(properties.internal_op_deref_const_1a7e3()) {
        // a. Return ? ObjectDefineProperties(obj, Properties).
        // Define the properties if properties was specified and is not undefined.
        let mut result = DirectHandle::<Object>::new();
        let isolate_4 = isolate;
        if !JSReceiver::DefineProperties(isolate, DirectHandle::<Object>::new_T_669::<JSObject>(obj), properties)
            .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        return result.internal_op_deref_const_1a7e3();
    }
    // 4. Return obj.
    Tagged_Object::new_TaggedImpl_1_usize(obj.internal_op_deref_const_6bcd5().base.base)
}

impl Runtime {
    pub unsafe fn SetObjectProperty_MaybeDirectHandle_JSAny(
        isolate: *mut Isolate,
        lookup_start_obj: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
        maybe_receiver: MaybeDirectHandle<JSAny>,
        store_origin: StoreOrigin,
        should_throw: Maybe<u32>,
    ) -> MaybeDirectHandle<Object> {
        let mut receiver = DirectHandle::<JSAny>::new();
        if !maybe_receiver.internal_ToHandle_T_const_282_87837(&raw mut receiver) {
            receiver = lookup_start_obj;
        }
        if IsNullOrUndefined(lookup_start_obj.internal_op_deref_const_8c205().base) {
            let maybe_property = Object::NoSideEffectsToMaybeString(isolate, key);
            let mut property_name = DirectHandle::<String_>::new();
            if maybe_property.internal_ToHandle_T_const_282_87837(&raw mut property_name) {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_de769::<JSAny, String_>(
                            Isolate::factory(isolate_2),
                            message_template::kNonObjectPropertyStoreWithProperty,
                            lookup_start_obj,
                            property_name,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            } else {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<JSAny>(
                            Isolate::factory(isolate_3),
                            message_template::kNonObjectPropertyStore,
                            lookup_start_obj,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        }
        // Check if the given key is an array index.
        let mut success = false;
        rt::local!(lookup_key, PropertyKey);
        PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key, &raw mut success);
        if !success {
            return MaybeDirectHandle::<Object>::new();
        }
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            it,
            isolate,
            receiver,
            *lookup_key,
            lookup_start_obj,
            LookupIterator::DEFAULT,
        );
        if IsSymbol(key.internal_op_deref_const_1a7e3())
            && Symbol::is_any_private_name(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Symbol>(
                    key.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        {
            let can_store = JSReceiver::CheckPrivateNameStore(it, false);
            if can_store.v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const can_store) {
                return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
        }
        if Object::SetProperty(it, value, store_origin, should_throw).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
    }

    pub unsafe fn SetObjectProperty(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
        should_throw: Maybe<u32>,
    ) -> MaybeDirectHandle<Object> {
        Self::SetObjectProperty_MaybeDirectHandle_JSAny(
            isolate,
            object,
            key,
            value,
            MaybeDirectHandle::<JSAny>::new_T_259::<JSAny>(object),
            store_origin,
            should_throw,
        )
    }

    pub unsafe fn DefineObjectOwnProperty(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Object> {
        if IsNullOrUndefined(object.internal_op_deref_const_8c205().base) {
            let maybe_property = Object::NoSideEffectsToMaybeString(isolate, key);
            let mut property_name = DirectHandle::<String_>::new();
            if maybe_property.internal_ToHandle_T_const_282_87837(&raw mut property_name) {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_T_1094_de769::<JSAny, String_>(
                            Isolate::factory(isolate_2),
                            message_template::kNonObjectPropertyStoreWithProperty,
                            object,
                            property_name,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            } else {
                let isolate_3 = isolate;
                Isolate::Throw(
                    isolate_3,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<JSAny>(
                            Isolate::factory(isolate_3),
                            message_template::kNonObjectPropertyStore,
                            object,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        }
        // Check if the given key is an array index.
        let mut success = false;
        rt::local!(lookup_key, PropertyKey);
        PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key, &raw mut success);
        if !success {
            return MaybeDirectHandle::<Object>::new();
        }
        if IsSymbol(key.internal_op_deref_const_1a7e3())
            && Symbol::is_any_private_name(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Symbol>(
                    key.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
        {
            rt::local!(it, LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                it,
                isolate,
                object,
                *lookup_key,
                LookupIterator::OWN,
            );
            let can_store = JSReceiver::CheckPrivateNameStore(it, true);
            if can_store.v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            // If the state is ACCESS_CHECK, the faliled access check callback
            // is configured but it did't throw.
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const can_store) {
                return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                    FactoryBase::<Factory>::internal_undefined_value_cd139(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                );
            }
            if JSReceiver::AddPrivateField(it, value, v8_Nothing_135_f3b17()).v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
        } else if JSReceiver::CreateDataProperty(isolate, object, *lookup_key, value, v8_Nothing_135_f3b17())
            .v8_IsEmpty_const_ccf13()
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(value)
    }
}

pub unsafe fn Runtime_InternalSetPrototype(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_InternalSetPrototype(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InternalSetPrototype(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let prototype = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    if JSReceiver::SetPrototype(isolate, obj, prototype, false, kThrowOnError).v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(obj.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_OptimizeObjectForAddingMultipleProperties(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_OptimizeObjectForAddingMultipleProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OptimizeObjectForAddingMultipleProperties(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let properties = args.smi_value_at(1);
    // Conservative upper limit to prevent fuzz tests from going OOM.
    if properties > 100000 {
        return Isolate::ThrowIllegalOperation(isolate);
    }
    if JSReceiver::HasFastProperties(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver)
        && !IsJSGlobalProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
    {
        JSObject::NormalizeProperties(
            isolate,
            object,
            KEEP_INOBJECT_PROPERTIES,
            properties,
            c"OptimizeForAdding".as_ptr(),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_ObjectValues(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectValues(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectValues(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let mut values = DirectHandle::<FixedArray>::new();
    let isolate_2 = isolate;
    if !JSReceiver::GetOwnValues(isolate, receiver, ENUMERABLE_STRINGS, true)
        .internal_To_T_const_289_0bbc7(&raw mut values)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(values),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ObjectValuesSkipFastPath(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectValuesSkipFastPath(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectValuesSkipFastPath(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let mut value = DirectHandle::<FixedArray>::new();
    let isolate_2 = isolate;
    if !JSReceiver::GetOwnValues(isolate, receiver, ENUMERABLE_STRINGS, false)
        .internal_To_T_const_289_0bbc7(&raw mut value)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(value),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ObjectEntries(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectEntries(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectEntries(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let mut entries = DirectHandle::<FixedArray>::new();
    let isolate_2 = isolate;
    if !JSReceiver::GetOwnEntries(isolate, receiver, ENUMERABLE_STRINGS, true)
        .internal_To_T_const_289_0bbc7(&raw mut entries)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(entries),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ObjectEntriesSkipFastPath(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectEntriesSkipFastPath(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectEntriesSkipFastPath(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let mut entries = DirectHandle::<FixedArray>::new();
    let isolate_2 = isolate;
    if !JSReceiver::GetOwnEntries(isolate, receiver, ENUMERABLE_STRINGS, false)
        .internal_To_T_const_289_0bbc7(&raw mut entries)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(entries),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ObjectIsExtensible(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ObjectIsExtensible(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectIsExtensible(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let result: Maybe<bool> = if IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
        JSReceiver::IsExtensible(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
        )
    } else {
        v8_Just_T_148_b0ff5::<bool>(false)
    };
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_JSReceiverPreventExtensionsThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverPreventExtensionsThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverPreventExtensionsThrow(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    if JSReceiver::PreventExtensions(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
        kThrowOnError,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_JSReceiverPreventExtensionsDontThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverPreventExtensionsDontThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverPreventExtensionsDontThrow(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let result = JSReceiver::PreventExtensions(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
        kDontThrow,
    );
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_JSReceiverGetPrototypeOf(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverGetPrototypeOf(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverGetPrototypeOf(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let mut result = DirectHandle_JSPrototype::new();
    let isolate_2 = isolate;
    if !JSReceiver::GetPrototype(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_5a375().base.base)
}

pub unsafe fn Runtime_JSReceiverSetPrototypeOfThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverSetPrototypeOfThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverSetPrototypeOfThrow(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let proto = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    if JSReceiver::SetPrototype(isolate, object, proto, true, kThrowOnError).v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(object.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_JSReceiverSetPrototypeOfDontThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverSetPrototypeOfDontThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverSetPrototypeOfDontThrow(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let proto = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let result = JSReceiver::SetPrototype(isolate, object, proto, true, kDontThrow);
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_GetProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lookup_start_obj = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let mut key_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let mut receiver_obj = lookup_start_obj;
    if args.length() == 3 {
        receiver_obj = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(2));
    }
    // Fast cases for getting named properties of the lookup_start_obj JSObject
    // itself.
    //
    // The global proxy objects has to be excluded since LookupOwn on
    // the global proxy object can return a valid result even though the
    // global proxy object never has properties.  This is the case
    // because the global proxy object forwards everything to its hidden
    // prototype including own lookups.
    //
    // Additionally, we need to make sure that we do not cache results
    // for objects that require access checks.

    // Convert string-index keys to their number variant to avoid internalization
    // below; and speed up subsequent conversion to index.
    let mut index: u32 = 0;
    if IsString(key_obj.internal_op_deref_const_1a7e3())
        && String_::AsArrayIndex(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                key_obj.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            &raw mut index,
        )
    {
        key_obj = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromUint::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                index,
            ),
        );
    }
    if IsJSObject(lookup_start_obj.internal_op_deref_const_8c205().base) {
        let lookup_start_object = internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSObject>(
            lookup_start_obj,
            SourceLocation::CurrentIfDebug(),
        );
        if IsName(key_obj.internal_op_deref_const_1a7e3())
            && (!IsSpecialReceiverMap(HeapObject::map(
                lookup_start_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
            )) || (IsJSGlobalObject(lookup_start_obj.internal_op_deref_const_8c205().base)
                && !Map::has_named_interceptor(
                    HeapObject::map(
                        lookup_start_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                    )
                    .op_arrow(),
                )))
        {
            let mut key =
                internal_Cast_T_SourceLocation_520_cef79::<Object, Name>(key_obj, SourceLocation::CurrentIfDebug());
            key = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), key);
            key_obj = DirectHandle::<Object>::new_T_669::<Name>(key);
            if IsJSGlobalObject_Tagged_HeapObject(lookup_start_object.internal_op_deref_const_6bcd5().base) {
                rt::check!(
                    !Map::is_access_check_needed(
                        HeapObject::map(lookup_start_object.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const HeapObject)
                        .op_arrow()
                    ),
                    V8_Fatal,
                    c"!lookup_start_object->map()->is_access_check_needed()"
                );
                // Attempt dictionary lookup.
                let dictionary = JSGlobalObject::global_dictionary(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                        lookup_start_object.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    kAcquireLoad,
                );
                let entry = HashTable::<GlobalDictionary, GlobalDictionaryShape>::FindEntry_Isolate_DirectHandle_Name(
                    dictionary.op_arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>,
                    isolate,
                    key,
                );
                if entry.is_found() {
                    let cell = GlobalDictionary::CellAt(dictionary.op_arrow(), entry);
                    if PropertyCell::property_details(cell.op_arrow()).kind() == property_kind::kData {
                        let value = PropertyCell::value(cell.op_arrow());
                        if !IsPropertyCellHole(value) {
                            return value;
                        }
                        // If value is the hole (meaning, absent) do the general lookup.
                    }
                }
            } else if !JSReceiver::HasFastProperties(
                lookup_start_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver,
            ) {
                // Attempt dictionary lookup.
                let dictionary = JSReceiver::property_dictionary(
                    lookup_start_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver,
                );
                let entry =
                    HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                        { NameDictionaryShape::kMatchNeedsHoleCheck },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>, isolate, key
                    );
                if entry.is_found()
                    && Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                        DirectHandle<Name>,
                        { NameDictionary::kEntryDetailsIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry
                    )
                    .kind()
                        == property_kind::kData
                {
                    let val = Dictionary::<NameDictionary, NameDictionaryShape>::ValueAt::<
                        { NameDictionary::kEntryValueIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dictionary.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry
                    );
                    if !IsSharedFunctionInfo(val) {
                        return val;
                    }
                }
            }
        } else if IsSmi_Tagged_Object(key_obj.internal_op_deref_const_1a7e3()) {
            // JSObject without a name key. If the key is a Smi, check for a
            // definite out-of-bounds access to elements, which is a strong indicator
            // that subsequent accesses will also call the runtime. Proactively
            // transition elements to FAST_*_ELEMENTS to avoid excessive boxing of
            // doubles for those future calls in the case that the elements would
            // become PACKED_DOUBLE_ELEMENTS.
            let mut elements_kind =
                JSObject::GetElementsKind(lookup_start_object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            if IsDoubleElementsKind(elements_kind) {
                if Smi::ToInt(key_obj.internal_op_deref_const_1a7e3())
                    >= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        JSObject::elements(lookup_start_object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                            .op_arrow(),
                    )) as i32
                {
                    elements_kind = if IsHoleyElementsKind(elements_kind) { HOLEY_ELEMENTS } else { PACKED_ELEMENTS };
                    JSObject::TransitionElementsKind(isolate, lookup_start_object, elements_kind);
                }
            }
        }
    } else if IsString(lookup_start_obj.internal_op_deref_const_8c205().base)
        && IsSmi_Tagged_Object(key_obj.internal_op_deref_const_1a7e3())
    {
        // Fast case for string indexing using [] with a smi index.
        let str_ = internal_Cast_T_SourceLocation_520_cef79::<JSAny, String_>(
            lookup_start_obj,
            SourceLocation::CurrentIfDebug(),
        );
        let smi_index =
            Cast_Smi_Object_Tagged(key_obj.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value()
                as u32;
        if smi_index < String_::length(str_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let factory = Isolate::factory(isolate);
            return Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase::<Factory>::internal_LookupSingleCharacterStringFromCode_u16_1a98a(
                    factory as *mut FactoryBase<Factory>,
                    String_::Get(
                        String_::Flatten_String__DirectHandle(isolate, str_, allocation_type::kYoung)
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                        smi_index,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            );
        }
    }
    // Fall back to GetObjectProperty.
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Runtime::GetObjectProperty(isolate, lookup_start_obj, key_obj, receiver_obj, std::ptr::null_mut::<bool>())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_SetKeyedProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetKeyedProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetKeyedProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Runtime::SetObjectProperty(isolate, object, key, value, store_origin::kMaybeKeyed, v8_Nothing_135_f3b17())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_DefineObjectOwnProperty(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineObjectOwnProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineObjectOwnProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Runtime::DefineObjectOwnProperty(isolate, object, key, value, store_origin::kMaybeKeyed)
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_SetNamedProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetNamedProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetNamedProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !Runtime::SetObjectProperty(isolate, object, key, value, store_origin::kNamed, v8_Nothing_135_f3b17())
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// ES6 section 12.5.4.
pub unsafe fn DeleteProperty(
    isolate: *mut Isolate,
    object: DirectHandle<Object>,
    key: DirectHandle<Object>,
    language_mode: LanguageMode,
) -> Tagged_Object {
    let mut receiver = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let result = Runtime::DeleteObjectProperty(isolate, receiver, key, language_mode);
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_DeleteProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DeleteProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeleteProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let language_mode = args.smi_value_at(2);
    DeleteProperty(isolate, object, key, language_mode != 0)
}

pub unsafe fn Runtime_ShrinkNameDictionary(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ShrinkNameDictionary(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShrinkNameDictionary(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let dictionary = DirectHandle::<NameDictionary>::internal_new_T_674_f08ef(args.at::<NameDictionary>(0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Dictionary::<NameDictionary, NameDictionaryShape>::Shrink_DirectHandle(isolate, dictionary)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

pub unsafe fn Runtime_ShrinkSwissNameDictionary(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ShrinkSwissNameDictionary(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShrinkSwissNameDictionary(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let dictionary = DirectHandle::<SwissNameDictionary>::internal_new_T_674_f08ef(args.at::<SwissNameDictionary>(0));
    Tagged_Object::new_TaggedImpl_1_usize(
        SwissNameDictionary::Shrink_DirectHandle(isolate, dictionary).internal_op_deref_const_6bcd5().base.base,
    )
}

/// ES6 section 12.9.3, operator in.
pub unsafe fn Runtime_HasProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 section 12.9.3, operator in.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HasProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    // Check that {object} is actually a receiver.
    if !IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_f36f(
                    Isolate::factory(isolate_2),
                    message_template::kInvalidInOperatorUse,
                    key,
                    object,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug());
    // Convert the {key} to a name.
    let mut name = DirectHandle::<Name>::new();
    let isolate_3 = isolate;
    if !Object::ToName_DirectHandle(isolate, key).internal_To_T_const_289_0bbc7(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // Lookup the {name} on {receiver}.
    let maybe = JSReceiver::HasProperty_Isolate_ptr(isolate, receiver, name);
    if maybe.v8_IsNothing_const_179c1() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_GetOwnPropertyKeys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetOwnPropertyKeys(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetOwnPropertyKeys(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let filter_value = args.smi_value_at(1);
    let filter = filter_value as PropertyFilter;
    let mut keys = DirectHandle::<FixedArray>::new();
    let isolate_2 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        object,
        key_collection_mode::kOwnOnly,
        filter,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .internal_To_T_const_85_50569(&raw mut keys)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle::<FixedArrayBase>::new_T_669::<FixedArray>(keys),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ToFastProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToFastProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToFastProperties(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    if IsJSObject(object.internal_op_deref_const_1a7e3()) && !IsJSGlobalObject(object.internal_op_deref_const_1a7e3()) {
        JSObject::MigrateSlowToFast(
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(object, SourceLocation::CurrentIfDebug()),
            0,
            c"RuntimeToFastProperties".as_ptr(),
        );
    }
    object.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_AllocateHeapNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AllocateHeapNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateHeapNumber(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::NewHeapNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0)
            .internal_op_deref_const_a21ff()
            .base
            .base,
    )
}

pub unsafe fn Runtime_NewObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NewObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewObject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(1));
    let mut result = Handle::<JSObject>::new();
    let isolate_2 = isolate;
    if !JSObject::New(
        target,
        new_target,
        DirectHandle::<AllocationSite>::internal_new_T_674_f08ef(Handle::<AllocationSite>::null()),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

pub unsafe fn Runtime_GetDerivedMap(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetDerivedMap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetDerivedMap(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(1));
    let rab_gsab = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    if IsTrue(rab_gsab.internal_op_deref_const_1a7e3()) {
        let mut result = DirectHandle::<Map>::new();
        let isolate_2 = isolate;
        if !JSFunction::GetDerivedRabGsabTypedArrayMap(isolate, target, new_target)
            .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
    } else {
        let mut result_2 = Handle::<Map>::new();
        let isolate_3 = isolate;
        if !JSFunction::GetDerivedMap(isolate, target, new_target).internal_To_T_const_80_722a3(&raw mut result_2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result_2.internal_op_deref_const_a21ff().base.base)
    }
}

pub unsafe fn Runtime_CompleteInobjectSlackTrackingForMap(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CompleteInobjectSlackTrackingForMap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CompleteInobjectSlackTrackingForMap(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(args.at::<Map>(0));
    MapUpdater::CompleteInobjectSlackTracking(isolate, initial_map.internal_op_deref_const_6bcd5());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_TryMigrateInstance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_TryMigrateInstance(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TryMigrateInstance(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    // It could have been a DCHECK but we call this function directly from tests.
    if !Map::is_deprecated(
        HeapObject::map(js_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            .op_arrow(),
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    // This call must not cause lazy deopts, because it's called from deferred
    // code where we can't handle lazy deopts for lack of a suitable bailout
    // ID. So we just try migration and signal failure if necessary,
    // which will also trigger a deopt.
    if !JSObject::TryMigrateInstance(isolate, js_object) {
        return Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base);
    }
    Tagged_Object::new_TaggedImpl_1_usize(js_object.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let js_object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    if !JSObject::TryMigrateInstance(isolate, js_object) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    Map::set_is_migration_target(
        HeapObject::map(js_object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
            .op_arrow(),
        true,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn IsValidAccessor(isolate: *mut Isolate, obj: DirectHandle<Object>) -> bool {
    IsNullOrUndefined(obj.internal_op_deref_const_1a7e3()) || IsCallable(obj.internal_op_deref_const_1a7e3())
}

/// Implements part of 8.12.9 DefineOwnProperty.
/// There are 3 cases that lead here:
/// Step 4b - define a new accessor property.
/// Steps 9c & 12 - replace an existing data property with an accessor property.
/// Step 12 - update an existing accessor property with an accessor or generic
///           descriptor.
pub unsafe fn Runtime_DefineAccessorPropertyUnchecked(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Implements part of 8.12.9 DefineOwnProperty.
    // There are 3 cases that lead here:
    // Step 4b - define a new accessor property.
    // Steps 9c & 12 - replace an existing data property with an accessor property.
    // Step 12 - update an existing accessor property with an accessor or generic
    //           descriptor.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineAccessorPropertyUnchecked(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineAccessorPropertyUnchecked(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    rt::check!(!IsNull_Tagged_HeapObject(obj.internal_op_deref_const_6bcd5().base), V8_Fatal, c"!IsNull(*obj)");
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(1));
    let getter = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    rt::check!(IsValidAccessor(isolate, getter), V8_Fatal, c"IsValidAccessor(isolate, getter)");
    let setter = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
    rt::check!(IsValidAccessor(isolate, setter), V8_Fatal, c"IsValidAccessor(isolate, setter)");
    let attrs = PropertyAttributesFromInt(args.smi_value_at(4));
    let isolate_2 = isolate;
    if JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(obj, name, getter, setter, attrs).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetFunctionName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetFunctionName(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetFunctionName(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(1));
    let function =
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(value, SourceLocation::CurrentIfDebug());
    DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    if !JSFunction::SetName(
        isolate,
        function,
        name,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        ),
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    // Class constructors do not reserve in-object space for name field.
    value.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_DefineKeyedOwnPropertyInLiteral(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineKeyedOwnPropertyInLiteral(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineKeyedOwnPropertyInLiteral(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let name = args.at::<Object>(1);
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let flag = args.smi_value_at(3);
    let maybe_vector = args.at::<HeapObject>(4);
    if !IsUndefined_Tagged_HeapObject(maybe_vector.internal_op_deref_const_34859()) {
        let index = args.tagged_index_value_at(5);
        let vector = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
            maybe_vector,
            SourceLocation::CurrentIfDebug(),
        );
        rt::local!(nexus, FeedbackNexus);
        FeedbackNexus::ctor(nexus, isolate, vector, FeedbackVector::ToSlot(index as isize));
        if FeedbackNexus::ic_state(nexus) == inline_cache_state::UNINITIALIZED {
            if IsUniqueName_Tagged_Object(name.internal_op_deref_const_2e33d()) {
                FeedbackNexus::ConfigureMonomorphic(
                    nexus,
                    DirectHandle::<Name>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        Object,
                        Name,
                    >(
                        name, SourceLocation::CurrentIfDebug()
                    )),
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                        HeapObject::map(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                        ),
                        isolate,
                    ),
                    &MaybeObjectDirectHandle::new(),
                );
            } else {
                FeedbackNexus::ConfigureMegamorphic_IcCheckType(nexus, ic_check_type::kProperty);
            }
        } else if FeedbackNexus::ic_state(nexus) == inline_cache_state::MONOMORPHIC {
            if FeedbackNexus::GetFirstMap(nexus).base.base.op_ne::<1>(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .base
                    .base,
            ) || FeedbackNexus::GetName(nexus).base.base.op_ne::<1>(name.internal_op_deref_const_2e33d().base)
            {
                FeedbackNexus::ConfigureMegamorphic_IcCheckType(nexus, ic_check_type::kProperty);
            }
        }
    }
    let flags = Flags::<i32, i32>::base_new_T_8f479(flag);
    if base_op_and_T_T_10d27(flags, define_keyed_own_property_in_literal_flag::kSetFunctionName).to_i32() != 0 {
        let function =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(value, SourceLocation::CurrentIfDebug());
        DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(function.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        if !JSFunction::SetName(
            isolate,
            function,
            DirectHandle::<Name>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<Object, Name>(
                name,
                SourceLocation::CurrentIfDebug(),
            )),
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        // Class constructors do not reserve in-object space for name field.
    }
    rt::local!(key, PropertyKey);
    PropertyKey::internal_ctor_Isolate_ptr_T_171_6ae89::<Object>(key, isolate, name);
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
        *key,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(object),
        LookupIterator::OWN,
    );
    JSObject::DefineOwnPropertyIgnoreAttributes(
        it,
        value,
        NONE,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kDontThrow),
        JSObject::DONT_FORCE_FIELD,
        enforce_define_semantics::kSet,
        store_origin::kNamed,
        MaybeDirectHandle::<Object>::new(),
    );
    // Cannot fail since this should only be called when
    // creating an object literal.
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    // Return the value so that
    // BaselineCompiler::VisitDefineKeyedOwnPropertyInLiteral doesn't have to
    // save the accumulator.
    value.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_HasFastPackedElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HasFastPackedElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFastPackedElements(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let obj = Cast_HeapObject_Object_Tagged(args.op_index(0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(IsFastPackedElementsKind(Map::elements_kind(HeapObject::map(obj.op_arrow()).op_arrow())))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_IsJSReceiver(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsJSReceiver(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsJSReceiver(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let obj = args.op_index(0);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(IsJSReceiver(obj)).base.base.base,
    )
}

pub unsafe fn Runtime_GetFunctionName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetFunctionName(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetFunctionName(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    Tagged_Object::new_TaggedImpl_1_usize(
        JSFunction::GetName(isolate, function).internal_op_deref_const_a21ff().base.base,
    )
}

pub unsafe fn Runtime_DefineGetterPropertyUnchecked(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineGetterPropertyUnchecked(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineGetterPropertyUnchecked(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(1));
    let getter = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(2));
    let attrs = PropertyAttributesFromInt(args.smi_value_at(3));
    if String_::length(
        internal_Cast_T_SourceLocation_520_d1ea1::<String_, String_>(
            SharedFunctionInfo::Name(
                JSFunction::shared(getter.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    ) == 0
    {
        let getter_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(getter.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        if !JSFunction::SetName(
            isolate,
            getter,
            name,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_get_string_1626c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            getter_map.internal_op_deref_const_6bcd5(),
            HeapObject::map(getter.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        rt::check!(_cmp, V8_Fatal, c"*getter_map == getter->map()");
    }
    let isolate_2 = isolate;
    if JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        object,
        name,
        DirectHandle::<Object>::new_T_669::<JSFunction>(getter),
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        attrs,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetDataProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetDataProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetDataProperties(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let source = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    // 2. If source is undefined or null, let keys be an empty List.
    if IsUndefined(source.internal_op_deref_const_1a7e3()) || IsNull(source.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if JSReceiver::SetOrCopyDataProperties(
        isolate,
        target,
        source,
        kEnumerationOrder,
        base_Vector_02473::<DirectHandle<Object>>::new(),
        true,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_CopyDataProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CopyDataProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CopyDataProperties(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let source = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    // 2. If source is undefined or null, let keys be an empty List.
    if IsUndefined(source.internal_op_deref_const_1a7e3()) || IsNull(source.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if JSReceiver::SetOrCopyDataProperties(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(target),
        source,
        kPropertyAdditionOrder,
        base_Vector_02473::<DirectHandle<Object>>::new(),
        false,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_CopyDataPropertiesWithExcludedPropertiesOnStack(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CopyDataPropertiesWithExcludedPropertiesOnStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CopyDataPropertiesWithExcludedPropertiesOnStack(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let excluded_property_count = args.smi_value_at(1);
    // The excluded_property_base is passed as a raw stack pointer. This is safe
    // because the stack pointer is aligned, so it looks like a Smi to the GC.
    let excluded_property_base = args.op_index(2).base.ptr() as *mut usize;
    // Also make sure that the given base pointer points to to on-stack values.
    // If source is undefined or null, throw a non-coercible error.
    if IsNullOrUndefined(source.internal_op_deref_const_1a7e3()) {
        return ErrorUtils::ThrowLoadFromNullOrUndefined(isolate, source, MaybeDirectHandle::<Object>::new());
    }
    rt::local!(excluded_properties, DirectHandleVector<Object>);
    DirectHandleVector::<Object>::ctor_Isolate_ptr(excluded_properties, isolate, excluded_property_count as usize);
    let _excluded_properties = rt::guard(excluded_properties);
    for i in 0..excluded_property_count {
        // Because the excluded properties on stack is from high address
        // to low address, so we need to use sub
        let mut property = Handle::<Object>::new_usize_ptr(excluded_property_base.offset((i as isize).wrapping_neg()));
        let mut property_num: u32 = 0;
        // We convert string to number if possible, in cases of computed
        // properties resolving to numbers, which would've been strings
        // instead because of our call to %ToName() in the desugaring for
        // computed properties.
        if IsString(property.internal_op_deref_const_2e33d())
            && String_::AsArrayIndex(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                    property.internal_op_deref_const_2e33d(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                &raw mut property_num,
            )
        {
            property = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromUint::<0>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    property_num,
                ),
            );
        }
        *DirectHandleVector::<Object>::op_index(excluded_properties, i as usize) =
            DirectHandle::<Object>::internal_new_T_674_f08ef(property);
    }
    let target = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    if JSReceiver::SetOrCopyDataProperties(
        isolate,
        DirectHandle::<JSReceiver>::new_T_669::<JSObject>(target),
        source,
        kPropertyAdditionOrder,
        base_Vector_02473::<DirectHandle<Object>>::new_T_usize(
            DirectHandleVector::<Object>::data(excluded_properties),
            DirectHandleVector::<Object>::size(excluded_properties),
        ),
        false,
    )
    .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(target.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_DefineSetterPropertyUnchecked(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_DefineSetterPropertyUnchecked(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineSetterPropertyUnchecked(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(1));
    let setter = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(2));
    let attrs = PropertyAttributesFromInt(args.smi_value_at(3));
    if String_::length(
        internal_Cast_T_SourceLocation_520_d1ea1::<String_, String_>(
            SharedFunctionInfo::Name(
                JSFunction::shared(setter.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    ) == 0
    {
        let setter_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(setter.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        if !JSFunction::SetName(
            isolate,
            setter,
            name,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_set_string_62e8c(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            setter_map.internal_op_deref_const_6bcd5(),
            HeapObject::map(setter.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        rt::check!(_cmp, V8_Fatal, c"*setter_map == setter->map()");
    }
    let isolate_2 = isolate;
    if JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        object,
        name,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
        DirectHandle::<Object>::new_T_669::<JSFunction>(setter),
        attrs,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_ToObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToObject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering.
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_ToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToNumber(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let mut result = DirectHandle_Number::new();
    let isolate_2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, input).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_8c205().base
}

pub unsafe fn Runtime_ToNumeric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToNumeric(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToNumeric(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = args.at::<Object>(0);
    let mut result = Handle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::ToNumeric_Object_Handle(isolate, input).internal_To_T_const_80_722a3(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_2e33d()
}

pub unsafe fn Runtime_ToLength(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToLength(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let mut result = Handle::<Object>::new();
    let isolate_2 = isolate;
    if !Object::ToLength(isolate, input).internal_To_T_const_80_722a3(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_2e33d()
}

pub unsafe fn Runtime_ToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToString(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, input).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_ToName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToName(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToName(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let mut result = DirectHandle::<Name>::new();
    let isolate_2 = isolate;
    if !Object::ToName_DirectHandle(isolate, input).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_HasInPrototypeChain(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HasInPrototypeChain(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasInPrototypeChain(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let prototype = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    if !IsJSReceiver(object.internal_op_deref_const_1a7e3()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    let result = JSReceiver::HasInPrototypeChain(
        isolate,
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(object, SourceLocation::CurrentIfDebug()),
        prototype,
    );
    if result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result))
            .base
            .base
            .base,
    )
}

/// ES6 section 7.4.7 CreateIterResultObject ( value, done )
pub unsafe fn Runtime_CreateIterResultObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // ES6 section 7.4.7 CreateIterResultObject ( value, done )
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreateIterResultObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateIterResultObject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let done = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSIteratorResult(
            Isolate::factory(isolate),
            value,
            Object::BooleanValue::<Isolate>(done.internal_op_deref_const_1a7e3(), isolate),
        )
        .internal_op_deref_const_6bcd5()
        .base
        .base,
    )
}

pub unsafe fn Runtime_CreateDataProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreateDataProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateDataProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let o = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let mut success = false;
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
        isolate,
        o,
        *lookup_key,
        value,
        v8_Just_T_148_b0ff5::<ShouldThrow>(kThrowOnError),
    )
    .v8_IsEmpty_const_ccf13()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.internal_op_deref_const_1a7e3()
}

pub unsafe fn Runtime_SetOwnPropertyIgnoreAttributes(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetOwnPropertyIgnoreAttributes(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetOwnPropertyIgnoreAttributes(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let o = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let key = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let attributes = args.smi_value_at(3);
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !JSObject::SetOwnPropertyIgnoreAttributes(
        o,
        DirectHandle::<Name>::new_T_669::<String_>(key),
        value,
        attributes as PropertyAttributes,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

/// Returns a PropertyDescriptorObject (property-descriptor-object.h)
pub unsafe fn Runtime_GetOwnPropertyDescriptorObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Returns a PropertyDescriptorObject (property-descriptor-object.h)
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetOwnPropertyDescriptorObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetOwnPropertyDescriptorObject(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let name = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(1));
    let mut desc = PropertyDescriptor::new();
    let found = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
        isolate,
        object,
        DirectHandle::<Object>::new_T_669::<Name>(name),
        &raw mut desc,
    );
    if found.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        PropertyDescriptor::ToPropertyDescriptorObject(&raw mut desc, isolate)
            .internal_op_deref_const_6bcd5()
            .base
            .base,
    )
}

pub type PrivateMemberType = i32;
pub mod private_member_type {
    pub const kPrivateField: i32 = 0;
    pub const kPrivateAccessor: i32 = 1;
    pub const kPrivateMethod: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateMember {
    pub type_: PrivateMemberType,
    /// It's the class constructor for static methods/accessors,
    /// the brand symbol for instance methods/accessors,
    /// and the private name symbol for fields.
    pub brand_or_field_symbol: Handle<Object>,
    pub value: Handle<Object>,
}

impl PrivateMember {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: 0, brand_or_field_symbol: Handle::<Object>::new(), value: Handle::<Object>::new() }
    }
}

pub unsafe fn CollectPrivateMethodsAndAccessorsFromContext(
    isolate: *mut Isolate,
    context: DirectHandle<Context>,
    desc: DirectHandle<String_>,
    brand: Handle<Object>,
    is_static_flag: IsStaticFlag,
    results: *mut vector_PrivateMember,
) {
    let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_Isolate_ptr_439a9(
        Context::scope_info(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        isolate,
    );
    let mut lookup_result = rt::room!(VariableLookupResult);
    let context_index = ScopeInfo::ContextSlotIndex_VariableLookupResult_ptr(
        scope_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        desc.internal_op_deref_const_6bcd5(),
        &raw mut lookup_result,
    );
    if context_index == -1
        || !IsPrivateMethodOrAccessorVariableMode(lookup_result.mode)
        || lookup_result.is_static_flag != is_static_flag
    {
        return;
    }
    let slot_value = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
        Context::GetNoCell(context.op_arrow().internal_op_arrow_const_e867b().op_arrow(), context_index),
        isolate,
    );
    vector_PrivateMember::__Cr_push_back_T_6da8b(
        results,
        &mut PrivateMember {
            type_: if lookup_result.mode == variable_mode::kPrivateMethod {
                private_member_type::kPrivateMethod
            } else {
                private_member_type::kPrivateAccessor
            },
            brand_or_field_symbol: brand,
            value: slot_value,
        },
    );
}

pub unsafe fn CollectPrivateMembersFromReceiver(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    desc: DirectHandle<String_>,
    results: *mut vector_PrivateMember,
) -> Maybe<bool> {
    let key_filter = PRIVATE_NAMES_ONLY;
    let mut keys = DirectHandle::<FixedArray>::new();
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        key_filter,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .internal_To_T_const_85_50569(&raw mut keys)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    if IsJSFunction_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
        let func = Handle::<JSFunction>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSFunction>(
                receiver.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(func.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        if SharedFunctionInfo::is_class_constructor(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            && SharedFunctionInfo::has_static_private_methods_or_accessors(
                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
        {
            let receiver_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
                JSFunction::context(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSFunction>(
                        receiver.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                ),
                isolate,
            );
            CollectPrivateMethodsAndAccessorsFromContext(
                isolate,
                receiver_context,
                desc,
                Handle::<Object>::new_T_172::<JSFunction>(func),
                is_static_flag::kStatic,
                results,
            );
        }
    }
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    for i in 0..keys_len {
        let obj_key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::internal_get_u32_const_e54c5(
                keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        let symbol = Handle::<Symbol>::internal_new_T_Isolate_ptr_8d6f3(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Symbol>(
                obj_key.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        rt::check!(
            Symbol::is_any_private_name(symbol.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"symbol->is_any_private_name()"
        );
        let mut value = Handle::<Object>::new();
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(symbol),
        )
        .internal_To_T_const_80_722a3(&raw mut value)
        {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        if Symbol::is_private_brand(symbol.internal_op_arrow_const_e867b().op_arrow()) {
            let value_context = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Context>(
                    value.internal_op_deref_const_2e33d(),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            CollectPrivateMethodsAndAccessorsFromContext(
                isolate,
                value_context,
                desc,
                Handle::<Object>::new_T_172::<Symbol>(symbol),
                is_static_flag::kNotStatic,
                results,
            );
        } else {
            let symbol_desc = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Symbol::description(symbol.internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            if String_::Equals(
                symbol_desc.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                desc.internal_op_deref_const_6bcd5(),
            ) {
                vector_PrivateMember::__Cr_push_back_T_6da8b(
                    results,
                    &mut PrivateMember {
                        type_: private_member_type::kPrivateField,
                        brand_or_field_symbol: Handle::<Object>::new_T_172::<Symbol>(symbol),
                        value,
                    },
                );
            }
        }
    }
    v8_Just_T_148_b0ff5::<bool>(true)
}

pub unsafe fn FindPrivateMembersFromReceiver(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    desc: DirectHandle<String_>,
    not_found_message: MessageTemplate,
    result: *mut PrivateMember,
) -> Maybe<bool> {
    let mut results = vector_PrivateMember::new();
    let _results = rt::guard(&raw mut results);
    if CollectPrivateMembersFromReceiver(isolate, receiver, desc, &raw mut results).v8_IsEmpty_const_ccf13() {
        return v8_Nothing_135_9b137();
    }
    if vector_PrivateMember::empty(&raw const results) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError_DirectHandle_String_(Isolate::factory(isolate_2), not_found_message, desc)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    } else if vector_PrivateMember::size(&raw const results) > 1 {
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError_DirectHandle_String_(
                    Isolate::factory(isolate_3),
                    message_template::kConflictingPrivateName,
                    desc,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    *result = *vector_PrivateMember::op_index(&raw mut results, 0);
    v8_Just_T_148_b0ff5::<bool>(true)
}

impl Runtime {
    pub unsafe fn HasPrivateMember(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String_>,
    ) -> MaybeDirectHandle<Object> {
        let mut results = vector_PrivateMember::new();
        let _results = rt::guard(&raw mut results);
        if CollectPrivateMembersFromReceiver(isolate, receiver, desc, &raw mut results).v8_IsEmpty_const_ccf13() {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        if vector_PrivateMember::size(&raw const results) > 1 {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_String_(
                        Isolate::factory(isolate_2),
                        message_template::kConflictingPrivateName,
                        desc,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle::<Object>::new_T_263::<Boolean>(FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            !vector_PrivateMember::empty(&raw const results),
        ))
    }

    pub unsafe fn GetPrivateMember(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String_>,
    ) -> MaybeDirectHandle<Object> {
        let mut result = PrivateMember::new();
        if FindPrivateMembersFromReceiver(
            isolate,
            receiver,
            desc,
            message_template::kInvalidPrivateMemberRead,
            &raw mut result,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        match result.type_ {
            private_member_type::kPrivateField | private_member_type::kPrivateMethod => {
                return MaybeDirectHandle::<Object>::new_T_263::<Object>(result.value);
            }
            private_member_type::kPrivateAccessor => {
                // The accessors are collected from the contexts, so there is no need to
                // perform brand checks.
                let pair = internal_Cast_T_SourceLocation_520_d4b93::<Object, AccessorPair>(
                    result.value,
                    SourceLocation::CurrentIfDebug(),
                );
                if IsNull(AccessorPair::getter(pair.internal_op_arrow_const_e867b().op_arrow())) {
                    let isolate_2 = isolate;
                    Isolate::Throw(
                        isolate_2,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewError_DirectHandle_String_(
                                Isolate::factory(isolate_2),
                                message_template::kInvalidPrivateGetterAccess,
                                desc,
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                let getter = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        AccessorPair::getter(pair.internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
                    isolate,
                    DirectHandle::<Object>::new_T_669::<JSFunction>(getter),
                    DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
                    base_Vector_d161b::<DirectHandle<Object>>::new(),
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetPrivateMember(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String_>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let mut result = PrivateMember::new();
        if FindPrivateMembersFromReceiver(
            isolate,
            receiver,
            desc,
            message_template::kInvalidPrivateMemberRead,
            &raw mut result,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
        }
        match result.type_ {
            private_member_type::kPrivateField => {
                let symbol = internal_Cast_T_SourceLocation_520_d4b93::<Object, Symbol>(
                    result.brand_or_field_symbol,
                    SourceLocation::CurrentIfDebug(),
                );
                return MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Object::SetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
                    DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(symbol),
                    value,
                    store_origin::kMaybeKeyed,
                    v8_Nothing_135_f3b17(),
                ));
            }
            private_member_type::kPrivateMethod => {
                let isolate_2 = isolate;
                Isolate::Throw(
                    isolate_2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_DirectHandle_String_(
                            Isolate::factory(isolate_2),
                            message_template::kInvalidPrivateMethodWrite,
                            desc,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
            }
            private_member_type::kPrivateAccessor => {
                // The accessors are collected from the contexts, so there is no need to
                // perform brand checks.
                let pair = internal_Cast_T_SourceLocation_520_d4b93::<Object, AccessorPair>(
                    result.value,
                    SourceLocation::CurrentIfDebug(),
                );
                if IsNull(AccessorPair::setter(pair.internal_op_arrow_const_e867b().op_arrow())) {
                    let isolate_3 = isolate;
                    Isolate::Throw(
                        isolate_3,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewError_DirectHandle_String_(
                                Isolate::factory(isolate_3),
                                message_template::kInvalidPrivateSetterAccess,
                                desc,
                            )
                            .internal_op_deref_const_a21ff()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                }
                let mut args: [DirectHandle<Object>; 1] = [value];
                let setter = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                        AccessorPair::setter(pair.internal_op_arrow_const_e867b().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
                    isolate,
                    DirectHandle::<Object>::new_T_669::<JSFunction>(setter),
                    DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver),
                    base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn Runtime_HasPrivateMember(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_HasPrivateMember(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasPrivateMember(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    let receiver = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let desc = args.at::<String_>(1);
    if IsJSReceiver(receiver.internal_op_deref_const_1a7e3()) {
        let mut result = DirectHandle::<Object>::new();
        let isolate_2 = isolate;
        if !Runtime::HasPrivateMember(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(receiver, SourceLocation::CurrentIfDebug()),
            DirectHandle::<String_>::internal_new_T_674_f08ef(desc),
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        return result.internal_op_deref_const_1a7e3();
    }
    let isolate_3 = isolate;
    Isolate::Throw(
        isolate_3,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb::<String_>(
                Isolate::factory(isolate_3),
                message_template::kInvalidInOperatorUse,
                desc,
                receiver,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_GetPrivateMember(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GetPrivateMember(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetPrivateMember(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    let receiver = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let desc = args.at::<String_>(1);
    if IsJSReceiver(receiver.internal_op_deref_const_1a7e3()) {
        let mut result = DirectHandle::<Object>::new();
        let isolate_2 = isolate;
        if !Runtime::GetPrivateMember(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(receiver, SourceLocation::CurrentIfDebug()),
            DirectHandle::<String_>::internal_new_T_674_f08ef(desc),
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        return result.internal_op_deref_const_1a7e3();
    }
    let isolate_3 = isolate;
    Isolate::Throw(
        isolate_3,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb::<String_>(
                Isolate::factory(isolate_3),
                message_template::kNonObjectPrivateNameAccess,
                desc,
                receiver,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_SetPrivateMember(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SetPrivateMember(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPrivateMember(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    let receiver = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let desc = args.at::<String_>(1);
    if IsJSReceiver(receiver.internal_op_deref_const_1a7e3()) {
        let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let mut result = DirectHandle::<Object>::new();
        let isolate_2 = isolate;
        if !Runtime::SetPrivateMember(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(receiver, SourceLocation::CurrentIfDebug()),
            DirectHandle::<String_>::internal_new_T_674_f08ef(desc),
            value,
        )
        .internal_To_T_const_289_0bbc7(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        return result.internal_op_deref_const_1a7e3();
    }
    let isolate_3 = isolate;
    Isolate::Throw(
        isolate_3,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_DirectHandle_Object_1094_a4ddb::<String_>(
                Isolate::factory(isolate_3),
                message_template::kNonObjectPrivateNameAccess,
                desc,
                receiver,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_LoadPrivateSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadPrivateSetter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadPrivateSetter(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(args.at::<AccessorPair>(0));
    AccessorPair::setter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow())
}

pub unsafe fn Runtime_LoadPrivateGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_LoadPrivateGetter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadPrivateGetter(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(args.at::<AccessorPair>(0));
    AccessorPair::getter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow())
}

pub unsafe fn Runtime_CreatePrivateAccessors(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreatePrivateAccessors(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreatePrivateAccessors(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewAccessorPair_f605e(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    AccessorPair::SetComponents(
        pair.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        args.op_index(0),
        args.op_index(1),
    );
    Tagged_Object::new_TaggedImpl_1_usize(pair.internal_op_deref_const_6bcd5().base.base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableAllocate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableAllocate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableAllocate(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let at_least_space_for = args.smi_value_at(0);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewSwissNameDictionary_u32_AllocationType_adb88(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            at_least_space_for as u32,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableAdd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableAdd(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableAdd(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = DirectHandle::<SwissNameDictionary>::internal_new_T_674_f08ef(args.at::<SwissNameDictionary>(0));
    let key = DirectHandle::<Name>::internal_new_T_674_f08ef(args.at::<Name>(1));
    let value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let details =
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(args.op_index(3), SourceLocation::CurrentIfDebug()));
    Tagged_Object::new_TaggedImpl_1_usize(
        SwissNameDictionary::Add_Isolate_DirectHandle(
            isolate,
            table,
            key,
            value,
            details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .internal_op_deref_const_6bcd5()
        .base
        .base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableFindEntry(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableFindEntry(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableFindEntry(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SwissNameDictionary>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let key = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
        args.op_index(1),
        SourceLocation::CurrentIfDebug(),
    );
    let index = SwissNameDictionary::FindEntry_Isolate(
        table.op_arrow(),
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(key.base.base),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(if index.is_found() { index.as_int() } else { SwissNameDictionary::kNotFoundSentinel }).base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableUpdate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableUpdate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableUpdate(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SwissNameDictionary>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    let value = args.op_index(2);
    SwissNameDictionary::ValueAtPut_InternalIndex(table.op_arrow(), index, value);
    let details =
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(args.op_index(3), SourceLocation::CurrentIfDebug()));
    SwissNameDictionary::DetailsAtPut_InternalIndex(table.op_arrow(), index, details);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableDelete(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableDelete(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableDelete(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = DirectHandle::<SwissNameDictionary>::internal_new_T_674_f08ef(args.at::<SwissNameDictionary>(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    Tagged_Object::new_TaggedImpl_1_usize(
        SwissNameDictionary::DeleteEntry_DirectHandle(isolate, table, index).internal_op_deref_const_6bcd5().base.base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableEquals(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableEquals(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableEquals(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SwissNameDictionary>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let other = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SwissNameDictionary>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(SwissNameDictionary::EqualsForTesting(table.op_arrow(), other) as i32).base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableElementsCount(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableElementsCount(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableElementsCount(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SwissNameDictionary>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(SwissNameDictionary::NumberOfElements(table.op_arrow()) as i32).base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableKeyAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableKeyAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableKeyAt(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SwissNameDictionary>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    SwissNameDictionary::KeyAt_InternalIndex(table.op_arrow(), index)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableValueAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableValueAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableValueAt(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SwissNameDictionary>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    SwissNameDictionary::ValueAt(table.op_arrow(), index)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn Runtime_SwissTableDetailsAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableDetailsAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableDetailsAt(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<SwissNameDictionary>(
        args.op_index(0),
        SourceLocation::CurrentIfDebug(),
    );
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    let d = SwissNameDictionary::DetailsAt_InternalIndex(table.op_arrow(), index);
    Tagged_Object::new_TaggedImpl_1_usize(d.AsSmi().base)
}

pub unsafe fn Runtime_IterableToListWithInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IterableToListWithInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IterableToListWithInterceptor(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let interceptor = DirectHandle::<InterceptorInfo>::internal_new_T_Isolate_ptr_439a9(
        JSInterceptorMap::indexed_interceptor(
            internal_Cast_T_SourceLocation_520_d1ea1::<Map, JSInterceptorMap>(
                HeapObject::map(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ),
        isolate,
    );
    rt::local!(arguments, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(arguments, isolate, holder.internal_op_deref_const_6bcd5());
    let _arguments = rt::guard(arguments);
    let result = PropertyCallbackArguments::CallIndexedIterableToList(arguments, isolate, interceptor);
    // An exception was thrown in the interceptor. Propagate.
    let isolate_2 = isolate;
    if Isolate::has_exception(isolate_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    rt::check!(IsJSArray(result.internal_op_deref_const_8c205().base), V8_Fatal, c"IsJSArray(*result)");
    // TODO(ishell): array with dictionary elements is likely too big to be
    // handled by spread operator anyway.
    rt::check!(
        JSObject::HasFastElements(
            internal_Cast_T_SourceLocation_520_cef79::<JSAny, JSArray>(result, SourceLocation::CurrentIfDebug())
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow() as *const JSObject
        ),
        V8_Fatal,
        c"Cast<JSArray>(result)->HasFastElements()"
    );
    result.internal_op_deref_const_8c205().base
}

pub unsafe fn Runtime_CheckFastIterableToListPrototype(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CheckFastIterableToListPrototype(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckFastIterableToListPrototype(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(args.at::<JSObject>(0));
    let map = DirectHandle::<JSInterceptorMap>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_d1ea1::<Map, JSInterceptorMap>(
            HeapObject::map(holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // The interceptor's prototype must be JSObject with
    // [Symbol.iterator] data property and "length" property accessor.
    if !IsJSObject_Tagged_HeapObject(
        Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Map).base,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    let prototype = DirectHandle::<JSObject>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
            Map::prototype(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Map),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // Switch prototype to fast mode in order to ensure that constness tracking
    // will invalidate the prototype's validity cell in case of modification.
    JSObject::MakePrototypesFast(DirectHandle::<Object>::new_T_669::<JSObject>(prototype), kStartAtReceiver, isolate);
    // 1. Check if the prototype has expected [Symbol.iterator] property (kData
    // and kConst).
    {
        let iterator_symbol = DirectHandle::<Name>::internal_new_T_674_84c5b::<Symbol>(
            FactoryBase::<Factory>::internal_iterator_symbol_b0d00(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        rt::local!(it_iterator, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            it_iterator,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(prototype),
            iterator_symbol,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        if LookupIterator::state(it_iterator) != LookupIterator::DATA
            || LookupIterator::constness(it_iterator) != property_constness::kConst
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        let iterator_val = DirectHandle::<Object>::internal_new_T_674_f08ef(LookupIterator::GetDataValue(
            it_iterator,
            StrongAlias::<AllowAllocationTag, bool>::base_new_T_68e01(true),
        ));
        if !IsJSFunction(iterator_val.internal_op_deref_const_1a7e3()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        let iterator_func = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
            iterator_val,
            SourceLocation::CurrentIfDebug(),
        );
        if Code::builtin_id(
            JSFunction::code(
                iterator_func.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            )
            .op_arrow(),
        ) != builtin::ArrayPrototypeValues
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
    }
    // 2. Check if the prototype has expected "length" property accessor.
    let length_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_length_string_e82f3(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
    );
    let length_getter_template: DirectHandle<FunctionTemplateInfo> = {
        rt::local!(it_length, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            it_length,
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSObject>(prototype),
            DirectHandle::<Name>::new_T_669::<String_>(length_string),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        if LookupIterator::state(it_length) != LookupIterator::ACCESSOR {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        let length_acc = LookupIterator::GetAccessors(it_length);
        if !IsAccessorPair(length_acc.internal_op_deref_const_1a7e3()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        let length_pair = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
            length_acc,
            SourceLocation::CurrentIfDebug(),
        );
        // Try to get getter's FunctionTemplateInfo assuming it's a lazy accessor
        // pair.
        if IsFunctionTemplateInfo(AccessorPair::getter(
            length_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FunctionTemplateInfo>(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<FunctionTemplateInfo>(
                    AccessorPair::getter(length_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            )
        } else if IsJSFunction(AccessorPair::getter(length_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
        {
            let length_getter = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
                AccessorPair::getter(length_pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(length_getter.op_arrow()).op_arrow()) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
                );
            }
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FunctionTemplateInfo>(
                SharedFunctionInfo::api_func_data(JSFunction::shared(length_getter.op_arrow()).op_arrow()),
                isolate,
            )
        } else {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
    };
    // 3. Find the expected length getter from the interface's prototype's
    // template and check that it matches the length_getter_template.
    let constructor = DirectHandle::<JSFunction>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSFunction>(
            Map::GetConstructor(map.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Map),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let constructor_info = DirectHandle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_439a9(
        SharedFunctionInfo::api_func_data(
            JSFunction::shared(constructor.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ),
        isolate,
    );
    let proto_template_obj = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            FunctionTemplateInfo::GetPrototypeTemplate(
                constructor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .base
            .base,
        ),
        isolate,
    );
    let proto_template = internal_Cast_T_SourceLocation_520_cef79::<Object, ObjectTemplateInfo>(
        proto_template_obj,
        SourceLocation::CurrentIfDebug(),
    );
    let mut found_matching_length_getter = false;
    let properties = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<ArrayList, Undefined>, ArrayList>(
        TemplateInfoWithProperties::property_list(
            proto_template.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TemplateInfoWithProperties
        ),
        SourceLocation::CurrentIfDebug(),
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::AddDataProperty()/AddAccessorProperty() for details.
    let properties_length = ArrayList::length(properties.op_arrow());
    let mut i: i32 = 0;
    while i < properties_length {
        let name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
            TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                properties.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                i as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        i = i.wrapping_add(1);
        let intrinsic_marker_or_details = TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
            properties.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
            i as u32,
        );
        i = i.wrapping_add(1);
        if IsSmi_Tagged_Object(intrinsic_marker_or_details) {
            let details = PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
                intrinsic_marker_or_details,
                SourceLocation::CurrentIfDebug(),
            ));
            if details.kind() == property_kind::kData {
                // This is a data property.
                i = i.wrapping_add(1); // skip value
            } else {
                // This is an accessor property.
                let getter = TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    properties.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                );
                i = i.wrapping_add(1);
                i = i.wrapping_add(1); // skip setter
                if name.base.base.op_eq::<1>(length_string.internal_op_deref_const_6bcd5().base.base) {
                    // Found "length" property, check if the getter template matches.
                    if getter.base.op_eq::<1>(length_getter_template.internal_op_deref_const_6bcd5().base.base) {
                        found_matching_length_getter = true;
                    }
                    break;
                }
            }
        } else {
            // This is an intrinsic data property.
            i = i.wrapping_add(2); // skip property details and property value
        }
    }
    if !found_matching_length_getter {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    // Fast path is still applicable, update validity cell.
    let proto_map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(prototype.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    let new_cell = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, Cell>>(
        Map::GetOrCreatePrototypeChainValidityCell(
            proto_map,
            isolate,
            std::ptr::null_mut::<DirectHandle<PrototypeInfo>>(),
        ),
    );
    rt::check!(IsCell(new_cell.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsCell(*new_cell)");
    JSInterceptorMap::set_fast_case_validity_cell(
        map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(
            new_cell.internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        ),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base)
}
