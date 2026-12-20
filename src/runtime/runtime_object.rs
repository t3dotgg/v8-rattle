// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-object.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::{
    Just_ShouldThrow_148, Just_bool_148, Maybe_ShouldThrow, Maybe_bool, Nothing_ShouldThrow, Nothing_bool, kNullMaybe,
};
use crate::include::v8_source_location::SourceLocation;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::vector::{
    Vector_DirectHandle_Object, Vector_const_DirectHandle_Object,
    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69,
};
use crate::src::common::globals::{
    IsPrivateMethodOrAccessorVariableMode, IsStaticFlag, LanguageMode, StoreOrigin, allocation_type,
    define_keyed_own_property_in_literal_flag, ic_check_type, inline_cache_state, is_static_flag, kAcquireLoad,
    kDontThrow, kEnumerationOrder, kPropertyAdditionOrder, kStartAtReceiver, kThrowOnError, new_js_object_type,
    store_origin, variable_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::base::flags::{
    DefineKeyedOwnPropertyInLiteralFlags, base_op_and_DefineKeyedOwnPropertyInLiteralFlags_ref_Define_c341b,
};
use crate::src::copies::base::logging::CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref;
use crate::src::copies::lib::__vector::vector::vector_PrivateMember;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::{ErrorUtils, MessageLocation};
use crate::src::handles::handles::{
    DirectHandleVector_Object, DirectHandle_AccessorPair, DirectHandle_AllocationSite, DirectHandle_Context,
    DirectHandle_FixedArray, DirectHandle_FixedArrayBase, DirectHandle_FunctionTemplateInfo,
    DirectHandle_InterceptorInfo, DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSInterceptorMap,
    DirectHandle_JSObject, DirectHandle_JSPrototype, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name,
    DirectHandle_NameDictionary, DirectHandle_Number, DirectHandle_Object, DirectHandle_PrototypeInfo,
    DirectHandle_ScopeInfo, DirectHandle_SharedFunctionInfo, DirectHandle_String_, DirectHandle_SwissNameDictionary,
    DirectHandle_Symbol, HandleScope, Handle_AllocationSite, Handle_JSFunction, Handle_JSObject, Handle_Map,
    Handle_Object, Handle_Symbol, direct_handle_Context, direct_handle_FunctionTemplateInfo, direct_handle_Map,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSAny, MaybeDirectHandle_Object, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_0593, Cast_8bd2, Cast_9186, Cast_AccessorPair_Object_DirectHandle, Cast_AccessorPair_Object_Handle,
    Cast_ArrayList_607a, Cast_Cell_Object_Tagged, Cast_Context_Object_Tagged, Cast_FeedbackVector_HeapObject_Handle,
    Cast_HeapObject_Object_Tagged, Cast_JSArray_JSAny_DirectHandle, Cast_JSFunction_JSReceiver_Tagged,
    Cast_JSFunction_Object_DirectHandle, Cast_JSFunction_Object_Tagged, Cast_JSGlobalObject_JSObject_Tagged,
    Cast_JSInterceptorMap_Map_Tagged, Cast_JSObject_JSAny_DirectHandle, Cast_JSObject_JSPrototype_Tagged,
    Cast_JSObject_Object_DirectHandle, Cast_JSReceiver_335f, Cast_JSReceiver_JSAny_DirectHandle,
    Cast_JSReceiver_Object_DirectHandle, Cast_Name_Object_DirectHandle, Cast_Name_Object_Handle,
    Cast_Name_Object_Tagged, Cast_Smi_Object_Tagged, Cast_String__JSAny_DirectHandle, Cast_String__JSAny_Tagged,
    Cast_String__Object_Tagged, Cast_String__String__Tagged, Cast_String__c240, Cast_Symbol_Object_Handle,
    Cast_Symbol_Object_Tagged, TryCast_JSPrototype_Object_DirectHandle,
};
use crate::src::objects::code::Code;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::{
    BaseNameDictionary_NameDictionary_b017, Dictionary_NameDictionary_67b6, GlobalDictionary, NameDictionary,
};
use crate::src::objects::elements_kind::{
    HOLEY_ELEMENTS, IsDoubleElementsKind, IsFastPackedElementsKind, IsHoleyElementsKind, PACKED_ELEMENTS,
    TERMINAL_FAST_ELEMENTS_KIND,
};
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::{
    ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject, TaggedArrayBase_FixedArray_Object,
};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable_GlobalDictionary_a754, HashTable_NameDictionary_bcd9};
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorPair, IsCell, IsFunctionTemplateInfo, IsJSArray, IsJSFunction,
    IsJSFunction_Tagged_HeapObject, IsJSGlobalObject, IsJSGlobalObject_Tagged_HeapObject,
    IsJSGlobalProxy_Tagged_HeapObject, IsJSObject, IsJSObject_Tagged_HeapObject, IsJSReceiver, IsName,
    IsSharedFunctionInfo, IsString, IsSymbol,
};
use crate::src::objects::internal_index::InternalIndex;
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
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged_3308, Tagged_Name, Tagged_Object};
use crate::src::objects::templates::{FunctionTemplateInfo, TemplateInfoWithProperties};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl Runtime {
    pub unsafe fn GetObjectProperty(
        isolate: *mut Isolate,
        lookup_start_object: DirectHandle_JSAny,
        key: DirectHandle_Object,
        mut receiver: DirectHandle_JSAny,
        is_found: *mut bool,
    ) -> MaybeDirectHandle_Object {
        if receiver.is_null() {
            receiver = lookup_start_object;
        }
        if IsNullOrUndefined(lookup_start_object.op_deref().base) {
            ErrorUtils::ThrowLoadFromNullOrUndefined(
                isolate,
                DirectHandle_Object::new_JSAny_DirectHandle_JSAny(lookup_start_object),
                MaybeDirectHandle_Object::new_Object_DirectHandle_Object(key),
            );
            return MaybeDirectHandle_Object::new();
        }
        let mut success: bool = false;
        let mut lookup_key = rt::room!(PropertyKey);
        PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
        if !success {
            return MaybeDirectHandle_Object::new();
        }
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            &raw mut it,
            isolate,
            receiver,
            lookup_key,
            lookup_start_object,
            LookupIterator::DEFAULT,
        );
        let result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Object::GetProperty(&raw mut it, false));
        if result.is_null() {
            return result;
        }
        if !is_found.is_null() {
            *is_found = LookupIterator::state(&raw const it) as i32
                != LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND as i32
                && LookupIterator::state(&raw const it) as i32 != LookupIterator::NOT_FOUND as i32;
        }
        result
    }

    pub unsafe fn HasProperty(
        isolate: *mut Isolate,
        object: DirectHandle_Object,
        key: DirectHandle_Object,
    ) -> MaybeDirectHandle_Object {
        // Check that {object} is actually a receiver.
        if !IsJSReceiver(object.op_deref()) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_f36f(
                        Isolate::factory(isolate__),
                        message_template::kInvalidInOperatorUse,
                        key,
                        object,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        let receiver = Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
        // Convert the {key} to a name.
        let mut name = DirectHandle_Name::new();
        if !Object::ToName_DirectHandle(isolate, key).To_Name(&raw mut name) {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        // Lookup the {name} on {receiver}.
        let maybe = JSReceiver::HasProperty_Isolate_ptr(isolate, receiver, name);
        if maybe.IsNothing() {
            return MaybeDirectHandle_Object::new();
        }
        MaybeDirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Maybe_bool::FromJust_const(&raw const maybe),
        ))
    }

    pub unsafe fn DeleteObjectProperty(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        key: DirectHandle_Object,
        language_mode: LanguageMode,
    ) -> Maybe_bool {
        let mut success: bool = false;
        let mut lookup_key = rt::room!(PropertyKey);
        PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
        if !success {
            return Nothing_bool();
        }
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            lookup_key,
            LookupIterator::OWN,
        );
        JSReceiver::DeleteProperty(&raw mut it, language_mode)
    }
}

pub unsafe fn Runtime_ObjectKeys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectKeys(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectKeys(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // Collect the own keys for the {receiver}.
    let mut keys = DirectHandle_FixedArray::new();
    let isolate___2 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        ENUMERABLE_STRINGS,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(keys.op_deref().base.base)
}

pub unsafe fn Runtime_ObjectGetOwnPropertyNames(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectGetOwnPropertyNames(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectGetOwnPropertyNames(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // Collect the own keys for the {receiver}.
    // TODO(v8:9401): We should extend the fast path of KeyAccumulator::GetKeys to
    // also use fast path even when filter = SKIP_SYMBOLS.
    let mut keys = DirectHandle_FixedArray::new();
    let isolate___2 = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        SKIP_SYMBOLS,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(keys.op_deref().base.base)
}

pub unsafe fn Runtime_ObjectGetOwnPropertyNamesTryFast(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectGetOwnPropertyNamesTryFast(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectGetOwnPropertyNamesTryFast(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject),
        isolate,
    );
    let nod = Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
    let mut keys = DirectHandle_FixedArray::new();
    if nod != 0 && Map::NumberOfEnumerableProperties(map.op_arrow().op_arrow().op_arrow()) == nod {
        let isolate___2 = isolate;
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            receiver,
            key_collection_mode::kOwnOnly,
            ENUMERABLE_STRINGS,
            get_keys_conversion::kConvertToString,
            false,
            false,
        )
        .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    } else {
        let isolate___3 = isolate;
        if !KeyAccumulator::GetKeys_Isolate_ptr(
            isolate,
            receiver,
            key_collection_mode::kOwnOnly,
            SKIP_SYMBOLS,
            get_keys_conversion::kConvertToString,
            false,
            false,
        )
        .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
    }
    Tagged_Object::new_TaggedImpl_1_usize(keys.op_deref().base.base)
}

pub unsafe fn Runtime_ObjectHasOwnProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectHasOwnProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectHasOwnProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let property = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    // TODO(ishell): To improve performance, consider performing the to-string
    // conversion of {property} before calling into the runtime.
    let mut success = false;
    let mut key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut key, isolate, property, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    if IsJSReceiver(object.op_deref().base) {
        let receiver = Cast_JSReceiver_JSAny_DirectHandle(object, SourceLocation::CurrentIfDebug());
        let mut maybe = Maybe_bool::new();
        if key.is_element() {
            maybe = JSReceiver::HasOwnProperty(isolate, receiver, key.index());
        } else {
            maybe = JSReceiver::HasOwnProperty_DirectHandle_Name(isolate, receiver, key.name());
        }
        if maybe.IsNothing() {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate)
                .boolean_value(Maybe_bool::FromJust_const(&raw const maybe))
                .base
                .base
                .base,
        );
    } else if IsString(object.op_deref().base) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate)
                .boolean_value(if key.is_element() {
                    key.index()
                        < String_::length(
                            Cast_String__JSAny_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                        ) as usize
                } else {
                    Name::Equals(
                        key.name().op_arrow().op_arrow().op_arrow(),
                        Tagged_Name::new_ReadOnly_InternalizedString(
                            ReadOnlyRoots::new_Isolate_ptr(isolate).length_string(),
                        ),
                    )
                })
                .base
                .base
                .base,
        );
    } else if IsNullOrUndefined(object.op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kUndefinedOrNullToObject)
                    .op_deref()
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasOwnConstDataProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasOwnConstDataProperty(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let property = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let mut success = false;
    let mut key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut key, isolate, property, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if IsJSObject(object.op_deref()) {
        let js_obj = Cast_JSObject_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            &raw mut it,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(js_obj),
            key,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(js_obj),
            LookupIterator::OWN,
        );
        match LookupIterator::state(&raw const it) {
            LookupIterator::NOT_FOUND => {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(false).base.base.base,
                );
            }
            LookupIterator::DATA => {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate)
                        .boolean_value(LookupIterator::constness(&raw const it) == property_constness::kConst)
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsDictPropertyConstTrackingEnabled(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsDictPropertyConstTrackingEnabled(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(false).base.base.base)
}

pub unsafe fn Runtime_AddDictionaryProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AddDictionaryProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddDictionaryProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 1));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let property_details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyConstne(
        property_kind::kData,
        NONE,
        PropertyDetails::kConstIfDictConstnessTracking,
        0,
    );
    let mut dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(
        JSReceiver::property_dictionary(receiver.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
        isolate,
    );
    let isolate__ = isolate;
    if !BaseNameDictionary_NameDictionary_b017::Add_DirectHandle(
        isolate,
        dictionary,
        name,
        value,
        property_details,
        std::ptr::null_mut::<InternalIndex>(),
    )
    .To_NameDictionary(&raw mut dictionary)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    if Name::IsInteresting(name.op_arrow().op_arrow().op_arrow(), isolate) {
        NameDictionary::set_may_have_interesting_properties(dictionary.op_arrow().op_arrow().op_arrow(), true);
    }
    JSReceiver::SetProperties(
        receiver.op_arrow().op_arrow().op_arrow() as *mut JSReceiver,
        Tagged_3308::new_NameDictionary(dictionary.op_deref()),
    );
    value.op_deref()
}

pub unsafe fn Runtime_AddPrivateBrand(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AddPrivateBrand(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AddPrivateBrand(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let brand = DirectHandle_Symbol::new_Symbol(RuntimeArguments::at_Symbol(&raw const args, 1));
    let mut context = DirectHandle_Context::new_Context(RuntimeArguments::at_Context(&raw const args, 2));
    let mut depth = RuntimeArguments::smi_value_at(&raw const args, 3);
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        DirectHandle_Name::new_Symbol_DirectHandle_Symbol(brand),
        LookupIterator::OWN,
    );
    if JSReceiver::CheckPrivateNameStore(&raw mut it, true).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let attributes = (DONT_ENUM as i32 | DONT_DELETE as i32 | READ_ONLY as i32) as PropertyAttributes;
    while depth > 0 {
        context = direct_handle_Context(
            Cast_Context_Object_Tagged(
                Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), Context::PREVIOUS_INDEX as i32),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        depth = depth.wrapping_sub(1);
    }
    let added_brand = Object::AddDataProperty(
        &raw mut it,
        DirectHandle_Object::new_Context(context),
        attributes,
        Just_ShouldThrow_148(kThrowOnError),
        store_origin::kMaybeKeyed,
        enforce_define_semantics::kSet,
    );
    if added_brand.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(receiver.op_deref().base.base)
}

pub unsafe fn Runtime_ObjectCreate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectCreate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectCreate(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_prototype = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let properties = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let mut obj = DirectHandle_JSObject::new();
    // 1. If Type(O) is neither Object nor Null, throw a TypeError exception.
    let mut prototype = DirectHandle_JSPrototype::new();
    if !TryCast_JSPrototype_Object_DirectHandle(maybe_prototype, &raw mut prototype) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_DirectHandle_Object(
                    Isolate::factory(isolate__),
                    message_template::kProtoObjectOrNull,
                    maybe_prototype,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let isolate___2 = isolate;
    if !JSObject::ObjectCreate(isolate, prototype).To_JSObject(&raw mut obj) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 3. If Properties is not undefined, then
    if !IsUndefined(properties.op_deref()) {
        let mut result__ = DirectHandle_Object::new();
        let isolate___3 = isolate;
        if !JSReceiver::DefineProperties(
            isolate,
            DirectHandle_Object::new_JSObject_DirectHandle_JSObject(obj),
            properties,
        )
        .To_Object(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        return result__.op_deref();
    }
    // 4. Return obj.
    Tagged_Object::new_TaggedImpl_1_usize(obj.op_deref().base.base)
}

impl Runtime {
    pub unsafe fn SetObjectProperty_MaybeDirectHandle_JSAny(
        isolate: *mut Isolate,
        lookup_start_obj: DirectHandle_JSAny,
        key: DirectHandle_Object,
        value: DirectHandle_Object,
        maybe_receiver: MaybeDirectHandle_JSAny,
        store_origin: StoreOrigin,
        should_throw: Maybe_ShouldThrow,
    ) -> MaybeDirectHandle_Object {
        let mut receiver = DirectHandle_JSAny::new();
        if !maybe_receiver.ToHandle_JSAny(&raw mut receiver) {
            receiver = lookup_start_obj;
        }
        if IsNullOrUndefined(lookup_start_obj.op_deref().base) {
            let maybe_property = Object::NoSideEffectsToMaybeString(isolate, key);
            let mut property_name = DirectHandle_String_::new();
            if maybe_property.ToHandle_String_(&raw mut property_name) {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_9c42(
                            Isolate::factory(isolate__),
                            message_template::kNonObjectPropertyStoreWithProperty,
                            lookup_start_obj,
                            property_name,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            } else {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_JSAny(
                            Isolate::factory(isolate___2),
                            message_template::kNonObjectPropertyStore,
                            lookup_start_obj,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        }
        // Check if the given key is an array index.
        let mut success: bool = false;
        let mut lookup_key = rt::room!(PropertyKey);
        PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
        if !success {
            return MaybeDirectHandle_Object::new();
        }
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
            &raw mut it,
            isolate,
            receiver,
            lookup_key,
            lookup_start_obj,
            LookupIterator::DEFAULT,
        );
        if IsSymbol(key.op_deref())
            && Symbol::is_any_private_name(
                Cast_Symbol_Object_Tagged(key.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        {
            let can_store = JSReceiver::CheckPrivateNameStore(&raw mut it, false);
            if can_store.IsEmpty() {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if !Maybe_bool::FromJust_const(&raw const can_store) {
                return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
        }
        if Object::SetProperty(&raw mut it, value, store_origin, should_throw).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }

    pub unsafe fn SetObjectProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSAny,
        key: DirectHandle_Object,
        value: DirectHandle_Object,
        store_origin: StoreOrigin,
        should_throw: Maybe_ShouldThrow,
    ) -> MaybeDirectHandle_Object {
        Self::SetObjectProperty_MaybeDirectHandle_JSAny(
            isolate,
            object,
            key,
            value,
            MaybeDirectHandle_JSAny::new_JSAny_DirectHandle_JSAny(object),
            store_origin,
            should_throw,
        )
    }

    pub unsafe fn DefineObjectOwnProperty(
        isolate: *mut Isolate,
        object: DirectHandle_JSAny,
        key: DirectHandle_Object,
        value: DirectHandle_Object,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle_Object {
        if IsNullOrUndefined(object.op_deref().base) {
            let maybe_property = Object::NoSideEffectsToMaybeString(isolate, key);
            let mut property_name = DirectHandle_String_::new();
            if maybe_property.ToHandle_String_(&raw mut property_name) {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_9c42(
                            Isolate::factory(isolate__),
                            message_template::kNonObjectPropertyStoreWithProperty,
                            object,
                            property_name,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            } else {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_DirectHandle_JSAny(
                            Isolate::factory(isolate___2),
                            message_template::kNonObjectPropertyStore,
                            object,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        }
        // Check if the given key is an array index.
        let mut success: bool = false;
        let mut lookup_key = rt::room!(PropertyKey);
        PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
        if !success {
            return MaybeDirectHandle_Object::new();
        }
        if IsSymbol(key.op_deref())
            && Symbol::is_any_private_name(
                Cast_Symbol_Object_Tagged(key.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            )
        {
            let mut it = rt::room!(LookupIterator);
            LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
                &raw mut it,
                isolate,
                object,
                lookup_key,
                LookupIterator::OWN,
            );
            let can_store = JSReceiver::CheckPrivateNameStore(&raw mut it, true);
            if can_store.IsEmpty() {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            if !Maybe_bool::FromJust_const(&raw const can_store) {
                return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                ));
            }
            if JSReceiver::AddPrivateField(&raw mut it, value, Nothing_ShouldThrow()).IsEmpty() {
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
        } else if JSReceiver::CreateDataProperty(isolate, object, lookup_key, value, Nothing_ShouldThrow()).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(value)
    }
}

pub unsafe fn Runtime_InternalSetPrototype(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_InternalSetPrototype(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_InternalSetPrototype(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let prototype = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    if JSReceiver::SetPrototype(isolate, obj, prototype, false, kThrowOnError).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(obj.op_deref().base.base)
}

pub unsafe fn Runtime_OptimizeObjectForAddingMultipleProperties(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_OptimizeObjectForAddingMultipleProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_OptimizeObjectForAddingMultipleProperties(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let properties = RuntimeArguments::smi_value_at(&raw const args, 1);
    // Conservative upper limit to prevent fuzz tests from going OOM.
    if properties > 100000 {
        return Isolate::ThrowIllegalOperation(isolate);
    }
    if JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver)
        && !IsJSGlobalProxy_Tagged_HeapObject(object.op_deref().base)
    {
        JSObject::NormalizeProperties(
            isolate,
            object,
            KEEP_INOBJECT_PROPERTIES,
            properties,
            c"OptimizeForAdding".as_ptr(),
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(object.op_deref().base.base)
}

pub unsafe fn Runtime_ObjectValues(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectValues(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectValues(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let mut values = DirectHandle_FixedArray::new();
    let isolate__ = isolate;
    if !JSReceiver::GetOwnValues(isolate, receiver, ENUMERABLE_STRINGS, true).To_FixedArray(&raw mut values) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(values),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ObjectValuesSkipFastPath(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectValuesSkipFastPath(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectValuesSkipFastPath(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let mut value = DirectHandle_FixedArray::new();
    let isolate__ = isolate;
    if !JSReceiver::GetOwnValues(isolate, receiver, ENUMERABLE_STRINGS, false).To_FixedArray(&raw mut value) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(value),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ObjectEntries(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectEntries(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectEntries(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let mut entries = DirectHandle_FixedArray::new();
    let isolate__ = isolate;
    if !JSReceiver::GetOwnEntries(isolate, receiver, ENUMERABLE_STRINGS, true).To_FixedArray(&raw mut entries) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(entries),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ObjectEntriesSkipFastPath(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectEntriesSkipFastPath(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectEntriesSkipFastPath(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let mut entries = DirectHandle_FixedArray::new();
    let isolate__ = isolate;
    if !JSReceiver::GetOwnEntries(isolate, receiver, ENUMERABLE_STRINGS, false).To_FixedArray(&raw mut entries) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(entries),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ObjectIsExtensible(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ObjectIsExtensible(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ObjectIsExtensible(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let result: Maybe_bool = if IsJSReceiver(object.op_deref()) {
        JSReceiver::IsExtensible(isolate, Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()))
    } else {
        Just_bool_148(false)
    };
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverPreventExtensionsThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverPreventExtensionsThrow(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    if JSReceiver::PreventExtensions(
        isolate,
        Cast_JSReceiver_335f(object, SourceLocation::CurrentIfDebug()),
        kThrowOnError,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(object.op_deref().base.base)
}

pub unsafe fn Runtime_JSReceiverPreventExtensionsDontThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverPreventExtensionsDontThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverPreventExtensionsDontThrow(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let result = JSReceiver::PreventExtensions(
        isolate,
        Cast_JSReceiver_335f(object, SourceLocation::CurrentIfDebug()),
        kDontThrow,
    );
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Maybe_bool::FromJust_const(&raw const result),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_JSReceiverGetPrototypeOf(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverGetPrototypeOf(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverGetPrototypeOf(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let mut result__ = DirectHandle_JSPrototype::new();
    let isolate__ = isolate;
    if !JSReceiver::GetPrototype(isolate, receiver).To_JSPrototype(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_JSReceiverSetPrototypeOfThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverSetPrototypeOfThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverSetPrototypeOfThrow(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let proto = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    if JSReceiver::SetPrototype(isolate, object, proto, true, kThrowOnError).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(object.op_deref().base.base)
}

pub unsafe fn Runtime_JSReceiverSetPrototypeOfDontThrow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_JSReceiverSetPrototypeOfDontThrow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_JSReceiverSetPrototypeOfDontThrow(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let proto = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let result = JSReceiver::SetPrototype(isolate, object, proto, true, kDontThrow);
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Maybe_bool::FromJust_const(&raw const result),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_GetProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lookup_start_obj = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let mut key_obj = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let mut receiver_obj = lookup_start_obj;
    if args.length() == 3 {
        receiver_obj = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 2));
    }
    // Convert string-index keys to their number variant to avoid internalization
    // below; and speed up subsequent conversion to index.
    let mut index: u32 = 0;
    if IsString(key_obj.op_deref())
        && String_::AsArrayIndex(
            Cast_String__Object_Tagged(key_obj.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            &raw mut index,
        )
    {
        key_obj = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            index,
        ));
    }
    if IsJSObject(lookup_start_obj.op_deref().base) {
        let lookup_start_object = Cast_JSObject_JSAny_DirectHandle(lookup_start_obj, SourceLocation::CurrentIfDebug());
        if IsName(key_obj.op_deref())
            && (!IsSpecialReceiverMap(HeapObject::map(
                &raw const (*lookup_start_object.op_arrow().op_arrow().op_arrow()).base.base,
            )) || (IsJSGlobalObject(lookup_start_obj.op_deref().base)
                && !Map::has_named_interceptor(
                    HeapObject::map(&raw const (*lookup_start_object.op_arrow().op_arrow().op_arrow()).base.base)
                        .op_arrow(),
                )))
        {
            let mut key = Cast_Name_Object_DirectHandle(key_obj, SourceLocation::CurrentIfDebug());
            key = Factory::InternalizeName_Name_DirectHandle_Name(Isolate::factory(isolate), key);
            key_obj = DirectHandle_Object::new_Name_DirectHandle_Name(key);
            if IsJSGlobalObject_Tagged_HeapObject(lookup_start_object.op_deref().base) {
                rt::check!(
                    !Map::is_access_check_needed(
                        HeapObject::map(&raw const (*lookup_start_object.op_arrow().op_arrow().op_arrow()).base.base)
                            .op_arrow()
                    ),
                    V8_Fatal,
                    c"!lookup_start_object->map()->is_access_check_needed()"
                );
                // Attempt dictionary lookup.
                let dictionary = JSGlobalObject::global_dictionary(
                    Cast_JSGlobalObject_JSObject_Tagged(
                        lookup_start_object.op_deref(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    kAcquireLoad,
                );
                let entry = HashTable_GlobalDictionary_a754::FindEntry_Isolate(
                    &raw mut (*dictionary.op_arrow()).base.base.base,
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
                    }
                }
            } else if !JSReceiver::HasFastProperties(
                lookup_start_object.op_arrow().op_arrow().op_arrow() as *const JSReceiver
            ) {
                // Attempt dictionary lookup.
                let dictionary = JSReceiver::property_dictionary(
                    lookup_start_object.op_arrow().op_arrow().op_arrow() as *const JSReceiver
                );
                let entry = HashTable_NameDictionary_bcd9::FindEntry_Isolate(
                    &raw mut (*dictionary.op_arrow()).base.base.base,
                    isolate,
                    key,
                );
                if entry.is_found()
                    && Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*dictionary.op_arrow()).base.base, entry)
                        .kind()
                        == property_kind::kData
                {
                    let val =
                        Dictionary_NameDictionary_67b6::ValueAt(&raw mut (*dictionary.op_arrow()).base.base, entry);
                    if !IsSharedFunctionInfo(val) {
                        return val;
                    }
                }
            }
        } else if IsSmi_Tagged_Object(key_obj.op_deref()) {
            // JSObject without a name key. If the key is a Smi, check for a
            // definite out-of-bounds access to elements, which is a strong indicator
            // that subsequent accesses will also call the runtime. Proactively
            // transition elements to FAST_*_ELEMENTS to avoid excessive boxing of
            // doubles for those future calls in the case that the elements would
            // become PACKED_DOUBLE_ELEMENTS.
            let mut elements_kind = JSObject::GetElementsKind(lookup_start_object.op_arrow().op_arrow().op_arrow());
            if IsDoubleElementsKind(elements_kind) {
                if Smi::ToInt(key_obj.op_deref())
                    >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                        JSObject::elements(lookup_start_object.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    )) as i32
                {
                    elements_kind = if IsHoleyElementsKind(elements_kind) { HOLEY_ELEMENTS } else { PACKED_ELEMENTS };
                    JSObject::TransitionElementsKind(isolate, lookup_start_object, elements_kind);
                }
            }
        }
    } else if IsString(lookup_start_obj.op_deref().base) && IsSmi_Tagged_Object(key_obj.op_deref()) {
        // Fast case for string indexing using [] with a smi index.
        let str_ = Cast_String__JSAny_DirectHandle(lookup_start_obj, SourceLocation::CurrentIfDebug());
        let smi_index = Cast_Smi_Object_Tagged(key_obj.op_deref(), SourceLocation::CurrentIfDebug()).value() as u32;
        if smi_index < String_::length(str_.op_arrow().op_arrow().op_arrow()) {
            let factory = Isolate::factory(isolate);
            return Tagged_Object::new_TaggedImpl_1_usize(
                FactoryBase_Factory::LookupSingleCharacterStringFromCode(
                    factory as *mut FactoryBase_Factory,
                    String_::Get(
                        String_::Flatten_String__DirectHandle(isolate, str_, allocation_type::kYoung)
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        smi_index,
                    ),
                )
                .op_deref()
                .base
                .base,
            );
        }
    }
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Runtime::GetObjectProperty(isolate, lookup_start_obj, key_obj, receiver_obj, std::ptr::null_mut::<bool>())
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_SetKeyedProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetKeyedProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetKeyedProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Runtime::SetObjectProperty(isolate, object, key, value, store_origin::kMaybeKeyed, Nothing_ShouldThrow())
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_DefineObjectOwnProperty(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineObjectOwnProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineObjectOwnProperty(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Runtime::DefineObjectOwnProperty(isolate, object, key, value, store_origin::kMaybeKeyed)
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_SetNamedProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetNamedProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetNamedProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSAny::new_JSAny(RuntimeArguments::at_JSAny(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !Runtime::SetObjectProperty(isolate, object, key, value, store_origin::kNamed, Nothing_ShouldThrow())
        .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

// ES6 section 12.5.4.
pub unsafe fn DeleteProperty(
    isolate: *mut Isolate,
    object: DirectHandle_Object,
    key: DirectHandle_Object,
    language_mode: LanguageMode,
) -> Tagged_Object {
    let mut receiver = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, object, std::ptr::null::<i8>()).To_JSReceiver(&raw mut receiver) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let result = Runtime::DeleteObjectProperty(isolate, receiver, key, language_mode);
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_DeleteProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DeleteProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DeleteProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let language_mode = RuntimeArguments::smi_value_at(&raw const args, 2);
    DeleteProperty(isolate, object, key, language_mode != 0)
}

pub unsafe fn Runtime_ShrinkNameDictionary(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ShrinkNameDictionary(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShrinkNameDictionary(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let dictionary =
        DirectHandle_NameDictionary::new_NameDictionary(RuntimeArguments::at_NameDictionary(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(
        Dictionary_NameDictionary_67b6::Shrink_DirectHandle(isolate, dictionary).op_deref().base.base,
    )
}

pub unsafe fn Runtime_ShrinkSwissNameDictionary(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ShrinkSwissNameDictionary(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ShrinkSwissNameDictionary(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let dictionary = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
        RuntimeArguments::at_SwissNameDictionary(&raw const args, 0),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        SwissNameDictionary::Shrink_DirectHandle(isolate, dictionary).op_deref().base.base,
    )
}

pub unsafe fn Runtime_HasProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    // Check that {object} is actually a receiver.
    if !IsJSReceiver(object.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_f36f(
                    Isolate::factory(isolate__),
                    message_template::kInvalidInOperatorUse,
                    key,
                    object,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let receiver = Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug());
    // Convert the {key} to a name.
    let mut name = DirectHandle_Name::new();
    let isolate___2 = isolate;
    if !Object::ToName_DirectHandle(isolate, key).To_Name(&raw mut name) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // Lookup the {name} on {receiver}.
    let maybe = JSReceiver::HasProperty_Isolate_ptr(isolate, receiver, name);
    if maybe.IsNothing() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const maybe))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_GetOwnPropertyKeys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetOwnPropertyKeys(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetOwnPropertyKeys(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let filter_value = RuntimeArguments::smi_value_at(&raw const args, 1);
    let filter = filter_value as PropertyFilter;
    let mut keys = DirectHandle_FixedArray::new();
    let isolate__ = isolate;
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        object,
        key_collection_mode::kOwnOnly,
        filter,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSArrayWithElements(
            Isolate::factory(isolate),
            DirectHandle_FixedArrayBase::new_FixedArray_DirectHandle_FixedArray(keys),
            TERMINAL_FAST_ELEMENTS_KIND,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_ToFastProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToFastProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToFastProperties(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    if IsJSObject(object.op_deref()) && !IsJSGlobalObject(object.op_deref()) {
        JSObject::MigrateSlowToFast(
            Cast_JSObject_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            0,
            c"RuntimeToFastProperties".as_ptr(),
        );
    }
    object.op_deref()
}

pub unsafe fn Runtime_AllocateHeapNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AllocateHeapNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AllocateHeapNumber(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 0.0)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn Runtime_NewObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NewObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NewObject(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 1));
    let mut result__ = Handle_JSObject::new();
    let isolate__ = isolate;
    if !JSObject::New(
        target,
        new_target,
        DirectHandle_AllocationSite::new_AllocationSite(Handle_AllocationSite::null()),
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    )
    .To_JSObject(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_GetDerivedMap(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetDerivedMap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetDerivedMap(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 1));
    let rab_gsab = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    if IsTrue(rab_gsab.op_deref()) {
        let mut result__ = DirectHandle_Map::new();
        let isolate__ = isolate;
        if !JSFunction::GetDerivedRabGsabTypedArrayMap(isolate, target, new_target).To_Map(&raw mut result__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
    } else {
        let mut result___2 = Handle_Map::new();
        let isolate___2 = isolate;
        if !JSFunction::GetDerivedMap(isolate, target, new_target).To_Map(&raw mut result___2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result___2.op_deref().base.base)
    }
}

pub unsafe fn Runtime_CompleteInobjectSlackTrackingForMap(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CompleteInobjectSlackTrackingForMap(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CompleteInobjectSlackTrackingForMap(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let initial_map = DirectHandle_Map::new_Map(RuntimeArguments::at_Map(&raw const args, 0));
    MapUpdater::CompleteInobjectSlackTracking(isolate, initial_map.op_deref());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_TryMigrateInstance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TryMigrateInstance(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TryMigrateInstance(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let js_object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    // It could have been a DCHECK but we call this function directly from tests.
    if !Map::is_deprecated(
        HeapObject::map(&raw const (*js_object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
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
    Tagged_Object::new_TaggedImpl_1_usize(js_object.op_deref().base.base)
}

pub unsafe fn Runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_TryMigrateInstanceAndMarkMapAsMigrationTarget(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let js_object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    if !JSObject::TryMigrateInstance(isolate, js_object) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    Map::set_is_migration_target(
        HeapObject::map(&raw const (*js_object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
        true,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn IsValidAccessor(isolate: *mut Isolate, obj: DirectHandle_Object) -> bool {
    IsNullOrUndefined(obj.op_deref()) || IsCallable(obj.op_deref())
}

pub unsafe fn Runtime_DefineAccessorPropertyUnchecked(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineAccessorPropertyUnchecked(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineAccessorPropertyUnchecked(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    rt::check!(!IsNull_Tagged_HeapObject(obj.op_deref().base), V8_Fatal, c"!IsNull(*obj)");
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 1));
    let getter = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    rt::check!(IsValidAccessor(isolate, getter), V8_Fatal, c"IsValidAccessor(isolate, getter)");
    let setter = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 3));
    rt::check!(IsValidAccessor(isolate, setter), V8_Fatal, c"IsValidAccessor(isolate, setter)");
    let attrs = PropertyAttributesFromInt(RuntimeArguments::smi_value_at(&raw const args, 4));
    let isolate__ = isolate;
    if JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(obj, name, getter, setter, attrs).IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetFunctionName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetFunctionName(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetFunctionName(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 1));
    let function = Cast_JSFunction_Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
    let function_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*function.op_arrow().op_arrow().op_arrow()).base.base.base.base),
        isolate,
    );
    if !JSFunction::SetName(
        isolate,
        function,
        name,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.op_deref()
}

pub unsafe fn Runtime_DefineKeyedOwnPropertyInLiteral(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineKeyedOwnPropertyInLiteral(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineKeyedOwnPropertyInLiteral(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let name = RuntimeArguments::at_Object(&raw const args, 1);
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let flag = RuntimeArguments::smi_value_at(&raw const args, 3);
    let maybe_vector = RuntimeArguments::at_HeapObject(&raw const args, 4);
    if !IsUndefined_Tagged_HeapObject(maybe_vector.op_deref()) {
        let index = RuntimeArguments::tagged_index_value_at(&raw const args, 5);
        let vector = Cast_FeedbackVector_HeapObject_Handle(maybe_vector, SourceLocation::CurrentIfDebug());
        let mut nexus = rt::room!(FeedbackNexus);
        FeedbackNexus::ctor(&raw mut nexus, isolate, vector, FeedbackVector::ToSlot(index as isize));
        if FeedbackNexus::ic_state(&raw const nexus) == inline_cache_state::UNINITIALIZED {
            if IsUniqueName_Tagged_Object(name.op_deref()) {
                FeedbackNexus::ConfigureMonomorphic(
                    &raw mut nexus,
                    DirectHandle_Name::new_Name(Cast_Name_Object_Handle(name, SourceLocation::CurrentIfDebug())),
                    direct_handle_Map(
                        HeapObject::map(object.op_arrow().op_arrow().op_arrow() as *const HeapObject),
                        isolate,
                    ),
                    &MaybeObjectDirectHandle::new(),
                );
            } else {
                FeedbackNexus::ConfigureMegamorphic_IcCheckType(&raw mut nexus, ic_check_type::kProperty);
            }
        } else if FeedbackNexus::ic_state(&raw const nexus) == inline_cache_state::MONOMORPHIC {
            if FeedbackNexus::GetFirstMap(&raw const nexus)
                .base
                .base
                .op_ne_1_usize(HeapObject::map(object.op_arrow().op_arrow().op_arrow() as *const HeapObject).base.base)
                || FeedbackNexus::GetName(&raw const nexus).base.base.op_ne_1_usize(name.op_deref().base)
            {
                FeedbackNexus::ConfigureMegamorphic_IcCheckType(&raw mut nexus, ic_check_type::kProperty);
            }
        }
    }
    let flags = DefineKeyedOwnPropertyInLiteralFlags::new(flag);
    if base_op_and_DefineKeyedOwnPropertyInLiteralFlags_ref_Define_c341b(
        flags,
        define_keyed_own_property_in_literal_flag::kSetFunctionName,
    )
    .to_i32()
        != 0
    {
        let function = Cast_JSFunction_Object_DirectHandle(value, SourceLocation::CurrentIfDebug());
        let function_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*function.op_arrow().op_arrow().op_arrow()).base.base.base.base),
            isolate,
        );
        if !JSFunction::SetName(
            isolate,
            function,
            DirectHandle_Name::new_Name(Cast_Name_Object_Handle(name, SourceLocation::CurrentIfDebug())),
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
    }
    let mut key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_Handle(&raw mut key, isolate, name);
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__c02d8(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
        key,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(object),
        LookupIterator::OWN,
    );
    let result = JSObject::DefineOwnPropertyIgnoreAttributes(
        &raw mut it,
        value,
        NONE,
        Just_ShouldThrow_148(kDontThrow),
        JSObject::DONT_FORCE_FIELD,
        enforce_define_semantics::kSet,
        store_origin::kNamed,
        MaybeDirectHandle_Object::new(),
    );
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    // Return the value so that
    // BaselineCompiler::VisitDefineKeyedOwnPropertyInLiteral doesn't have to
    // save the accumulator.
    value.op_deref()
}

pub unsafe fn Runtime_HasFastPackedElements(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasFastPackedElements(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasFastPackedElements(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let obj =
        Cast_HeapObject_Object_Tagged(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(IsFastPackedElementsKind(Map::elements_kind(HeapObject::map(obj.op_arrow()).op_arrow())))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_IsJSReceiver(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsJSReceiver(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsJSReceiver(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let obj = RuntimeArguments::op_index(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(IsJSReceiver(obj)).base.base.base,
    )
}

pub unsafe fn Runtime_GetFunctionName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetFunctionName(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetFunctionName(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 0));
    Tagged_Object::new_TaggedImpl_1_usize(JSFunction::GetName(isolate, function).op_deref().base.base)
}

pub unsafe fn Runtime_DefineGetterPropertyUnchecked(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineGetterPropertyUnchecked(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineGetterPropertyUnchecked(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 1));
    let getter = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 2));
    let attrs = PropertyAttributesFromInt(RuntimeArguments::smi_value_at(&raw const args, 3));
    if String_::length(
        Cast_String__String__Tagged(
            SharedFunctionInfo::Name(JSFunction::shared(getter.op_arrow().op_arrow().op_arrow()).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    ) == 0
    {
        let getter_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*getter.op_arrow().op_arrow().op_arrow()).base.base.base.base),
            isolate,
        );
        if !JSFunction::SetName(
            isolate,
            getter,
            name,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::get_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            getter_map.op_deref(),
            HeapObject::map(&raw const (*getter.op_arrow().op_arrow().op_arrow()).base.base.base.base),
        );
        rt::check!(_cmp, V8_Fatal, c"*getter_map == getter->map()");
    }
    let isolate__ = isolate;
    if JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        object,
        name,
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(getter),
        DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        attrs,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SetDataProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetDataProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetDataProperties(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let source = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    // 2. If source is undefined or null, let keys be an empty List.
    if IsUndefined(source.op_deref()) || IsNull(source.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if JSReceiver::SetOrCopyDataProperties(
        isolate,
        target,
        source,
        kEnumerationOrder,
        Vector_DirectHandle_Object::new(),
        true,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_CopyDataProperties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CopyDataProperties(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CopyDataProperties(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let target = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let source = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    // 2. If source is undefined or null, let keys be an empty List.
    if IsUndefined(source.op_deref()) || IsNull(source.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    if JSReceiver::SetOrCopyDataProperties(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(target),
        source,
        kPropertyAdditionOrder,
        Vector_DirectHandle_Object::new(),
        false,
    )
    .IsEmpty()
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
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CopyDataPropertiesWithExcludedPropertiesOnStack(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CopyDataPropertiesWithExcludedPropertiesOnStack(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let source = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let excluded_property_count = RuntimeArguments::smi_value_at(&raw const args, 1);
    // The excluded_property_base is passed as a raw stack pointer. This is safe
    // because the stack pointer is aligned, so it looks like a Smi to the GC.
    let excluded_property_base = RuntimeArguments::op_index(&raw const args, 2).base.ptr() as *mut usize;
    // Also make sure that the given base pointer points to to on-stack values.
    // If source is undefined or null, throw a non-coercible error.
    if IsNullOrUndefined(source.op_deref()) {
        return ErrorUtils::ThrowLoadFromNullOrUndefined(isolate, source, MaybeDirectHandle_Object::new());
    }
    let mut excluded_properties = rt::room!(DirectHandleVector_Object);
    DirectHandleVector_Object::ctor_Isolate(&raw mut excluded_properties, isolate, excluded_property_count as usize);
    let _excluded_properties = rt::guard(&raw mut excluded_properties);
    for i in 0..excluded_property_count {
        // Because the excluded properties on stack is from high address
        // to low address, so we need to use sub
        let mut property = Handle_Object::new_usize_ptr(excluded_property_base.offset((i as isize).wrapping_neg()));
        let mut property_num: u32 = 0;
        // We convert string to number if possible, in cases of computed
        // properties resolving to numbers, which would've been strings
        // instead because of our call to %ToName() in the desugaring for
        // computed properties.
        if IsString(property.op_deref())
            && String_::AsArrayIndex(
                Cast_String__Object_Tagged(property.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                &raw mut property_num,
            )
        {
            property = Handle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                property_num,
            ));
        }
        *DirectHandleVector_Object::op_index(&raw mut excluded_properties, i as usize) =
            DirectHandle_Object::new_Object(property);
    }
    let target = DirectHandle_JSObject::new_JSObject(Factory::NewJSObject(
        Isolate::factory(isolate),
        DirectHandle_JSFunction::new_JSFunction(Isolate::object_function(isolate)),
        allocation_type::kYoung,
        new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
    ));
    if JSReceiver::SetOrCopyDataProperties(
        isolate,
        DirectHandle_JSReceiver::new_JSObject_DirectHandle_JSObject(target),
        source,
        kPropertyAdditionOrder,
        Vector_DirectHandle_Object::new_DirectHandle_Object_ptr(
            DirectHandleVector_Object::data(&raw mut excluded_properties),
            DirectHandleVector_Object::size(&raw const excluded_properties),
        ),
        false,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(target.op_deref().base.base)
}

pub unsafe fn Runtime_DefineSetterPropertyUnchecked(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_DefineSetterPropertyUnchecked(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_DefineSetterPropertyUnchecked(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 1));
    let setter = DirectHandle_JSFunction::new_JSFunction(RuntimeArguments::at_JSFunction(&raw const args, 2));
    let attrs = PropertyAttributesFromInt(RuntimeArguments::smi_value_at(&raw const args, 3));
    if String_::length(
        Cast_String__String__Tagged(
            SharedFunctionInfo::Name(JSFunction::shared(setter.op_arrow().op_arrow().op_arrow()).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        )
        .op_arrow(),
    ) == 0
    {
        let setter_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*setter.op_arrow().op_arrow().op_arrow()).base.base.base.base),
            isolate,
        );
        if !JSFunction::SetName(
            isolate,
            setter,
            name,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::set_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
        ) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
            );
        }
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            setter_map.op_deref(),
            HeapObject::map(&raw const (*setter.op_arrow().op_arrow().op_arrow()).base.base.base.base),
        );
        rt::check!(_cmp, V8_Fatal, c"*setter_map == setter->map()");
    }
    let isolate__ = isolate;
    if JSObject::DefineOwnAccessorIgnoreAttributes_DirectHandle_JSObject(
        object,
        name,
        DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        )),
        DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(setter),
        attrs,
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_ToObject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToObject(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_ToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToNumber(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let mut result__ = DirectHandle_Number::new();
    let isolate__ = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, input).To_Number(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref().base
}

pub unsafe fn Runtime_ToNumeric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToNumeric(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToNumeric(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = RuntimeArguments::at_Object(&raw const args, 0);
    let mut result__ = Handle_Object::new();
    let isolate__ = isolate;
    if !Object::ToNumeric_Object_Handle(isolate, input).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_ToLength(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToLength(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToLength(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let mut result__ = Handle_Object::new();
    let isolate__ = isolate;
    if !Object::ToLength(isolate, input).To_Object(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_ToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_DirectHandle(isolate, input).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_ToName(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToName(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToName(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let input = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let mut result__ = DirectHandle_Name::new();
    let isolate__ = isolate;
    if !Object::ToName_DirectHandle(isolate, input).To_Name(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_HasInPrototypeChain(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasInPrototypeChain(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasInPrototypeChain(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let prototype = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    if !IsJSReceiver(object.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    let result = JSReceiver::HasInPrototypeChain(
        isolate,
        Cast_JSReceiver_Object_DirectHandle(object, SourceLocation::CurrentIfDebug()),
        prototype,
    );
    if result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(Maybe_bool::FromJust_const(&raw const result))
            .base
            .base
            .base,
    )
}

pub unsafe fn Runtime_CreateIterResultObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreateIterResultObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateIterResultObject(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let done = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    Tagged_Object::new_TaggedImpl_1_usize(
        Factory::NewJSIteratorResult(
            Isolate::factory(isolate),
            value,
            Object::BooleanValue_Isolate(done.op_deref(), isolate),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_CreateDataProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreateDataProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateDataProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let o = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let mut success = false;
    let mut lookup_key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
    if !success {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if JSReceiver::CreateDataProperty_Isolate_ptr_DirectHandle_JSReceiver_PropertyKey(
        isolate,
        o,
        lookup_key,
        value,
        Just_ShouldThrow_148(kThrowOnError),
    )
    .IsEmpty()
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    value.op_deref()
}

pub unsafe fn Runtime_SetOwnPropertyIgnoreAttributes(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetOwnPropertyIgnoreAttributes(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetOwnPropertyIgnoreAttributes(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let o = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let key = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let attributes = RuntimeArguments::smi_value_at(&raw const args, 3);
    let mut result__ = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !JSObject::SetOwnPropertyIgnoreAttributes(
        o,
        DirectHandle_Name::new_String__DirectHandle_String_(key),
        value,
        attributes as PropertyAttributes,
    )
    .To_Object(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    result__.op_deref()
}

pub unsafe fn Runtime_GetOwnPropertyDescriptorObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetOwnPropertyDescriptorObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetOwnPropertyDescriptorObject(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let name = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 1));
    let mut desc = PropertyDescriptor::new();
    let found = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
        isolate,
        object,
        DirectHandle_Object::new_Name_DirectHandle_Name(name),
        &raw mut desc,
    );
    if found.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    if !Maybe_bool::FromJust_const(&raw const found) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        PropertyDescriptor::ToPropertyDescriptorObject(&raw mut desc, isolate).op_deref().base.base,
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
    // It's the class constructor for static methods/accessors,
    // the brand symbol for instance methods/accessors,
    // and the private name symbol for fields.
    pub brand_or_field_symbol: Handle_Object,
    pub value: Handle_Object,
}

impl PrivateMember {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { type_: 0, brand_or_field_symbol: Handle_Object::new(), value: Handle_Object::new() }
    }
}

pub unsafe fn CollectPrivateMethodsAndAccessorsFromContext(
    isolate: *mut Isolate,
    context: DirectHandle_Context,
    desc: DirectHandle_String_,
    brand: Handle_Object,
    is_static_flag: IsStaticFlag,
    results: *mut vector_PrivateMember,
) {
    let scope_info = DirectHandle_ScopeInfo::new_Tagged_ScopeInfo_Isolate_ptr(
        Context::scope_info(context.op_arrow().op_arrow().op_arrow()),
        isolate,
    );
    let mut lookup_result = rt::room!(VariableLookupResult);
    let context_index = ScopeInfo::ContextSlotIndex_VariableLookupResult_ptr(
        scope_info.op_arrow().op_arrow().op_arrow(),
        desc.op_deref(),
        &raw mut lookup_result,
    );
    if context_index == -1
        || !IsPrivateMethodOrAccessorVariableMode(lookup_result.mode)
        || lookup_result.is_static_flag != is_static_flag
    {
        return;
    }
    let slot_value = Handle_Object::new_Tagged_Object_Isolate_ptr(
        Context::GetNoCell(context.op_arrow().op_arrow().op_arrow(), context_index),
        isolate,
    );
    vector_PrivateMember::push_back(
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
    receiver: DirectHandle_JSReceiver,
    desc: DirectHandle_String_,
    results: *mut vector_PrivateMember,
) -> Maybe_bool {
    let key_filter: PropertyFilter = PRIVATE_NAMES_ONLY;
    let mut keys = DirectHandle_FixedArray::new();
    if !KeyAccumulator::GetKeys_Isolate_ptr(
        isolate,
        receiver,
        key_collection_mode::kOwnOnly,
        key_filter,
        get_keys_conversion::kConvertToString,
        false,
        false,
    )
    .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    if IsJSFunction_Tagged_HeapObject(receiver.op_deref().base) {
        let func = Handle_JSFunction::new_Tagged_JSFunction(
            Cast_JSFunction_JSReceiver_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        let shared = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(func.op_arrow().op_arrow()),
            isolate,
        );
        if SharedFunctionInfo::is_class_constructor(shared.op_arrow().op_arrow().op_arrow())
            && SharedFunctionInfo::has_static_private_methods_or_accessors(shared.op_arrow().op_arrow().op_arrow())
        {
            let receiver_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                JSFunction::context(
                    Cast_JSFunction_JSReceiver_Tagged(receiver.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                ),
                isolate,
            );
            CollectPrivateMethodsAndAccessorsFromContext(
                isolate,
                receiver_context,
                desc,
                Handle_Object::new_JSFunction(func),
                is_static_flag::kStatic,
                results,
            );
        }
    }
    let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..keys_len {
        let obj_key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            TaggedArrayBase_FixedArray_Object::get(
                keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            isolate,
        );
        let symbol = Handle_Symbol::new_Tagged_Symbol(
            Cast_Symbol_Object_Tagged(obj_key.op_deref(), SourceLocation::CurrentIfDebug()),
            isolate,
        );
        rt::check!(
            Symbol::is_any_private_name(symbol.op_arrow().op_arrow()),
            V8_Fatal,
            c"symbol->is_any_private_name()"
        );
        let mut value = Handle_Object::new();
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
            DirectHandle_Name::new_Symbol(symbol),
        )
        .To_Object(&raw mut value)
        {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        if Symbol::is_private_brand(symbol.op_arrow().op_arrow()) {
            let value_context = DirectHandle_Context::new_Tagged_Context_Isolate_ptr(
                Cast_Context_Object_Tagged(value.op_deref(), SourceLocation::CurrentIfDebug()),
                isolate,
            );
            CollectPrivateMethodsAndAccessorsFromContext(
                isolate,
                value_context,
                desc,
                Handle_Object::new_Symbol(symbol),
                is_static_flag::kNotStatic,
                results,
            );
        } else {
            let symbol_desc = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                Cast_String__c240(Symbol::description(symbol.op_arrow().op_arrow()), SourceLocation::CurrentIfDebug()),
                isolate,
            );
            if String_::Equals(symbol_desc.op_arrow().op_arrow().op_arrow(), desc.op_deref()) {
                vector_PrivateMember::push_back(
                    results,
                    &mut PrivateMember {
                        type_: private_member_type::kPrivateField,
                        brand_or_field_symbol: Handle_Object::new_Symbol(symbol),
                        value,
                    },
                );
            }
        }
    }
    Just_bool_148(true)
}

pub unsafe fn FindPrivateMembersFromReceiver(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    desc: DirectHandle_String_,
    not_found_message: MessageTemplate,
    result: *mut PrivateMember,
) -> Maybe_bool {
    let mut results = vector_PrivateMember::new();
    let _results = rt::guard(&raw mut results);
    if CollectPrivateMembersFromReceiver(isolate, receiver, desc, &raw mut results).IsEmpty() {
        return Nothing_bool();
    }
    if vector_PrivateMember::empty(&raw const results) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError_DirectHandle_String_(Isolate::factory(isolate__), not_found_message, desc)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    } else if vector_PrivateMember::size(&raw const results) > 1 {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewError_DirectHandle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kConflictingPrivateName,
                    desc,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    *result = *vector_PrivateMember::op_index(&raw mut results, 0);
    Just_bool_148(true)
}

impl Runtime {
    pub unsafe fn HasPrivateMember(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        desc: DirectHandle_String_,
    ) -> MaybeDirectHandle_Object {
        let mut results = vector_PrivateMember::new();
        let _results = rt::guard(&raw mut results);
        if CollectPrivateMembersFromReceiver(isolate, receiver, desc, &raw mut results).IsEmpty() {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        if vector_PrivateMember::size(&raw const results) > 1 {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_String_(
                        Isolate::factory(isolate__),
                        message_template::kConflictingPrivateName,
                        desc,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        MaybeDirectHandle_Object::new_Boolean(FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            !vector_PrivateMember::empty(&raw const results),
        ))
    }

    pub unsafe fn GetPrivateMember(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        desc: DirectHandle_String_,
    ) -> MaybeDirectHandle_Object {
        let mut result = PrivateMember::new();
        if FindPrivateMembersFromReceiver(
            isolate,
            receiver,
            desc,
            message_template::kInvalidPrivateMemberRead,
            &raw mut result,
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        match result.type_ {
            private_member_type::kPrivateField | private_member_type::kPrivateMethod => {
                return MaybeDirectHandle_Object::new_Object(result.value);
            }
            private_member_type::kPrivateAccessor => {
                // The accessors are collected from the contexts, so there is no need to
                // perform brand checks.
                let pair = Cast_AccessorPair_Object_Handle(result.value, SourceLocation::CurrentIfDebug());
                if IsNull(AccessorPair::getter(pair.op_arrow().op_arrow())) {
                    let isolate__ = isolate;
                    Isolate::Throw(
                        isolate__,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewError_DirectHandle_String_(
                                Isolate::factory(isolate__),
                                message_template::kInvalidPrivateGetterAccess,
                                desc,
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                let getter = DirectHandle_JSFunction::new_Tagged_JSFunction(
                    Cast_JSFunction_Object_Tagged(
                        AccessorPair::getter(pair.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
                    isolate,
                    DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(getter),
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    Vector_const_DirectHandle_Object::new(),
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetPrivateMember(
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        desc: DirectHandle_String_,
        value: DirectHandle_Object,
    ) -> MaybeDirectHandle_Object {
        let mut result = PrivateMember::new();
        if FindPrivateMembersFromReceiver(
            isolate,
            receiver,
            desc,
            message_template::kInvalidPrivateMemberRead,
            &raw mut result,
        )
        .IsEmpty()
        {
            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
        }
        match result.type_ {
            private_member_type::kPrivateField => {
                let symbol = Cast_Symbol_Object_Handle(result.brand_or_field_symbol, SourceLocation::CurrentIfDebug());
                return MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Object::SetProperty_Isolate_ptr(
                    isolate,
                    DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    DirectHandle_Name::new_Symbol(symbol),
                    value,
                    store_origin::kMaybeKeyed,
                    Nothing_ShouldThrow(),
                ));
            }
            private_member_type::kPrivateMethod => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_DirectHandle_String_(
                            Isolate::factory(isolate__),
                            message_template::kInvalidPrivateMethodWrite,
                            desc,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
            }
            private_member_type::kPrivateAccessor => {
                // The accessors are collected from the contexts, so there is no need to
                // perform brand checks.
                let pair = Cast_AccessorPair_Object_Handle(result.value, SourceLocation::CurrentIfDebug());
                if IsNull(AccessorPair::setter(pair.op_arrow().op_arrow())) {
                    let isolate___2 = isolate;
                    Isolate::Throw(
                        isolate___2,
                        Tagged_Object::new_TaggedImpl_1_usize(
                            Factory::NewError_DirectHandle_String_(
                                Isolate::factory(isolate___2),
                                message_template::kInvalidPrivateSetterAccess,
                                desc,
                            )
                            .op_deref()
                            .base
                            .base,
                        ),
                        std::ptr::null_mut::<MessageLocation>(),
                        false,
                    );
                    return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                }
                let mut args: [DirectHandle_Object; 1] = [value];
                let setter = DirectHandle_JSFunction::new_Tagged_JSFunction(
                    Cast_JSFunction_Object_Tagged(
                        AccessorPair::setter(pair.op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                return MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
                    isolate,
                    DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(setter),
                    DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
                    base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args)
                        .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
                ));
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn Runtime_HasPrivateMember(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_HasPrivateMember(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_HasPrivateMember(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let desc = RuntimeArguments::at_String_(&raw const args, 1);
    if IsJSReceiver(receiver.op_deref()) {
        let mut result__ = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !Runtime::HasPrivateMember(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
            DirectHandle_String_::new_String_(desc),
        )
        .To_Object(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        return result__.op_deref();
    }
    let isolate___2 = isolate;
    Isolate::Throw(
        isolate___2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_String__a25e(
                Isolate::factory(isolate___2),
                message_template::kInvalidInOperatorUse,
                desc,
                receiver,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_GetPrivateMember(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_GetPrivateMember(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GetPrivateMember(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let desc = RuntimeArguments::at_String_(&raw const args, 1);
    if IsJSReceiver(receiver.op_deref()) {
        let mut result__ = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !Runtime::GetPrivateMember(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
            DirectHandle_String_::new_String_(desc),
        )
        .To_Object(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        return result__.op_deref();
    }
    let isolate___2 = isolate;
    Isolate::Throw(
        isolate___2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_String__a25e(
                Isolate::factory(isolate___2),
                message_template::kNonObjectPrivateNameAccess,
                desc,
                receiver,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_SetPrivateMember(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SetPrivateMember(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SetPrivateMember(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let desc = RuntimeArguments::at_String_(&raw const args, 1);
    if IsJSReceiver(receiver.op_deref()) {
        let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
        let mut result__ = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !Runtime::SetPrivateMember(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(receiver, SourceLocation::CurrentIfDebug()),
            DirectHandle_String_::new_String_(desc),
            value,
        )
        .To_Object(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        return result__.op_deref();
    }
    let isolate___2 = isolate;
    Isolate::Throw(
        isolate___2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError_Handle_String__a25e(
                Isolate::factory(isolate___2),
                message_template::kNonObjectPrivateNameAccess,
                desc,
                receiver,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    )
}

pub unsafe fn Runtime_LoadPrivateSetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadPrivateSetter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadPrivateSetter(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let pair = DirectHandle_AccessorPair::new_AccessorPair(RuntimeArguments::at_AccessorPair(&raw const args, 0));
    AccessorPair::setter(pair.op_arrow().op_arrow().op_arrow())
}

pub unsafe fn Runtime_LoadPrivateGetter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_LoadPrivateGetter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_LoadPrivateGetter(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let pair = DirectHandle_AccessorPair::new_AccessorPair(RuntimeArguments::at_AccessorPair(&raw const args, 0));
    AccessorPair::getter(pair.op_arrow().op_arrow().op_arrow())
}

pub unsafe fn Runtime_CreatePrivateAccessors(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CreatePrivateAccessors(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreatePrivateAccessors(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let pair = DirectHandle_AccessorPair::new_AccessorPair(FactoryBase_Factory::NewAccessorPair(Isolate::factory(
        isolate,
    )
        as *mut FactoryBase_Factory));
    AccessorPair::SetComponents(
        pair.op_arrow().op_arrow().op_arrow(),
        RuntimeArguments::op_index(&raw const args, 0),
        RuntimeArguments::op_index(&raw const args, 1),
    );
    Tagged_Object::new_TaggedImpl_1_usize(pair.op_deref().base.base)
}

pub unsafe fn Runtime_SwissTableAllocate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableAllocate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableAllocate(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let at_least_space_for = RuntimeArguments::smi_value_at(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::NewSwissNameDictionary(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            at_least_space_for as u32,
            allocation_type::kYoung,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_SwissTableAdd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableAdd(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableAdd(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(RuntimeArguments::at_SwissNameDictionary(
        &raw const args,
        0,
    ));
    let key = DirectHandle_Name::new_Name(RuntimeArguments::at_Name(&raw const args, 1));
    let value = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let details = PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
        RuntimeArguments::op_index(&raw const args, 3),
        SourceLocation::CurrentIfDebug(),
    ));
    Tagged_Object::new_TaggedImpl_1_usize(
        SwissNameDictionary::Add_Isolate_DirectHandle(
            isolate,
            table,
            key,
            value,
            details,
            std::ptr::null_mut::<InternalIndex>(),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_SwissTableFindEntry(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableFindEntry(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableFindEntry(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = Cast_9186(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let key = Cast_Name_Object_Tagged(RuntimeArguments::op_index(&raw const args, 1), SourceLocation::CurrentIfDebug());
    let index = SwissNameDictionary::FindEntry_Isolate(
        table.op_arrow(),
        isolate,
        Tagged_Object::new_TaggedImpl_1_usize(key.base.base),
    );
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(if index.is_found() { index.as_int() } else { SwissNameDictionary::kNotFoundSentinel }).base,
    )
}

pub unsafe fn Runtime_SwissTableUpdate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableUpdate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableUpdate(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = Cast_9186(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let index = InternalIndex::new(RuntimeArguments::smi_value_at(&raw const args, 1) as usize);
    let value = RuntimeArguments::op_index(&raw const args, 2);
    SwissNameDictionary::ValueAtPut_InternalIndex(table.op_arrow(), index, value);
    let details = PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
        RuntimeArguments::op_index(&raw const args, 3),
        SourceLocation::CurrentIfDebug(),
    ));
    SwissNameDictionary::DetailsAtPut_InternalIndex(table.op_arrow(), index, details);
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base)
}

pub unsafe fn Runtime_SwissTableDelete(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableDelete(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableDelete(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(RuntimeArguments::at_SwissNameDictionary(
        &raw const args,
        0,
    ));
    let index = InternalIndex::new(RuntimeArguments::smi_value_at(&raw const args, 1) as usize);
    Tagged_Object::new_TaggedImpl_1_usize(
        SwissNameDictionary::DeleteEntry_DirectHandle(isolate, table, index).op_deref().base.base,
    )
}

pub unsafe fn Runtime_SwissTableEquals(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableEquals(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableEquals(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = Cast_9186(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let other = Cast_9186(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(SwissNameDictionary::EqualsForTesting(table.op_arrow(), other) as i32).base,
    )
}

pub unsafe fn Runtime_SwissTableElementsCount(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableElementsCount(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableElementsCount(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = Cast_9186(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    Tagged_Object::new_TaggedImpl_1_usize(
        Smi::FromInt(SwissNameDictionary::NumberOfElements(table.op_arrow()) as i32).base,
    )
}

pub unsafe fn Runtime_SwissTableKeyAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableKeyAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableKeyAt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = Cast_9186(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let index = InternalIndex::new(RuntimeArguments::smi_value_at(&raw const args, 1) as usize);
    SwissNameDictionary::KeyAt_InternalIndex(table.op_arrow(), index)
}

pub unsafe fn Runtime_SwissTableValueAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableValueAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableValueAt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = Cast_9186(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let index = InternalIndex::new(RuntimeArguments::smi_value_at(&raw const args, 1) as usize);
    SwissNameDictionary::ValueAt(table.op_arrow(), index)
}

pub unsafe fn Runtime_SwissTableDetailsAt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_SwissTableDetailsAt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_SwissTableDetailsAt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = Cast_9186(RuntimeArguments::op_index(&raw const args, 0), SourceLocation::CurrentIfDebug());
    let index = InternalIndex::new(RuntimeArguments::smi_value_at(&raw const args, 1) as usize);
    let d = SwissNameDictionary::DetailsAt_InternalIndex(table.op_arrow(), index);
    Tagged_Object::new_TaggedImpl_1_usize(d.AsSmi().base)
}

pub unsafe fn Runtime_IterableToListWithInterceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IterableToListWithInterceptor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IterableToListWithInterceptor(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let interceptor = DirectHandle_InterceptorInfo::new_Tagged_InterceptorInfo(
        JSInterceptorMap::indexed_interceptor(
            Cast_JSInterceptorMap_Map_Tagged(
                HeapObject::map(&raw const (*holder.op_arrow().op_arrow().op_arrow()).base.base),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        ),
        isolate,
    );
    rt::large!(arguments, PropertyCallbackArguments);
    PropertyCallbackArguments::ctor(arguments, isolate, holder.op_deref());
    let _arguments = rt::guard(arguments);
    let result = PropertyCallbackArguments::CallIndexedIterableToList(arguments, isolate, interceptor);
    let isolate__ = isolate;
    if Isolate::has_exception(isolate__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    rt::check!(IsJSArray(result.op_deref().base), V8_Fatal, c"IsJSArray(*result)");
    rt::check!(
        JSObject::HasFastElements(
            Cast_JSArray_JSAny_DirectHandle(result, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow()
                as *const JSObject
        ),
        V8_Fatal,
        c"Cast<JSArray>(result)->HasFastElements()"
    );
    result.op_deref().base
}

pub unsafe fn Runtime_CheckFastIterableToListPrototype(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_CheckFastIterableToListPrototype(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CheckFastIterableToListPrototype(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let holder = DirectHandle_JSObject::new_JSObject(RuntimeArguments::at_JSObject(&raw const args, 0));
    let map = DirectHandle_JSInterceptorMap::new_Tagged_JSInterceptorMap(
        Cast_JSInterceptorMap_Map_Tagged(
            HeapObject::map(&raw const (*holder.op_arrow().op_arrow().op_arrow()).base.base),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // The interceptor's prototype must be JSObject with
    // [Symbol.iterator] data property and "length" property accessor.
    if !IsJSObject_Tagged_HeapObject(Map::prototype(map.op_arrow().op_arrow().op_arrow() as *const Map).base) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    let prototype = DirectHandle_JSObject::new_Tagged_JSObject(
        Cast_JSObject_JSPrototype_Tagged(
            Map::prototype(map.op_arrow().op_arrow().op_arrow() as *const Map),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // Switch prototype to fast mode in order to ensure that constness tracking
    // will invalidate the prototype's validity cell in case of modification.
    JSObject::MakePrototypesFast(
        DirectHandle_Object::new_JSObject_DirectHandle_JSObject(prototype),
        kStartAtReceiver,
        isolate,
    );
    // 1. Check if the prototype has expected [Symbol.iterator] property (kData
    // and kConst).
    {
        let iterator_symbol = DirectHandle_Name::new_Symbol(FactoryBase_Factory::iterator_symbol(Isolate::factory(
            isolate,
        )
            as *mut FactoryBase_Factory));
        let mut it_iterator = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            &raw mut it_iterator,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(prototype),
            iterator_symbol,
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        if LookupIterator::state(&raw const it_iterator) as i32 != LookupIterator::DATA as i32
            || LookupIterator::constness(&raw const it_iterator) != property_constness::kConst
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        let iterator_val = DirectHandle_Object::new_Object(LookupIterator::GetDataValue(
            &raw const it_iterator,
            AllowAllocation::new(true),
        ));
        if !IsJSFunction(iterator_val.op_deref()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        let iterator_func = Cast_JSFunction_Object_DirectHandle(iterator_val, SourceLocation::CurrentIfDebug());
        if Code::builtin_id(
            JSFunction::code(iterator_func.op_arrow().op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate))
                .op_arrow(),
        ) != builtin::ArrayPrototypeValues
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
    }
    // 2. Check if the prototype has expected "length" property accessor.
    let length_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::length_string(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
    ));
    let mut length_getter_template = DirectHandle_FunctionTemplateInfo::new();
    {
        let mut it_length = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_2b775(
            &raw mut it_length,
            isolate,
            DirectHandle_JSAny::new_JSObject_DirectHandle_JSObject(prototype),
            DirectHandle_Name::new_String__DirectHandle_String_(length_string),
            LookupIterator::OWN_SKIP_INTERCEPTOR,
        );
        if LookupIterator::state(&raw const it_length) as i32 != LookupIterator::ACCESSOR as i32 {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        let length_acc = LookupIterator::GetAccessors(&raw const it_length);
        if !IsAccessorPair(length_acc.op_deref()) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
        let length_pair = Cast_AccessorPair_Object_DirectHandle(length_acc, SourceLocation::CurrentIfDebug());
        // Try to get getter's FunctionTemplateInfo assuming it's a lazy accessor
        // pair.
        if IsFunctionTemplateInfo(AccessorPair::getter(length_pair.op_arrow().op_arrow().op_arrow())) {
            length_getter_template = direct_handle_FunctionTemplateInfo(
                Cast_0593(
                    AccessorPair::getter(length_pair.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        } else if IsJSFunction(AccessorPair::getter(length_pair.op_arrow().op_arrow().op_arrow())) {
            let length_getter = Cast_JSFunction_Object_Tagged(
                AccessorPair::getter(length_pair.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(length_getter.op_arrow()).op_arrow()) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
                );
            }
            length_getter_template = direct_handle_FunctionTemplateInfo(
                SharedFunctionInfo::api_func_data(JSFunction::shared(length_getter.op_arrow()).op_arrow()),
                isolate,
            );
        } else {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
            );
        }
    }
    // 3. Find the expected length getter from the interface's prototype's
    // template and check that it matches the length_getter_template.
    let constructor = DirectHandle_JSFunction::new_Tagged_JSFunction(
        Cast_JSFunction_Object_Tagged(
            Map::GetConstructor(map.op_arrow().op_arrow().op_arrow() as *const Map),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    let constructor_info = DirectHandle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo(
        SharedFunctionInfo::api_func_data(JSFunction::shared(constructor.op_arrow().op_arrow().op_arrow()).op_arrow()),
        isolate,
    );
    let proto_template_obj = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
        Tagged_Object::new_TaggedImpl_1_usize(
            FunctionTemplateInfo::GetPrototypeTemplate(constructor_info.op_arrow().op_arrow().op_arrow()).base.base,
        ),
        isolate,
    );
    let proto_template = Cast_8bd2(proto_template_obj, SourceLocation::CurrentIfDebug());
    let mut found_matching_length_getter: bool = false;
    let properties = Cast_ArrayList_607a(
        TemplateInfoWithProperties::property_list(
            proto_template.op_arrow().op_arrow().op_arrow() as *const TemplateInfoWithProperties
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
        let name = Cast_Name_Object_Tagged(
            TaggedArrayBase_ArrayList_Object_HeapObject::get(
                properties.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                i as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        i = i.wrapping_add(1);
        let intrinsic_marker_or_details = TaggedArrayBase_ArrayList_Object_HeapObject::get(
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
                i = i.wrapping_add(1);
            } else {
                // This is an accessor property.
                let getter = TaggedArrayBase_ArrayList_Object_HeapObject::get(
                    properties.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i as u32,
                );
                i = i.wrapping_add(1);
                i = i.wrapping_add(1);
                if name.base.base.op_eq_1_usize(length_string.op_deref().base.base) {
                    // Found "length" property, check if the getter template matches.
                    if getter.base.op_eq_1_usize(length_getter_template.op_deref().base.base) {
                        found_matching_length_getter = true;
                    }
                    break;
                }
            }
        } else {
            // This is an intrinsic data property.
            i = i.wrapping_add(2);
        }
    }
    if !found_matching_length_getter {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).false_value().base.base.base,
        );
    }
    // Fast path is still applicable, update validity cell.
    let proto_map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*prototype.op_arrow().op_arrow().op_arrow()).base.base),
        isolate,
    );
    let new_cell = DirectHandle_Object::new_Union_Smi_Cell(Map::GetOrCreatePrototypeChainValidityCell(
        proto_map,
        isolate,
        std::ptr::null_mut::<DirectHandle_PrototypeInfo>(),
    ));
    rt::check!(IsCell(new_cell.op_deref()), V8_Fatal, c"IsCell(*new_cell)");
    JSInterceptorMap::set_fast_case_validity_cell(
        map.op_arrow().op_arrow().op_arrow(),
        Cast_Cell_Object_Tagged(new_cell.op_deref(), SourceLocation::CurrentIfDebug()),
        UPDATE_WRITE_BARRIER,
    );
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base)
}
