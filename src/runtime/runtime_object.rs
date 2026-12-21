// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-object.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, nothing};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::flags::{DefineKeyedOwnPropertyInLiteralFlags, bitand_4};
use crate::src::base::logging::{check, check_eq_5, unreachable};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::base::vector::{Vector, vector_of_2};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, DefineKeyedOwnPropertyInLiteralFlag, IcCheckType, InlineCacheState, IsStaticFlag,
    LanguageMode, NewJSObjectType, PropertiesEnumerationMode, ShouldThrow, StoreOrigin, VariableMode, WhereToStart,
    is_private_method_or_accessor_variable_mode,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, assign_return_on_exception,
    maybe_return, maybe_return_null, return_failure_if_exception, return_failure_if_exception_detector,
    return_result_or_failure, return_result_or_failure_2, return_result_or_failure_5, throw_new_error,
    throw_new_error_return_failure,
};
use crate::src::execution::messages::ErrorUtils;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeObjectDirectHandle};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::api_callbacks::InterceptorInfo;
use crate::src::objects::casting::{CastTraitsImpl, CastTraitsImplUnion, cast, try_cast_direct_handle};
use crate::src::objects::cell::Cell;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, Dictionary, GlobalDictionary,
    GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::{
    ElementsKind, is_double_elements_kind, is_fast_packed_elements_kind, is_holey_elements_kind,
};
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::hash_table::{BaseShape, HashTable, MAX_CAPACITY};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_cell, is_function_template_info, is_js_array, is_js_function,
    is_js_function_heap_object, is_js_global_object, is_js_global_object_heap_object, is_js_global_proxy_heap_object,
    is_js_object, is_js_object_heap_object, is_js_receiver, is_name, is_shared_function_info, is_string, is_symbol,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_interceptor_map::JSInterceptorMap;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::keys::{GetKeysConversion, KeyAccumulator, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::{Name, Symbol, is_unique_name};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    CastTraitsJSReceiver, EnforceDefineSemantics, Object, PropertyNormalizationMode, WriteBarrierMode, is_callable,
    is_special_receiver_map,
};
use crate::src::objects::oddball::{Boolean, CastTraitsNull, Null, Undefined};
use crate::src::objects::oddball_predicates::{
    is_null, is_null_object, is_null_or_undefined, is_property_cell_hole_object, is_true_object, is_undefined,
    is_undefined_object,
};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, ENUMERABLE_STRINGS, NONE, PRIVATE_NAMES_ONLY, PropertyAttributes, PropertyConstness,
    PropertyDetails, PropertyFilter, PropertyKind, READ_ONLY, SKIP_SYMBOLS, property_attributes_from_int,
};
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo};
use crate::src::objects::union::{JSAny, JSPrototype, Number, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::SMI_TAG, include::v8_internal::SMI_TAG_MASK, src::objects::heap_object::is_array_list,
    src::objects::heap_object::is_context_heap_object, src::objects::heap_object::is_feedback_vector_heap_object,
    src::objects::heap_object::is_object_template_info, src::objects::map::is_js_interceptor_map,
    src::objects::templates::TemplateInfoWithProperties,
};

impl Runtime {
    pub unsafe fn get_object_property(
        isolate: Ptr<Isolate>,
        lookup_start_object: DirectHandle<JSAny, Handle<JSAny>>,
        key: DirectHandle<Object, Handle<Object>>,
        mut receiver: DirectHandle<JSAny, Handle<JSAny>>,
        is_found: Ptr<bool>,
    ) -> MaybeDirectHandle<Object> {
        if receiver.is_null() {
            receiver = lookup_start_object;
        }
        if is_null_or_undefined(lookup_start_object.deref().base) {
            ErrorUtils::throw_load_from_null_or_undefined(
                isolate,
                DirectHandle::from_direct_handle_js_any(lookup_start_object),
                MaybeDirectHandle::from_direct_handle_2(key),
            );
            return MaybeDirectHandle::new();
        }
        let mut success = false;
        rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, success.p()));
        if !success {
            return MaybeDirectHandle::new();
        }
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                receiver,
                *lookup_key,
                lookup_start_object,
                LookupIteratorConfiguration::DEFAULT
            )
        );
        let result = MaybeDirectHandle::from_maybe_handle(Object::get_property(it, false));
        if result.is_null() {
            return result;
        }
        if !is_found.is_null() {
            *is_found.m() = !matches!(it.state(), LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND)
                && !matches!(it.state(), LookupIteratorState::NOT_FOUND);
        }
        result
    }

    pub unsafe fn has_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<Object, Handle<Object>>,
        key: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        // Check that {object} is actually a receiver.
        if !is_js_receiver(object.deref_object()) {
            throw_new_error!(
                isolate,
                new_type_error_with_2_args_object_direct_handle_object(
                    MessageTemplate::InvalidInOperatorUse,
                    key,
                    object
                )
            );
        }
        let receiver = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(object);
        // Convert the {key} to a name.
        let mut name = <DirectHandle<Name>>::new();
        assign_return_on_exception!(name.p(), Object::to_name_direct_handle(isolate, key));
        // Lookup the {name} on {receiver}.
        let maybe = JSReceiver::has_property_isolate(isolate, receiver, name);
        if maybe.is_nothing() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(maybe.from_just()))
    }

    pub unsafe fn delete_object_property(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        key: DirectHandle<Object, Handle<Object>>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        let mut success = false;
        rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, success.p()));
        if !success {
            return nothing::<bool>();
        }
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(receiver),
                *lookup_key,
                LookupIteratorConfiguration::OWN
            )
        );
        JSReceiver::delete_property(it, language_mode)
    }
}

/// https://tc39.es/ecma262/#sec-object.keys
pub unsafe fn runtime_object_keys(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // https://tc39.es/ecma262/#sec-object.keys
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_keys_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_keys_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception!(
        isolate,
        receiver.p(),
        Object::to_object_object_direct_handle(isolate, object, Ptr::null())
    );
    // Collect the own keys for the {receiver}.
    let mut keys = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        keys.p(),
        KeyAccumulator::get_keys_isolate(
            isolate,
            receiver,
            KeyCollectionMode::OwnOnly,
            ENUMERABLE_STRINGS,
            GetKeysConversion::ConvertToString,
            false,
            false
        )
    );
    TaggedObject::from_tagged_impl(keys.deref().base.base)
}

/// https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
pub unsafe fn runtime_object_get_own_property_names(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_get_own_property_names_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_get_own_property_names_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception!(
        isolate,
        receiver.p(),
        Object::to_object_object_direct_handle(isolate, object, Ptr::null())
    );
    // Collect the own keys for the {receiver}.
    // TODO(v8:9401): We should extend the fast path of KeyAccumulator::get_keys to
    // also use fast path even when filter = SKIP_SYMBOLS.
    let mut keys = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        keys.p(),
        KeyAccumulator::get_keys_isolate(
            isolate,
            receiver,
            KeyCollectionMode::OwnOnly,
            SKIP_SYMBOLS,
            GetKeysConversion::ConvertToString,
            false,
            false
        )
    );
    TaggedObject::from_tagged_impl(keys.deref().base.base)
}

pub unsafe fn runtime_object_get_own_property_names_try_fast(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_get_own_property_names_try_fast_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_get_own_property_names_try_fast_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception!(
        isolate,
        receiver.p(),
        Object::to_object_object_direct_handle(isolate, object, Ptr::null())
    );
    let map = <DirectHandle<Map>>::with_object(receiver.map(), isolate);
    let nod = map.number_of_own_descriptors();
    let mut keys = <DirectHandle<FixedArray>>::new();
    if nod != 0 && map.number_of_enumerable_properties() == nod {
        assign_return_failure_on_exception_2!(
            isolate,
            keys.p(),
            KeyAccumulator::get_keys_isolate(
                isolate,
                receiver,
                KeyCollectionMode::OwnOnly,
                ENUMERABLE_STRINGS,
                GetKeysConversion::ConvertToString,
                false,
                false
            )
        );
    } else if !KeyAccumulator::get_keys_isolate(
        isolate,
        receiver,
        KeyCollectionMode::OwnOnly,
        SKIP_SYMBOLS,
        GetKeysConversion::ConvertToString,
        false,
        false,
    )
    .to_direct_handle_direct_handle_ptr(keys.p())
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(keys.deref().base.base)
}

/// ES6 19.1.3.2
pub unsafe fn runtime_object_has_own_property(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // ES6 19.1.3.2
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_has_own_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_has_own_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let property = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    // TODO(ishell): To improve performance, consider performing the to-string
    // conversion of {property} before calling into the runtime.
    let mut success = false;
    rt::local!(key = PropertyKey::construct_with_success_direct_handle(isolate, property, success.p()));
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    if is_js_receiver(object.deref().base) {
        let receiver = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(object);
        let maybe: Maybe<bool> = if key.is_element() {
            JSReceiver::has_own_property(isolate, receiver, key.index())
        } else {
            JSReceiver::has_own_property_name(isolate, receiver, key.name())
        };
        if maybe.is_nothing() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        rt::dcheck!(!isolate.has_exception());
        return TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).boolean_value(maybe.from_just()).base.base.base,
        );
    } else if is_string(object.deref().base) {
        return TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate)
                .boolean_value(if key.is_element() {
                    key.index() < cast::<String, JSAny, _, Tagged<String>>(object.deref()).length() as usize
                } else {
                    key.name().arrow().arrow().arrow().equals(Tagged::from_tagged_internalized_string(
                        ReadOnlyRoots::from_isolate(isolate).length_string(),
                    ))
                })
                .base
                .base
                .base,
        );
    } else if is_null_or_undefined(object.deref().base) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::UndefinedOrNullToObject));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
}

pub unsafe fn runtime_has_own_const_data_property(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_own_const_data_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_own_const_data_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let property = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let mut success = false;
    rt::local!(key = PropertyKey::construct_with_success_direct_handle(isolate, property, success.p()));
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if is_js_object(object.deref_object()) {
        let js_obj = cast::<JSObject, Object, _, DirectHandle<JSObject>>(object);
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::from_direct_handle_js_object(js_obj),
                *key,
                DirectHandle::from_direct_handle_js_object(js_obj),
                LookupIteratorConfiguration::OWN
            )
        );
        match it.state() {
            LookupIteratorState::NOT_FOUND => {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(false).base.base.base,
                );
            }
            LookupIteratorState::DATA => {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate)
                        .boolean_value(matches!(it.constness(), PropertyConstness::Const))
                        .base
                        .base
                        .base,
                );
            }
            LookupIteratorState::INTERCEPTOR
            | LookupIteratorState::TRANSITION
            | LookupIteratorState::ACCESS_CHECK
            | LookupIteratorState::JSPROXY
            | LookupIteratorState::WASM_OBJECT
            | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
            | LookupIteratorState::ACCESSOR
            | LookupIteratorState::MODULE_NAMESPACE => {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                );
            }
            LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                unreachable!();
            }
        }
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_is_dict_property_const_tracking_enabled(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_dict_property_const_tracking_enabled_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_dict_property_const_tracking_enabled_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(false).base.base.base)
}

pub unsafe fn runtime_add_dictionary_property(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_dictionary_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_dictionary_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(1));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    // DCHECK(is_unique_name(*name));
    let property_details = PropertyDetails::with_kind_and_constness(
        PropertyKind::Data,
        NONE,
        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
        0,
    );
    let mut dictionary = <DirectHandle<NameDictionary>>::with_object(receiver.property_dictionary(), isolate);
    assign_return_failure_on_exception!(
        isolate,
        dictionary.p(),
        BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
            { MAX_CAPACITY },
        >(isolate, dictionary, name, value, property_details, Ptr::null())
    );
    if name.is_interesting(isolate) {
        dictionary.set_may_have_interesting_properties(true);
    }
    receiver.set_properties(TaggedUnion::from_tagged(dictionary.deref()));
    value.deref_object()
}

pub unsafe fn runtime_add_private_brand(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_private_brand_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_private_brand_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 4);
    let receiver = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let brand = <DirectHandle<Symbol>>::from_handle(args.at::<Symbol, Handle_2<Symbol>>(1));
    let mut context = <DirectHandle<Context>>::from_handle(args.at::<Context, Handle_2<Context>>(2));
    let mut depth = args.smi_value_at(3);
    // DCHECK(brand->is_any_private_name());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_direct_handle_symbol(brand),
            LookupIteratorConfiguration::OWN
        )
    );
    // InitializeInstanceElements ( O, constructor )
    // 1. Let methods be the value of constructor.[[PrivateMethods]].
    // 2. If methods is not empty, then
    //   a. If the host is a web browser, then
    //     i. Perform ? HostEnsureCanAddPrivateElement(O).
    //   b. If ? IsExtensible(O) is false, throw a TypeError exception.
    //   c. For each PrivateElement method of methods, do
    //     i. Perform ? PrivateMethodOrAccessorAdd(O, method).
    maybe_return!(
        JSReceiver::check_private_name_store(it, true),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    let attributes = DONT_ENUM | DONT_DELETE | READ_ONLY;
    // Look for the context in |depth| in the context chain to store it
    // in the instance with the brand variable as key, which is needed by
    // the debugger for retrieving names of private methods.
    rt::dcheck!(depth >= 0);
    while depth > 0 {
        context = direct_handle_tagged::<Context, _, Handle_2<Context>>(
            cast::<Context, Object, _, Tagged<Context>>(context.get_no_cell(ContextField::PREVIOUS_INDEX as i32)),
            isolate,
        );
        depth -= 1;
    }
    // DCHECK_EQ(context->scope_info()->scope_type(), ScopeType::CLASS_SCOPE);
    let added_brand = Object::add_data_property(
        it,
        DirectHandle::<Object, Handle<Object>>::from_direct_handle_context(context),
        attributes,
        just(ShouldThrow::ThrowOnError),
        StoreOrigin::MaybeKeyed,
        EnforceDefineSemantics::Set,
    );
    if added_brand.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(receiver.deref().base.base)
}

/// ES6 section 19.1.2.2 Object.create ( O [ , Properties ] )
/// TODO(verwaest): Support the common cases with precached map directly in
/// an Object.create stub.
pub unsafe fn runtime_object_create(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // ES6 section 19.1.2.2 Object.create ( O [ , Properties ] )
    // TODO(verwaest): Support the common cases with precached map directly in
    // an Object.create stub.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_create_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_create_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_prototype = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let properties = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let mut obj = <DirectHandle<JSObject>>::new();
    // 1. If Type(O) is neither Object nor Null, throw a TypeError exception.
    let mut prototype = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
    if !try_cast_direct_handle::<
        _,
        _,
        _,
        _,
        TaggedObject,
        CastTraitsImplUnion<JSPrototype>,
        (),
        CastTraitsImpl<JSReceiver>,
        CastTraitsJSReceiver,
        CastTraitsImpl<Null>,
        CastTraitsNull,
    >(maybe_prototype, prototype.p())
    {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::ProtoObjectOrNull, maybe_prototype)
        );
    }
    // 2. Let obj be ObjectCreate(O).
    assign_return_failure_on_exception!(isolate, obj.p(), JSObject::object_create(isolate, prototype));
    // 3. If Properties is not undefined, then
    if !is_undefined_object(properties.deref_object()) {
        // a. Return ? ObjectDefineProperties(obj, Properties).
        // Define the properties if properties was specified and is not undefined.
        return_result_or_failure!(
            isolate,
            JSReceiver::define_properties(isolate, DirectHandle::from_direct_handle_js_object(obj), properties)
        );
    }
    // 4. Return obj.
    TaggedObject::from_tagged_impl(obj.deref().base.base)
}

impl Runtime {
    pub unsafe fn set_object_property_js_any(
        isolate: Ptr<Isolate>,
        lookup_start_obj: DirectHandle<JSAny, Handle<JSAny>>,
        key: DirectHandle<Object, Handle<Object>>,
        value: DirectHandle<Object, Handle<Object>>,
        maybe_receiver: MaybeDirectHandle<JSAny>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> MaybeDirectHandle<Object> {
        let mut receiver = DirectHandle::<JSAny, Handle<JSAny>>::new();
        if !maybe_receiver.to_handle_direct_handle_ptr(receiver.p()) {
            receiver = lookup_start_obj;
        }
        if is_null_or_undefined(lookup_start_obj.deref().base) {
            let maybe_property = Object::no_side_effects_to_maybe_string(isolate, key);
            let mut property_name = <DirectHandle<String>>::new();
            if maybe_property.to_handle(property_name.p()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_2_args_string_direct_handle_js_any(
                        MessageTemplate::NonObjectPropertyStoreWithProperty,
                        lookup_start_obj,
                        property_name
                    )
                );
            } else {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_js_any_direct_handle(
                        MessageTemplate::NonObjectPropertyStore,
                        lookup_start_obj
                    )
                );
            }
        }
        // Check if the given key is an array index.
        let mut success = false;
        rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, success.p()));
        if !success {
            return MaybeDirectHandle::new();
        }
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                receiver,
                *lookup_key,
                lookup_start_obj,
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if is_symbol(key.deref_object())
            && cast::<Symbol, Object, _, Tagged<Symbol>>(key.deref_object()).is_any_private_name()
        {
            let can_store = JSReceiver::check_private_name_store(it, false);
            maybe_return_null!(can_store);
            if !can_store.from_just() {
                return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
            }
        }
        maybe_return_null!(Object::set_property(it, value, store_origin, should_throw));
        MaybeDirectHandle::from_direct_handle_2(value)
    }

    pub unsafe fn set_object_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        key: DirectHandle<Object, Handle<Object>>,
        value: DirectHandle<Object, Handle<Object>>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> MaybeDirectHandle<Object> {
        Self::set_object_property_js_any(
            isolate,
            object,
            key,
            value,
            MaybeDirectHandle::from_direct_handle_2(object),
            store_origin,
            should_throw,
        )
    }

    pub unsafe fn define_object_own_property(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        key: DirectHandle<Object, Handle<Object>>,
        value: DirectHandle<Object, Handle<Object>>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Object> {
        if is_null_or_undefined(object.deref().base) {
            let maybe_property = Object::no_side_effects_to_maybe_string(isolate, key);
            let mut property_name = <DirectHandle<String>>::new();
            if maybe_property.to_handle(property_name.p()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_2_args_string_direct_handle_js_any(
                        MessageTemplate::NonObjectPropertyStoreWithProperty,
                        object,
                        property_name
                    )
                );
            } else {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_js_any_direct_handle(MessageTemplate::NonObjectPropertyStore, object)
                );
            }
        }
        // Check if the given key is an array index.
        let mut success = false;
        rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, success.p()));
        if !success {
            return MaybeDirectHandle::new();
        }
        if is_symbol(key.deref_object())
            && cast::<Symbol, Object, _, Tagged<Symbol>>(key.deref_object()).is_any_private_name()
        {
            rt::local!(
                it = LookupIterator::construct_with_key(isolate, object, *lookup_key, LookupIteratorConfiguration::OWN)
            );
            let can_store = JSReceiver::check_private_name_store(it, true);
            maybe_return_null!(can_store);
            // If the state is ACCESS_CHECK, the faliled access check callback
            // is configured but it did't throw.
            // DCHECK_IMPLIES(it.is_found(), it.state() == LookupIterator::ACCESS_CHECK && !can_store.from_just());
            if !can_store.from_just() {
                return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
            }
            maybe_return_null!(JSReceiver::add_private_field(it, value, nothing::<ShouldThrow>()));
        } else if JSReceiver::create_data_property_js_any(isolate, object, *lookup_key, value, nothing::<ShouldThrow>())
            .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle_2(value)
    }
}

pub unsafe fn runtime_internal_set_prototype(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_internal_set_prototype_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_internal_set_prototype_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let obj = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let prototype = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    maybe_return!(
        JSReceiver::set_prototype(isolate, obj, prototype, false, ShouldThrow::ThrowOnError),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(obj.deref().base.base)
}

pub unsafe fn runtime_optimize_object_for_adding_multiple_properties(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_optimize_object_for_adding_multiple_properties_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_object_for_adding_multiple_properties_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let properties = args.smi_value_at(1);
    // Conservative upper limit to prevent fuzz tests from going OOM.
    if properties > 100000 {
        return isolate.throw_illegal_operation();
    }
    if object.has_fast_properties() && !is_js_global_proxy_heap_object(object.deref().base) {
        JSObject::normalize_properties(
            isolate,
            object,
            PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
            properties,
            c"OptimizeForAdding".p(),
        );
    }
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_object_values(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_values_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_values_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let mut values = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception!(
        isolate,
        values.p(),
        JSReceiver::get_own_values(isolate, receiver, ENUMERABLE_STRINGS, true)
    );
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(values),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_object_values_skip_fast_path(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_values_skip_fast_path_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_values_skip_fast_path_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let mut value = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception!(
        isolate,
        value.p(),
        JSReceiver::get_own_values(isolate, receiver, ENUMERABLE_STRINGS, false)
    );
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(value),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_object_entries(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_entries_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_entries_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let mut entries = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception!(
        isolate,
        entries.p(),
        JSReceiver::get_own_entries(isolate, receiver, ENUMERABLE_STRINGS, true)
    );
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(entries),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_object_entries_skip_fast_path(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_entries_skip_fast_path_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_entries_skip_fast_path_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let mut entries = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception!(
        isolate,
        entries.p(),
        JSReceiver::get_own_entries(isolate, receiver, ENUMERABLE_STRINGS, false)
    );
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(entries),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_object_is_extensible(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_is_extensible_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_is_extensible_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let result: Maybe<bool> = if is_js_receiver(object.deref_object()) {
        JSReceiver::is_extensible(isolate, cast::<JSReceiver, Object, _, _>(object))
    } else {
        just(false)
    };
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_js_receiver_prevent_extensions_throw(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_prevent_extensions_throw_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_prevent_extensions_throw_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    maybe_return!(
        JSReceiver::prevent_extensions(
            isolate,
            cast::<JSReceiver, JSReceiver, _, _>(object),
            ShouldThrow::ThrowOnError
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_js_receiver_prevent_extensions_dont_throw(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_prevent_extensions_dont_throw_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_prevent_extensions_dont_throw_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let result =
        JSReceiver::prevent_extensions(isolate, cast::<JSReceiver, JSReceiver, _, _>(object), ShouldThrow::DontThrow);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result.from_just()).deref().base.base)
}

pub unsafe fn runtime_js_receiver_get_prototype_of(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_get_prototype_of_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_get_prototype_of_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let mut result = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
    if !JSReceiver::get_prototype(isolate, receiver).to_direct_handle_ptr(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref_2().base.base);
}

pub unsafe fn runtime_js_receiver_set_prototype_of_throw(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_set_prototype_of_throw_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_set_prototype_of_throw_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let proto = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    maybe_return!(
        JSReceiver::set_prototype(isolate, object, proto, true, ShouldThrow::ThrowOnError),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_js_receiver_set_prototype_of_dont_throw(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_set_prototype_of_dont_throw_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_set_prototype_of_dont_throw_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let proto = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let result = JSReceiver::set_prototype(isolate, object, proto, true, ShouldThrow::DontThrow);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result.from_just()).deref().base.base)
}

pub unsafe fn runtime_get_property(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK(args.length() == 3 || args.length() == 2);
    let lookup_start_obj = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let mut key_obj = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let mut receiver_obj = lookup_start_obj;
    if args.length() == 3 {
        receiver_obj = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(2));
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
    if is_string(key_obj.deref_object())
        && cast::<String, Object, _, Tagged<String>>(key_obj.deref_object()).as_array_index(index.p())
    {
        key_obj = DirectHandle::<Object, Handle<Object>>::from_handle_number(
            isolate.factory().new_number_from_uint_young(index),
        );
    }
    if is_js_object(lookup_start_obj.deref().base) {
        let lookup_start_object = cast::<JSObject, JSAny, _, DirectHandle<JSObject>>(lookup_start_obj);
        if is_name(key_obj.deref_object())
            && (!is_special_receiver_map(lookup_start_object.map())
                || (is_js_global_object(lookup_start_obj.deref().base)
                    && !lookup_start_object.map().has_named_interceptor()))
        {
            let mut key = cast::<Name, Object, _, DirectHandle<Name>>(key_obj);
            key = isolate.factory().internalize_name_name_2(key);
            key_obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(key);
            if is_js_global_object_heap_object(lookup_start_object.deref().base) {
                check!(
                    !lookup_start_object.map().is_access_check_needed(),
                    c"!lookup_start_object->map()->is_access_check_needed()"
                );
                // Attempt dictionary lookup.
                let dictionary =
                    cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(lookup_start_object.deref())
                        .global_dictionary(ACQUIRE_LOAD);
                let entry = dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, GlobalDictionaryShape, BaseNameDictionaryShape>(isolate, key);
                if entry.is_found() {
                    let cell = dictionary.cell_at(entry);
                    if matches!(cell.property_details().kind(), PropertyKind::Data) {
                        let value = cell.value();
                        if !is_property_cell_hole_object(value) {
                            return value;
                        }
                        // If value is the hole (meaning, absent) do the general lookup.
                    }
                }
            } else if !lookup_start_object.has_fast_properties() {
                // Attempt dictionary lookup.
                let dictionary = lookup_start_object.property_dictionary();
                let entry = dictionary.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, key);
                if entry.is_found() && matches!(dictionary.details_at_name_dictionary(entry).kind(), PropertyKind::Data)
                {
                    let val = dictionary.value_at(entry);
                    if !is_shared_function_info(val) {
                        return val;
                    }
                }
            }
        } else if is_smi_object(key_obj.deref_object()) {
            // JSObject without a name key. If the key is a Smi, check for a
            // definite out-of-bounds access to elements, which is a strong indicator
            // that subsequent accesses will also call the runtime. Proactively
            // transition elements to FAST_*_ELEMENTS to avoid excessive boxing of
            // doubles for those future calls in the case that the elements would
            // become PACKED_DOUBLE_ELEMENTS.
            let mut elements_kind = lookup_start_object.get_elements_kind();
            if is_double_elements_kind(elements_kind) {
                if Smi::to_int(key_obj.deref_object())
                    >= *Ptr::to(&mut lookup_start_object.elements().ulength()).value_move() as i32
                {
                    elements_kind = if is_holey_elements_kind(elements_kind) {
                        ElementsKind::HOLEY_ELEMENTS
                    } else {
                        ElementsKind::PACKED_ELEMENTS
                    };
                    JSObject::transition_elements_kind(isolate, lookup_start_object, elements_kind);
                }
                // DCHECK(is_smi_or_object_elements_kind(elements_kind) || !IsFastElementsKind(elements_kind));
            }
        }
    } else if is_string(lookup_start_obj.deref().base) && is_smi_object(key_obj.deref_object()) {
        // Fast case for string indexing using [] with a smi index.
        let str_ = cast::<String, JSAny, _, DirectHandle<String>>(lookup_start_obj);
        let smi_index = cast::<Smi, Object, _, TaggedSmi>(key_obj.deref_object()).value() as u32;
        if smi_index < str_.length() {
            let factory = isolate.factory();
            return TaggedObject::from_tagged_impl(
                factory
                    .lookup_single_character_string_from_code(
                        String::flatten_isolate_string_direct_handle(isolate, str_, AllocationType::Young)
                            .get(smi_index),
                    )
                    .deref()
                    .base
                    .base,
            );
        }
    }
    // Fall back to get_object_property.
    return_result_or_failure_2!(
        result,
        isolate,
        Runtime::get_object_property(isolate, lookup_start_obj, key_obj, receiver_obj, Ptr::null())
    );
}

pub unsafe fn runtime_set_keyed_property(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_keyed_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_keyed_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    return_result_or_failure!(
        isolate,
        Runtime::set_object_property(isolate, object, key, value, StoreOrigin::MaybeKeyed, nothing::<ShouldThrow>())
    );
}

pub unsafe fn runtime_define_object_own_property(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_object_own_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_object_own_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    return_result_or_failure!(
        isolate,
        Runtime::define_object_own_property(isolate, object, key, value, StoreOrigin::MaybeKeyed)
    );
}

pub unsafe fn runtime_set_named_property(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_named_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_named_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let object = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    return_result_or_failure!(
        isolate,
        Runtime::set_object_property(isolate, object, key, value, StoreOrigin::Named, nothing::<ShouldThrow>())
    );
}

/// ES6 section 12.5.4.
pub unsafe fn delete_property(
    isolate: Ptr<Isolate>,
    object: DirectHandle<Object, Handle<Object>>,
    key: DirectHandle<Object, Handle<Object>>,
    language_mode: LanguageMode,
) -> TaggedObject {
    let mut receiver = <DirectHandle<JSReceiver>>::new();
    assign_return_failure_on_exception!(
        isolate,
        receiver.p(),
        Object::to_object_object_direct_handle(isolate, object, Ptr::null())
    );
    let result = Runtime::delete_object_property(isolate, receiver, key, language_mode);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_delete_property(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_delete_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_delete_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let language_mode = args.smi_value_at(2);
    delete_property(isolate, object, key, LanguageMode::from_raw((language_mode != 0) as u8))
}

pub unsafe fn runtime_shrink_name_dictionary(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shrink_name_dictionary_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_shrink_name_dictionary_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let dictionary =
        <DirectHandle<NameDictionary>>::from_handle(args.at::<NameDictionary, Handle_2<NameDictionary>>(0));
    TaggedObject::from_tagged_impl(
        Dictionary::<NameDictionary, NameDictionaryShape>::shrink(isolate, dictionary).deref().base.base,
    )
}

pub unsafe fn runtime_shrink_swiss_name_dictionary(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shrink_swiss_name_dictionary_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_shrink_swiss_name_dictionary_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let dictionary = <DirectHandle<SwissNameDictionary>>::from_handle(
        args.at::<SwissNameDictionary, Handle_2<SwissNameDictionary>>(0),
    );
    TaggedObject::from_tagged_impl(SwissNameDictionary::shrink_direct_handle(isolate, dictionary).deref().base.base)
}

/// ES6 section 12.9.3, operator in.
pub unsafe fn runtime_has_property(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // ES6 section 12.9.3, operator in.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    // Check that {object} is actually a receiver.
    if !is_js_receiver(object.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_direct_handle_object(MessageTemplate::InvalidInOperatorUse, key, object)
        );
    }
    let receiver = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(object);
    // Convert the {key} to a name.
    let mut name = <DirectHandle<Name>>::new();
    assign_return_failure_on_exception!(isolate, name.p(), Object::to_name_direct_handle(isolate, key));
    // Lookup the {name} on {receiver}.
    let maybe = JSReceiver::has_property_isolate(isolate, receiver, name);
    if maybe.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(maybe.from_just()).base.base.base)
}

pub unsafe fn runtime_get_own_property_keys(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_own_property_keys_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_own_property_keys_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let filter_value = args.smi_value_at(1);
    let filter = filter_value as PropertyFilter;
    let mut keys = <DirectHandle<FixedArray>>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        keys.p(),
        KeyAccumulator::get_keys_isolate(
            isolate,
            object,
            KeyCollectionMode::OwnOnly,
            filter,
            GetKeysConversion::ConvertToString,
            false,
            false
        )
    );
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_array_with_elements(
                DirectHandle::from_direct_handle_fixed_array(keys),
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                AllocationType::Young,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_to_fast_properties(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_fast_properties_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_fast_properties_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    if is_js_object(object.deref_object()) && !is_js_global_object(object.deref_object()) {
        JSObject::migrate_slow_to_fast(cast::<JSObject, Object, _, _>(object), 0, c"RuntimeToFastProperties".p());
    }
    object.deref_object()
}

pub unsafe fn runtime_allocate_heap_number(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allocate_heap_number_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_allocate_heap_number_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    TaggedObject::from_tagged_impl(isolate.factory().new_heap_number_young(0.0).deref().base.base)
}

pub unsafe fn runtime_new_object(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_object_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let target = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let new_target = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(1));
    return_result_or_failure!(
        isolate,
        JSObject::make(
            target,
            new_target,
            DirectHandle::from_handle(Handle_2::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper
        ),
        JSObject
    );
}

pub unsafe fn runtime_get_derived_map(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_derived_map_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_derived_map_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let target = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let new_target = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(1));
    let rab_gsab = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    if is_true_object(rab_gsab.deref_object()) {
        let mut result = <DirectHandle<Map>>::new();
        if !JSFunction::get_derived_rab_gsab_typed_array_map(isolate, target, new_target).to(result.p()) {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        rt::dcheck!(!isolate.has_exception());
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    } else {
        return_result_or_failure!(isolate, JSFunction::get_derived_map(isolate, target, new_target), Map);
    }
}

pub unsafe fn runtime_complete_inobject_slack_tracking_for_map(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_complete_inobject_slack_tracking_for_map_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_complete_inobject_slack_tracking_for_map_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let initial_map = <DirectHandle<Map>>::from_handle(args.at::<Map, Handle_2<Map>>(0));
    MapUpdater::complete_inobject_slack_tracking(isolate, initial_map.deref());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_try_migrate_instance(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_try_migrate_instance_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_try_migrate_instance_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let js_object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    // It could have been a DCHECK but we call this function directly from tests.
    if !js_object.map().is_deprecated() {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    // This call must not cause lazy deopts, because it's called from deferred
    // code where we can't handle lazy deopts for lack of a suitable bailout
    // ID. So we just try migration and signal failure if necessary,
    // which will also trigger a deopt.
    if !JSObject::try_migrate_instance(isolate, js_object) {
        return TaggedObject::from_tagged_impl(Smi::zero().base);
    }
    TaggedObject::from_tagged_impl(js_object.deref().base.base)
}

pub unsafe fn runtime_try_migrate_instance_and_mark_map_as_migration_target(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_try_migrate_instance_and_mark_map_as_migration_target_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_try_migrate_instance_and_mark_map_as_migration_target_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let js_object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    // DCHECK(js_object->map()->is_deprecated());
    if !JSObject::try_migrate_instance(isolate, js_object) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    js_object.map().set_is_migration_target(true);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn is_valid_accessor(isolate: Ptr<Isolate>, obj: DirectHandle<Object, Handle<Object>>) -> bool {
    is_null_or_undefined(obj.deref_object()) || is_callable(obj.deref_object())
}

/// Implements part of 8.12.9 define_own_property.
/// There are 3 cases that lead here:
/// Step 4b - define a new accessor property.
/// Steps 9c & 12 - replace an existing data property with an accessor property.
/// Step 12 - update an existing accessor property with an accessor or generic
///           descriptor.
pub unsafe fn runtime_define_accessor_property_unchecked(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Implements part of 8.12.9 define_own_property.
    // There are 3 cases that lead here:
    // Step 4b - define a new accessor property.
    // Steps 9c & 12 - replace an existing data property with an accessor property.
    // Step 12 - update an existing accessor property with an accessor or generic
    //           descriptor.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_accessor_property_unchecked_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_accessor_property_unchecked_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let obj = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    check!(!is_null(obj.deref().base), c"!IsNull(*obj)");
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(1));
    let getter = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    check!(is_valid_accessor(isolate, getter), c"IsValidAccessor(isolate, getter)");
    let setter = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(3));
    check!(is_valid_accessor(isolate, setter), c"IsValidAccessor(isolate, setter)");
    let attrs = property_attributes_from_int(args.smi_value_at(4));
    if JSObject::define_own_accessor_ignore_attributes_js_object(obj, name, getter, setter, attrs).is_empty() {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_function_name(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_function_name_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_function_name_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(1));
    rt::dcheck!(is_js_function(value.deref_object()));
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(value);
    // DCHECK(!function->shared()->has_shared_name());
    <DirectHandle<Map>>::with_object(function.map(), isolate);
    if !JSFunction::set_name(
        isolate,
        function,
        name,
        DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
    ) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Class constructors do not reserve in-object space for name field.
    // DCHECK_IMPLIES(!is_class_constructor(function->shared()->kind()), *function_map == function->map());
    value.deref_object()
}

pub unsafe fn runtime_define_keyed_own_property_in_literal(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_keyed_own_property_in_literal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_keyed_own_property_in_literal_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let object = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let name = args.at::<Object, Handle<Object>>(1);
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let flag = args.smi_value_at(3);
    let maybe_vector = args.at::<HeapObject, Handle_2<HeapObject>>(4);
    if !is_undefined(maybe_vector.deref_heap_object()) {
        let index = args.tagged_index_value_at(5);
        rt::dcheck!(is_name(name.deref_object()));
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        let vector = cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(maybe_vector);
        rt::local!(nexus = FeedbackNexus::construct(isolate, vector, FeedbackVector::to_slot(index as isize)));
        if matches!(nexus.ic_state(), InlineCacheState::UNINITIALIZED) {
            if is_unique_name(name.deref_object()) {
                nexus.configure_monomorphic(
                    DirectHandle::from_handle(cast::<Name, Object, _, Handle_2<Name>>(name)),
                    direct_handle_tagged(object.map(), isolate),
                    Ptr::to(&mut MaybeObjectDirectHandle::new()),
                );
            } else {
                nexus.configure_megamorphic_with_property_type(IcCheckType::Property);
            }
        } else if matches!(nexus.ic_state(), InlineCacheState::MONOMORPHIC) {
            if nexus.get_first_map().base.base.ne(object.map().base.base)
                || nexus.get_name().base.base.ne(name.deref_object().base)
            {
                nexus.configure_megamorphic_with_property_type(IcCheckType::Property);
            }
        }
    }
    let flags = DefineKeyedOwnPropertyInLiteralFlags::with_mask(flag);
    if bitand_4(flags, DefineKeyedOwnPropertyInLiteralFlag::SetFunctionName).to_mask_type() != 0 {
        rt::dcheck!(is_name(name.deref_object()));
        rt::dcheck!(is_js_function(value.deref_object()));
        let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(value);
        // DCHECK(!function->shared()->has_shared_name());
        <DirectHandle<Map>>::with_object(function.map(), isolate);
        if !JSFunction::set_name(
            isolate,
            function,
            DirectHandle::from_handle(cast::<Name, Object, _, Handle_2<Name>>(name)),
            DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
        ) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // Class constructors do not reserve in-object space for name field.
        // DCHECK_IMPLIES(!is_class_constructor(function->shared()->kind()), *function_map == function->map());
    }
    rt::local!(PropertyKey, key = PropertyKey::construct::<Object, Handle<Object>>(isolate, name));
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(object),
            *key,
            DirectHandle::from_direct_handle_js_receiver(object),
            LookupIteratorConfiguration::OWN
        )
    );
    JSObject::define_own_property_ignore_attributes_object(
        it,
        value,
        NONE,
        just(ShouldThrow::DontThrow),
        AccessorInfoHandling::DONT_FORCE_FIELD,
        EnforceDefineSemantics::Set,
        StoreOrigin::Named,
        MaybeDirectHandle::new(),
    );
    // Cannot fail since this should only be called when
    // creating an object literal.
    return_failure_if_exception!(isolate);
    // DCHECK(result.is_just());
    // Return the value so that
    // BaselineCompiler::visit_define_keyed_own_property_in_literal doesn't have to
    // save the accumulator.
    value.deref_object()
}

pub unsafe fn runtime_has_fast_packed_elements(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fast_packed_elements_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_fast_packed_elements_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let obj = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(is_fast_packed_elements_kind(obj.map().elements_kind()))
            .base
            .base
            .base,
    )
}

pub unsafe fn runtime_is_js_receiver(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_js_receiver_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_js_receiver_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(is_js_receiver(obj)).base.base.base,
    )
}

pub unsafe fn runtime_get_function_name(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_function_name_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_function_name_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    TaggedObject::from_tagged_impl(JSFunction::get_name(isolate, function).deref().base.base)
}

pub unsafe fn runtime_define_getter_property_unchecked(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_getter_property_unchecked_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_getter_property_unchecked_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(1));
    let getter = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(2));
    let attrs = property_attributes_from_int(args.smi_value_at(3));
    if cast::<String, String, _, Tagged<String>>(getter.shared().name()).length() == 0 {
        let getter_map = <DirectHandle<Map>>::with_object(getter.map(), isolate);
        if !JSFunction::set_name(
            isolate,
            getter,
            name,
            DirectHandle::from_handle_internalized_string(isolate.factory().get_string()),
        ) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        check_eq_5!(getter_map.deref(), getter.map(), c"*getter_map == getter->map()");
    }
    if JSObject::define_own_accessor_ignore_attributes_js_object(
        object,
        name,
        DirectHandle::from_direct_handle_js_function(getter),
        DirectHandle::from_handle_null(isolate.factory().null_value()),
        attrs,
    )
    .is_empty()
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_data_properties(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_data_properties_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_data_properties_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let target = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let source = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    // 2. If source is undefined or null, let keys be an empty List.
    if is_undefined_object(source.deref_object()) || is_null_object(source.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    maybe_return!(
        JSReceiver::set_or_copy_data_properties(
            isolate,
            target,
            source,
            PropertiesEnumerationMode::EnumerationOrder,
            Vector::new(),
            true
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_copy_data_properties(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_copy_data_properties_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_copy_data_properties_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let target = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let source = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    // 2. If source is undefined or null, let keys be an empty List.
    if is_undefined_object(source.deref_object()) || is_null_object(source.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    maybe_return!(
        JSReceiver::set_or_copy_data_properties(
            isolate,
            DirectHandle::from_direct_handle_js_object(target),
            source,
            PropertiesEnumerationMode::PropertyAdditionOrder,
            Vector::new(),
            false
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_copy_data_properties_with_excluded_properties_on_stack(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_copy_data_properties_with_excluded_properties_on_stack_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_copy_data_properties_with_excluded_properties_on_stack_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let source = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let excluded_property_count = args.smi_value_at(1);
    // The excluded_property_base is passed as a raw stack pointer. This is safe
    // because the stack pointer is aligned, so it looks like a Smi to the GC.
    let excluded_property_base = Ptr::new(args.index(2).ptr() as *mut usize);
    rt::dcheck!((excluded_property_base.raw() as usize as u32 as isize & SMI_TAG_MASK) == SMI_TAG as isize);
    // Also make sure that the given base pointer points to to on-stack values.
    // If source is undefined or null, throw a non-coercible error.
    if is_null_or_undefined(source.deref_object()) {
        return ErrorUtils::throw_load_from_null_or_undefined(isolate, source, MaybeDirectHandle::new());
    }
    rt::scoped!(DirectHandleVector<Object, Handle<Object>>, excluded_properties = DirectHandleVector::<Object, Handle<Object>>::new_isolate(isolate, excluded_property_count as usize));
    for i in 0..excluded_property_count {
        // Because the excluded properties on stack is from high address
        // to low address, so we need to use sub
        let mut property = Handle::<Object>::with_location(excluded_property_base.offset((i as isize).wrapping_neg()));
        let mut property_num: u32 = 0;
        // We convert string to number if possible, in cases of computed
        // properties resolving to numbers, which would've been strings
        // instead because of our call to %ToName() in the desugaring for
        // computed properties.
        if is_string(property.deref_object())
            && cast::<String, Object, _, Tagged<String>>(property.deref_object()).as_array_index(property_num.p())
        {
            property = Handle::<Object>::from_handle_number(isolate.factory().new_number_from_uint_young(property_num));
        }
        *excluded_properties.index_mut(i as usize).m() = DirectHandle::from_handle(property);
    }
    let target = <DirectHandle<JSObject>>::from_handle(isolate.factory().new_js_object(
        DirectHandle::from_handle(isolate.object_function()),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    maybe_return!(
        JSReceiver::set_or_copy_data_properties(
            isolate,
            DirectHandle::from_direct_handle_js_object(target),
            source,
            PropertiesEnumerationMode::PropertyAdditionOrder,
            Vector::with_data(excluded_properties.data_mut(), excluded_properties.size()),
            false
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(target.deref().base.base)
}

pub unsafe fn runtime_define_setter_property_unchecked(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_setter_property_unchecked_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_setter_property_unchecked_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(1));
    let setter = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(2));
    let attrs = property_attributes_from_int(args.smi_value_at(3));
    if cast::<String, String, _, Tagged<String>>(setter.shared().name()).length() == 0 {
        let setter_map = <DirectHandle<Map>>::with_object(setter.map(), isolate);
        if !JSFunction::set_name(
            isolate,
            setter,
            name,
            DirectHandle::from_handle_internalized_string(isolate.factory().set_string_2()),
        ) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        check_eq_5!(setter_map.deref(), setter.map(), c"*setter_map == setter->map()");
    }
    if JSObject::define_own_accessor_ignore_attributes_js_object(
        object,
        name,
        DirectHandle::from_handle_null(isolate.factory().null_value()),
        DirectHandle::from_direct_handle_js_function(setter),
        attrs,
    )
    .is_empty()
    {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_to_object(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_object_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering.
    unreachable!()
}

pub unsafe fn runtime_to_number(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_number_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_number_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let mut result = DirectHandle::<Number, Handle<Number>>::new();
    if !Object::to_number_object_direct_handle(isolate, input).to_direct_handle_ptr(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return result.deref().base;
}

pub unsafe fn runtime_to_numeric(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_numeric_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_numeric_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = args.at::<Object, Handle<Object>>(0);
    return_result_or_failure_5!(isolate, Object::to_numeric_handle(isolate, input));
}

pub unsafe fn runtime_to_length(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_length_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_length_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    return_result_or_failure_5!(isolate, Object::to_length(isolate, input));
}

pub unsafe fn runtime_to_string(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    return_result_or_failure_2!(isolate, Object::to_string_object_direct_handle(isolate, input));
}

pub unsafe fn runtime_to_name(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_name_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_name_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let mut result = <DirectHandle<Name>>::new();
    if !Object::to_name_direct_handle(isolate, input).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_has_in_prototype_chain(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_in_prototype_chain_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_in_prototype_chain_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let prototype = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    if !is_js_receiver(object.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let result = JSReceiver::has_in_prototype_chain(isolate, cast::<JSReceiver, Object, _, _>(object), prototype);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

/// ES6 section 7.4.7 CreateIterResultObject ( value, done )
pub unsafe fn runtime_create_iter_result_object(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // ES6 section 7.4.7 CreateIterResultObject ( value, done )
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_iter_result_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_iter_result_object_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let done = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_js_iterator_result(value, Object::boolean_value(done.deref_object(), isolate))
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_create_data_property(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_data_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_data_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let o = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let mut success = false;
    rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, success.p()));
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    maybe_return!(
        JSReceiver::create_data_property_property_key(isolate, o, *lookup_key, value, just(ShouldThrow::ThrowOnError)),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    value.deref_object()
}

pub unsafe fn runtime_set_own_property_ignore_attributes(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_own_property_ignore_attributes_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_own_property_ignore_attributes_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let o = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let key = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let attributes = args.smi_value_at(3);
    return_result_or_failure!(
        isolate,
        JSObject::set_own_property_ignore_attributes(
            o,
            DirectHandle::from_direct_handle(key),
            value,
            attributes as PropertyAttributes
        )
    );
}

/// Returns a PropertyDescriptorObject (property-descriptor-object.h)
pub unsafe fn runtime_get_own_property_descriptor_object(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // Returns a PropertyDescriptorObject (property-descriptor-object.h)
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_own_property_descriptor_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_own_property_descriptor_object_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(1));
    let mut desc = PropertyDescriptor::new();
    let found = JSReceiver::get_own_property_descriptor_isolate(
        isolate,
        object,
        DirectHandle::from_direct_handle_name(name),
        desc.p(),
    );
    maybe_return!(
        found,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    if !found.from_just() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(desc.to_property_descriptor_object(isolate).deref().base.base)
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrivateMemberType {
    PrivateField,
    PrivateAccessor,
    PrivateMethod,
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
        Self { type_: PrivateMemberType::PrivateField, brand_or_field_symbol: Handle::new(), value: Handle::new() }
    }
}

pub unsafe fn collect_private_methods_and_accessors_from_context(
    isolate: Ptr<Isolate>,
    context: DirectHandle<Context>,
    desc: DirectHandle<String>,
    brand: Handle<Object>,
    is_static_flag: IsStaticFlag,
    results: Ptr<vector<PrivateMember, allocator<PrivateMember>>>,
) {
    let scope_info = <DirectHandle<ScopeInfo>>::with_object(context.scope_info(), isolate);
    let mut lookup_result = rt::room!(VariableLookupResult);
    let context_index = scope_info.context_slot_index_with_lookup_result(desc.deref(), lookup_result.p());
    if context_index == -1
        || !is_private_method_or_accessor_variable_mode(lookup_result.mode)
        || lookup_result.is_static_flag != is_static_flag
    {
        return;
    }
    let slot_value = Handle::<Object>::with_object_object(context.get_no_cell(context_index), isolate);
    rt::dcheck!(
        !matches!(lookup_result.mode, VariableMode::PrivateMethod) || is_js_function(slot_value.deref_object())
    );
    rt::dcheck!(
        !!matches!(lookup_result.mode, VariableMode::PrivateMethod) || is_accessor_pair(slot_value.deref_object())
    );
    results.push_back(Ptr::to(&mut PrivateMember {
        type_: if matches!(lookup_result.mode, VariableMode::PrivateMethod) {
            PrivateMemberType::PrivateMethod
        } else {
            PrivateMemberType::PrivateAccessor
        },
        brand_or_field_symbol: brand,
        value: slot_value,
    }));
}

pub unsafe fn collect_private_members_from_receiver(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    desc: DirectHandle<String>,
    results: Ptr<vector<PrivateMember, allocator<PrivateMember>>>,
) -> Maybe<bool> {
    let key_filter = PRIVATE_NAMES_ONLY;
    let mut keys = <DirectHandle<FixedArray>>::new();
    if !KeyAccumulator::get_keys_isolate(
        isolate,
        receiver,
        KeyCollectionMode::OwnOnly,
        key_filter,
        GetKeysConversion::ConvertToString,
        false,
        false,
    )
    .to_direct_handle_direct_handle_ptr(keys.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    if is_js_function_heap_object(receiver.deref().base) {
        let func =
            Handle_2::with_object(cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(receiver.deref()), isolate);
        let shared = <DirectHandle<SharedFunctionInfo>>::with_object(func.shared(), isolate);
        if shared.is_class_constructor() && shared.has_static_private_methods_or_accessors() {
            let receiver_context = <DirectHandle<Context>>::with_object(
                cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(receiver.deref()).context(),
                isolate,
            );
            collect_private_methods_and_accessors_from_context(
                isolate,
                receiver_context,
                desc,
                Handle::from_handle(func),
                IsStaticFlag::Static,
                results,
            );
        }
    }
    let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
    for i in 0..keys_len {
        let obj_key = DirectHandle::<Object, Handle<Object>>::with_object_object(keys.get(i), isolate);
        let symbol = Handle_2::with_object(cast::<Symbol, Object, _, Tagged<Symbol>>(obj_key.deref_object()), isolate);
        check!(symbol.is_any_private_name(), c"symbol->is_any_private_name()");
        let mut value = Handle::<Object>::new();
        if !Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_handle_symbol(symbol),
        )
        .to_2(value.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if symbol.is_private_brand() {
            let value_context = <DirectHandle<Context>>::with_object(
                cast::<Context, Object, _, Tagged<Context>>(value.deref_object()),
                isolate,
            );
            collect_private_methods_and_accessors_from_context(
                isolate,
                value_context,
                desc,
                Handle::from_handle(symbol),
                IsStaticFlag::NotStatic,
                results,
            );
        } else {
            let symbol_desc = <DirectHandle<String>>::with_object(
                cast::<String, Union<String, Undefined>, _, Tagged<String>>(symbol.description()),
                isolate,
            );
            if symbol_desc.arrow().arrow().arrow().equals(desc.deref()) {
                results.push_back(Ptr::to(&mut PrivateMember {
                    type_: PrivateMemberType::PrivateField,
                    brand_or_field_symbol: Handle::from_handle(symbol),
                    value,
                }));
            }
        }
    }
    just(true)
}

pub unsafe fn find_private_members_from_receiver(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    desc: DirectHandle<String>,
    not_found_message: MessageTemplate,
    result: Ptr<PrivateMember>,
) -> Maybe<bool> {
    rt::scoped!(vector<PrivateMember, allocator<PrivateMember>>, results = vector::<PrivateMember, allocator<PrivateMember>>::new());
    maybe_return!(collect_private_members_from_receiver(isolate, receiver, desc, results.p()), nothing::<bool>());
    if results.empty() {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate.factory().new_error_with_args_string(not_found_message, desc).deref().base.base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    } else if results.size() > 1 {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_error_with_args_string(MessageTemplate::ConflictingPrivateName, desc)
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    *result.m() = *results.index_mut(0);
    just(true)
}

impl Runtime {
    pub unsafe fn has_private_member(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        rt::scoped!(vector<PrivateMember, allocator<PrivateMember>>, results = vector::<PrivateMember, allocator<PrivateMember>>::new());
        maybe_return_null!(collect_private_members_from_receiver(isolate, receiver, desc, results.p()));
        if results.size() > 1 {
            throw_new_error!(isolate, new_error_with_args_string(MessageTemplate::ConflictingPrivateName, desc));
        }
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(!results.empty()))
    }

    pub unsafe fn get_private_member(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        let mut result = PrivateMember::new();
        maybe_return_null!(find_private_members_from_receiver(
            isolate,
            receiver,
            desc,
            MessageTemplate::InvalidPrivateMemberRead,
            result.p()
        ));
        match result.type_ {
            PrivateMemberType::PrivateField | PrivateMemberType::PrivateMethod => {
                MaybeDirectHandle::<Object>::from_handle::<Object, _>(result.value)
            }
            PrivateMemberType::PrivateAccessor => {
                // The accessors are collected from the contexts, so there is no need to
                // perform brand checks.
                let pair = cast::<AccessorPair, Object, _, Handle_2<AccessorPair>>(result.value);
                if is_null_object(pair.getter()) {
                    throw_new_error!(
                        isolate,
                        new_error_with_args_string(MessageTemplate::InvalidPrivateGetterAccess, desc)
                    );
                }
                // DCHECK(is_js_function(pair->getter()));
                let getter = <DirectHandle<JSFunction>>::with_object(
                    cast::<JSFunction, Object, _, Tagged<JSFunction>>(pair.getter()),
                    isolate,
                );
                MaybeDirectHandle::from_maybe_handle(Execution::call(
                    isolate,
                    DirectHandle::from_direct_handle_js_function(getter),
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    Vector::new(),
                ))
            }
        }
    }

    pub unsafe fn set_private_member(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Object> {
        let mut result = PrivateMember::new();
        maybe_return_null!(find_private_members_from_receiver(
            isolate,
            receiver,
            desc,
            MessageTemplate::InvalidPrivateMemberRead,
            result.p()
        ));
        match result.type_ {
            PrivateMemberType::PrivateField => {
                let symbol = cast::<Symbol, Object, _, Handle_2<Symbol>>(result.brand_or_field_symbol);
                return MaybeDirectHandle::from_maybe_handle(Object::set_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    DirectHandle::from_handle_symbol(symbol),
                    value,
                    StoreOrigin::MaybeKeyed,
                    nothing::<ShouldThrow>(),
                ));
            }
            PrivateMemberType::PrivateMethod => {
                throw_new_error!(isolate, new_error_with_args_string(MessageTemplate::InvalidPrivateMethodWrite, desc));
            }
            PrivateMemberType::PrivateAccessor => {
                // The accessors are collected from the contexts, so there is no need to
                // perform brand checks.
                let pair = cast::<AccessorPair, Object, _, Handle_2<AccessorPair>>(result.value);
                if is_null_object(pair.setter()) {
                    throw_new_error!(
                        isolate,
                        new_error_with_args_string(MessageTemplate::InvalidPrivateSetterAccess, desc)
                    );
                }
                // DCHECK(is_js_function(pair->setter()));
                let mut args: [DirectHandle<Object, Handle<Object>>; 1] = [value];
                let setter = <DirectHandle<JSFunction>>::with_object(
                    cast::<JSFunction, Object, _, Tagged<JSFunction>>(pair.setter()),
                    isolate,
                );
                return MaybeDirectHandle::from_maybe_handle(Execution::call(
                    isolate,
                    DirectHandle::from_direct_handle_js_function(setter),
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    vector_of_2(args.p()).to_vector(),
                ));
            }
        }
    }
}

pub unsafe fn runtime_has_private_member(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_private_member_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_private_member_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    // DCHECK_EQ(args.length(), 2);
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let desc = args.at::<String, Handle_2<String>>(1);
    if is_js_receiver(receiver.deref_object()) {
        return_result_or_failure!(
            isolate,
            Runtime::has_private_member(
                isolate,
                cast::<JSReceiver, Object, _, _>(receiver),
                DirectHandle::from_handle(desc)
            )
        );
    }
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_2_args_object_direct_handle_string_handle(
            MessageTemplate::InvalidInOperatorUse,
            desc,
            receiver
        )
    );
}

pub unsafe fn runtime_get_private_member(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_private_member_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_private_member_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    // DCHECK_EQ(args.length(), 2);
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let desc = args.at::<String, Handle_2<String>>(1);
    if is_js_receiver(receiver.deref_object()) {
        return_result_or_failure!(
            isolate,
            Runtime::get_private_member(
                isolate,
                cast::<JSReceiver, Object, _, _>(receiver),
                DirectHandle::from_handle(desc)
            )
        );
    }
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_2_args_object_direct_handle_string_handle(
            MessageTemplate::NonObjectPrivateNameAccess,
            desc,
            receiver
        )
    );
}

pub unsafe fn runtime_set_private_member(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_private_member_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_private_member_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    // DCHECK_EQ(args.length(), 3);
    let receiver = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let desc = args.at::<String, Handle_2<String>>(1);
    if is_js_receiver(receiver.deref_object()) {
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
        return_result_or_failure!(
            isolate,
            Runtime::set_private_member(
                isolate,
                cast::<JSReceiver, Object, _, _>(receiver),
                DirectHandle::from_handle(desc),
                value
            )
        );
    }
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_2_args_object_direct_handle_string_handle(
            MessageTemplate::NonObjectPrivateNameAccess,
            desc,
            receiver
        )
    );
}

pub unsafe fn runtime_load_private_setter(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_private_setter_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_private_setter_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let pair = <DirectHandle<AccessorPair>>::from_handle(args.at::<AccessorPair, Handle_2<AccessorPair>>(0));
    // DCHECK(is_js_function(pair->setter()));
    pair.setter()
}

pub unsafe fn runtime_load_private_getter(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_private_getter_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_private_getter_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let pair = <DirectHandle<AccessorPair>>::from_handle(args.at::<AccessorPair, Handle_2<AccessorPair>>(0));
    // DCHECK(is_js_function(pair->getter()));
    pair.getter()
}

pub unsafe fn runtime_create_private_accessors(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_private_accessors_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_private_accessors_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 2);
    // DCHECK(is_null(args[0]) || is_js_function(args[0]));
    // DCHECK(is_null(args[1]) || is_js_function(args[1]));
    let pair = <DirectHandle<AccessorPair>>::from_handle(isolate.factory().new_accessor_pair());
    pair.set_components(args.index(0), args.index(1));
    TaggedObject::from_tagged_impl(pair.deref().base.base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_allocate(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_allocate_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_allocate_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let at_least_space_for = args.smi_value_at(0);
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .new_swiss_name_dictionary::<Isolate>(at_least_space_for as u32, AllocationType::Young)
            .deref()
            .base
            .base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_add(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_add_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_add_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = <DirectHandle<SwissNameDictionary>>::from_handle(
        args.at::<SwissNameDictionary, Handle_2<SwissNameDictionary>>(0),
    );
    let key = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(1));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(args.index(3)));
    // DCHECK(is_unique_name(*key));
    TaggedObject::from_tagged_impl(
        SwissNameDictionary::add_direct_handle(isolate, table, key, value, details, Ptr::null()).deref().base.base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_find_entry(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_find_entry_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_find_entry_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let key = cast::<Name, Object, _, Tagged<Name>>(args.index(1));
    let index = table.find_entry(isolate, TaggedObject::from_tagged_impl(key.base.base));
    TaggedObject::from_tagged_impl(
        Smi::from_int(if index.is_found() { index.as_int() } else { SwissNameDictionary::NOT_FOUND_SENTINEL }).base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_update(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_update_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_update_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    let value = args.index(2);
    table.value_at_put_internal_index(index, value);
    let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(args.index(3)));
    table.details_at_put_internal_index(index, details);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_delete(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_delete_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_delete_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = <DirectHandle<SwissNameDictionary>>::from_handle(
        args.at::<SwissNameDictionary, Handle_2<SwissNameDictionary>>(0),
    );
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    TaggedObject::from_tagged_impl(
        SwissNameDictionary::delete_entry_direct_handle(isolate, table, index).deref().base.base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_equals(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_equals_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_equals_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let other = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    TaggedObject::from_tagged_impl(Smi::from_int(table.equals_for_testing(other) as i32).base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_elements_count(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_elements_count_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_elements_count_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    TaggedObject::from_tagged_impl(Smi::from_int(table.number_of_elements() as i32).base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_key_at(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_key_at_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_key_at_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    table.key_at_internal_index(index)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_value_at(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_value_at_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_value_at_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    table.value_at(index)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_details_at(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_details_at_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_details_at_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    let d = table.details_at_internal_index(index);
    TaggedObject::from_tagged_impl(d.as_smi().base)
}

pub unsafe fn runtime_iterable_to_list_with_interceptor(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_iterable_to_list_with_interceptor_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_iterable_to_list_with_interceptor_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let holder = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    let interceptor = <DirectHandle<InterceptorInfo>>::with_object(
        cast::<JSInterceptorMap, Map, _, Tagged<JSInterceptorMap>>(holder.map()).indexed_interceptor(),
        isolate,
    );
    // DCHECK(interceptor->has_indexed_iterable_to_list());
    rt::object!(arguments = PropertyCallbackArguments::construct(isolate, holder.deref()));
    let result = arguments.call_indexed_iterable_to_list(isolate, interceptor);
    // An exception was thrown in the interceptor. Propagate.
    return_failure_if_exception_detector!(isolate);
    check!(is_js_array(result.deref().base), c"IsJSArray(*result)");
    // TODO(ishell): array with dictionary elements is likely too big to be
    // handled by spread operator anyway.
    check!(
        cast::<JSArray, JSAny, _, DirectHandle<JSArray>>(result).has_fast_elements(),
        c"Cast<JSArray>(result)->HasFastElements()"
    );
    result.deref().base
}

pub unsafe fn runtime_check_fast_iterable_to_list_prototype(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_fast_iterable_to_list_prototype_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_fast_iterable_to_list_prototype_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let holder = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(0));
    rt::dcheck!(is_js_interceptor_map(HeapObject::map(&holder)));
    let map = <DirectHandle<JSInterceptorMap>>::with_object(
        cast::<JSInterceptorMap, Map, _, Tagged<JSInterceptorMap>>(holder.map()),
        isolate,
    );
    // DCHECK(map->supports_fast_iterable_to_list());
    // The interceptor's prototype must be JSObject with
    // [Symbol.iterator] data property and "length" property accessor.
    if !is_js_object_heap_object(map.prototype().base) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let prototype = <DirectHandle<JSObject>>::with_object(
        cast::<JSObject, JSPrototype, _, Tagged<JSObject>>(map.prototype()),
        isolate,
    );
    // Switch prototype to fast mode in order to ensure that constness tracking
    // will invalidate the prototype's validity cell in case of modification.
    JSObject::make_prototypes_fast(
        DirectHandle::from_direct_handle_js_object(prototype),
        WhereToStart::StartAtReceiver,
        isolate,
    );
    // 1. Check if the prototype has expected [Symbol.iterator] property (kData
    // and kConst).
    {
        let iterator_symbol = <DirectHandle<Name>>::from_handle_symbol(isolate.factory().iterator_symbol());
        rt::local!(
            it_iterator = LookupIterator::construct(
                isolate,
                DirectHandle::from_direct_handle_js_object(prototype),
                iterator_symbol,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        if !matches!(it_iterator.state(), LookupIteratorState::DATA)
            || !matches!(it_iterator.constness(), PropertyConstness::Const)
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        let iterator_val = DirectHandle::<Object, Handle<Object>>::from_handle(LookupIterator::get_data_value(
            it_iterator.raw(),
            AllowAllocation::new(true),
        ));
        if !is_js_function(iterator_val.deref_object()) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        let iterator_func = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(iterator_val);
        if iterator_func.code(IsolateForSandbox::from_isolate(isolate)).builtin_id() != builtin::ArrayPrototypeValues {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
    }
    // 2. Check if the prototype has expected "length" property accessor.
    let length_string = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().length_string());
    let length_getter_template: DirectHandle<FunctionTemplateInfo> = {
        rt::local!(
            it_length = LookupIterator::construct(
                isolate,
                DirectHandle::from_direct_handle_js_object(prototype),
                DirectHandle::from_direct_handle(length_string),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        if !matches!(it_length.state(), LookupIteratorState::ACCESSOR) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        let length_acc = LookupIterator::get_accessors(it_length.raw());
        if !is_accessor_pair(length_acc.deref_object()) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        let length_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(length_acc);
        // Try to get getter's FunctionTemplateInfo assuming it's a lazy accessor
        // pair.
        if is_function_template_info(length_pair.getter()) {
            direct_handle_tagged::<FunctionTemplateInfo, _, Handle_2<FunctionTemplateInfo>>(
                cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(length_pair.getter()),
                isolate,
            )
        } else if is_js_function(length_pair.getter()) {
            let length_getter = cast::<JSFunction, Object, _, Tagged<JSFunction>>(length_pair.getter());
            if !length_getter.shared().is_api_function() {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base,
                );
            }
            direct_handle_tagged::<FunctionTemplateInfo, _, Handle_2<FunctionTemplateInfo>>(
                length_getter.shared().api_func_data(),
                isolate,
            )
        } else {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
    };
    // 3. Find the expected length getter from the interface's prototype's
    // template and check that it matches the length_getter_template.
    let constructor = <DirectHandle<JSFunction>>::with_object(
        cast::<JSFunction, Object, _, Tagged<JSFunction>>(map.get_constructor()),
        isolate,
    );
    // DCHECK(constructor->shared()->is_api_function());
    let constructor_info =
        <DirectHandle<FunctionTemplateInfo>>::with_object(constructor.shared().api_func_data(), isolate);
    let proto_template_obj = DirectHandle::<Object, Handle<Object>>::with_object_object(
        TaggedObject::from_tagged_impl(constructor_info.get_prototype_template().base.base),
        isolate,
    );
    rt::dcheck!(is_object_template_info(proto_template_obj.deref_object()));
    let proto_template = cast::<ObjectTemplateInfo, Object, _, DirectHandle<ObjectTemplateInfo>>(proto_template_obj);
    let mut found_matching_length_getter = false;
    rt::dcheck!(is_array_list(TemplateInfoWithProperties::property_list(&proto_template).base));
    let properties =
        cast::<ArrayList, Union<ArrayList, Undefined>, _, Tagged<ArrayList>>(proto_template.property_list());
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::add_data_property()/AddAccessorProperty() for details.
    let properties_length = properties.length();
    let mut i: i32 = 0;
    while i < properties_length {
        let name = cast::<Name, Object, _, Tagged<Name>>(properties.get(i as u32));
        i += 1;
        let intrinsic_marker_or_details = properties.get(i as u32);
        i = i.wrapping_add(1);
        if is_smi_object(intrinsic_marker_or_details) {
            let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(intrinsic_marker_or_details));
            if matches!(details.kind(), PropertyKind::Data) {
                // This is a data property.
                i = i.wrapping_add(1); // skip value
            } else {
                // This is an accessor property.
                let getter = properties.get(i as u32);
                i = i.wrapping_add(1);
                i = i.wrapping_add(1); // skip setter
                if name.base.base.eq(length_string.deref().base.base) {
                    // Found "length" property, check if the getter template matches.
                    if getter.eq(length_getter_template.deref().base.base) {
                        found_matching_length_getter = true;
                    }
                    break;
                }
            }
        } else {
            // This is an intrinsic data property.
            i = i.wrapping_add(2); // skip property details and property value
        }
        rt::dcheck!(i <= properties_length);
    }
    if !found_matching_length_getter {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    // Fast path is still applicable, update validity cell.
    let proto_map = <DirectHandle<Map>>::with_object(prototype.map(), isolate);
    let new_cell = DirectHandle::<Object, Handle<Object>>::from_handle_smi_union(
        Map::get_or_create_prototype_chain_validity_cell(proto_map, isolate, Ptr::null()),
    );
    check!(is_cell(new_cell.deref_object()), c"IsCell(*new_cell)");
    map.set_fast_case_validity_cell(
        cast::<Cell, Object, _, _>(new_cell.deref_object()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}
