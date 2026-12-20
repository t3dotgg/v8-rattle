// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-object.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::flags::{DefineKeyedOwnPropertyInLiteralFlags, bitand_4};
use crate::src::base::logging::{check, cmp_eq_impl_tagged, unreachable, v8_fatal};
use crate::src::base::strong_alias::{AllowAllocation, SafeHeapObjectSize};
use crate::src::base::vector::{ConstVector, Vector, vector_of_array_ref};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, DefineKeyedOwnPropertyInLiteralFlag, IcCheckType, InlineCacheState, IsStaticFlag,
    LanguageMode, NewJSObjectType, PropertiesEnumerationMode, ShouldThrow, StoreOrigin, VariableMode, WhereToStart,
    is_private_method_or_accessor_variable_mode,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::include::v8_maybe::{nothing_bool, nothing_should_throw};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2, assign_return_on_exception,
    maybe_return, maybe_return_null, return_failure_if_exception, return_failure_if_exception_detector,
    return_result_or_failure, return_result_or_failure_2, return_result_or_failure_3, throw_new_error,
    throw_new_error_return_failure,
};
use crate::src::execution::messages::ErrorUtils;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_direct_handle};
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, Dictionary, GlobalDictionary,
    GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::{
    ElementsKind, is_double_elements_kind, is_fast_packed_elements_kind, is_holey_elements_kind,
};
use crate::src::objects::feedback_vector::{FeedbackNexus, FeedbackVector};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{BaseShape, HashTable};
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
use crate::src::objects::oddball::{CastTraitsNull, Null, Undefined};
use crate::src::objects::oddball_predicates::{
    is_null, is_null_object, is_null_or_undefined, is_property_cell_hole_object, is_true_object, is_undefined,
    is_undefined_object,
};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    DONT_DELETE, DONT_ENUM, ENUMERABLE_STRINGS, NONE, PRIVATE_NAMES_ONLY, PropertyAttributes, PropertyConstness,
    PropertyDetails, PropertyFilter, PropertyKind, READ_ONLY, SKIP_SYMBOLS, property_attributes_from_int,
};
use crate::src::objects::scope_info::{ScopeInfo, VariableLookupResult};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{ConsString, String};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::templates::{FunctionTemplateInfo, ObjectTemplateInfo, TemplateInfoWithProperties};
use crate::src::objects::union::{JSAny, JSPrototype, Number, Numeric, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::isolate::IsolateForSandbox;
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::SMI_TAG, include::v8_internal::SMI_TAG_MASK,
    src::objects::heap_object::is_context_heap_object, src::objects::heap_object::is_feedback_vector_heap_object,
    src::objects::heap_object::is_object_template_info,
};

impl Runtime {
    pub unsafe fn get_object_property(
        isolate: *mut Isolate,
        lookup_start_object: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        mut receiver: DirectHandle<JSAny>,
        is_found: *mut bool,
    ) -> MaybeDirectHandle<Object> {
        if receiver.is_null() {
            receiver = lookup_start_object;
        }
        if is_null_or_undefined(lookup_start_object.deref_2().base) {
            ErrorUtils::throw_load_from_null_or_undefined(
                isolate,
                DirectHandle::from_direct_handle_js_any(lookup_start_object),
                MaybeDirectHandle::from_direct_handle(key),
            );
            return MaybeDirectHandle::new();
        }
        let mut success = false;
        rt::local!(
            PropertyKey,
            lookup_key = PropertyKey::construct_with_success::<
                DirectHandle<Object>,
                MaybeDirectHandle<Name>,
                DirectHandle<Name>,
                MaybeDirectHandle<Object>,
                DirectHandle<JSReceiver>,
                MaybeDirectHandle<String>,
                DirectHandle<String>,
            >(isolate, key, &raw mut success)
        );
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
            *is_found = !matches!(LookupIterator::state(it), LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND)
                && !matches!(LookupIterator::state(it), LookupIteratorState::NOT_FOUND);
        }
        result
    }

    pub unsafe fn has_property(
        isolate: *mut Isolate,
        object: DirectHandle<Object>,
        key: DirectHandle<Object>,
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
        let mut name = DirectHandle::<Name>::new();
        assign_return_on_exception!(
            &raw mut name,
            Object::to_name::<
                _,
                MaybeDirectHandle<Name>,
                DirectHandle<Name>,
                MaybeDirectHandle<Object>,
                _,
                _,
                DirectHandle<String>,
            >(isolate, key)
        );
        // Lookup the {name} on {receiver}.
        let maybe = JSReceiver::has_property_isolate(isolate, receiver, name);
        if maybe.is_nothing() {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_handle(FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::from_just(&raw const maybe),
        ))
    }

    pub unsafe fn delete_object_property(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        key: DirectHandle<Object>,
        language_mode: LanguageMode,
    ) -> Maybe<bool> {
        let mut success = false;
        rt::local!(
            PropertyKey,
            lookup_key = PropertyKey::construct_with_success::<
                DirectHandle<Object>,
                MaybeDirectHandle<Name>,
                DirectHandle<Name>,
                MaybeDirectHandle<Object>,
                DirectHandle<JSReceiver>,
                MaybeDirectHandle<String>,
                DirectHandle<String>,
            >(isolate, key, &raw mut success)
        );
        if !success {
            return nothing_bool();
        }
        rt::local!(
            it = LookupIterator::construct_with_key(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_receiver(receiver),
                *lookup_key,
                LookupIteratorConfiguration::OWN
            )
        );
        JSReceiver::delete_property(it, language_mode)
    }
}

/// https://tc39.es/ecma262/#sec-object.keys
pub unsafe fn runtime_object_keys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // https://tc39.es/ecma262/#sec-object.keys
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_keys_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_keys_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut receiver,
        Object::to_object_object_direct_handle(isolate, object, ptr::null())
    );
    // Collect the own keys for the {receiver}.
    let mut keys = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut keys,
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // https://tc39.es/ecma262/#sec-object.getOwnPropertyNames
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_get_own_property_names_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_get_own_property_names_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut receiver,
        Object::to_object_object_direct_handle(isolate, object, ptr::null())
    );
    // Collect the own keys for the {receiver}.
    // TODO(v8:9401): We should extend the fast path of KeyAccumulator::get_keys to
    // also use fast path even when filter = SKIP_SYMBOLS.
    let mut keys = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut keys,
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_get_own_property_names_try_fast_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_get_own_property_names_try_fast_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    // Convert the {object} to a proper {receiver}.
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut receiver,
        Object::to_object_object_direct_handle(isolate, object, ptr::null())
    );
    let map =
        DirectHandle::with_object(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject), isolate);
    let nod = Map::number_of_own_descriptors(map.arrow().arrow().arrow());
    let mut keys = DirectHandle::<FixedArray>::new();
    if nod != 0 && Map::number_of_enumerable_properties(map.arrow().arrow().arrow()) == nod {
        assign_return_failure_on_exception_2!(
            isolate,
            &raw mut keys,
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
    .to_direct_handle(&raw mut keys)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(keys.deref().base.base)
}

/// ES6 19.1.3.2
pub unsafe fn runtime_object_has_own_property(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // ES6 19.1.3.2
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_has_own_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_has_own_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let property = DirectHandle::from_handle(args.at::<Object>(1));
    // TODO(ishell): To improve performance, consider performing the to-string
    // conversion of {property} before calling into the runtime.
    let mut success = false;
    rt::local!(
        PropertyKey,
        key = PropertyKey::construct_with_success::<
            DirectHandle<Object>,
            MaybeDirectHandle<Name>,
            DirectHandle<Name>,
            MaybeDirectHandle<Object>,
            DirectHandle<JSReceiver>,
            MaybeDirectHandle<String>,
            DirectHandle<String>,
        >(isolate, property, &raw mut success)
    );
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    let object = DirectHandle::from_handle(args.at::<JSAny>(0));
    if is_js_receiver(object.deref_2().base) {
        let receiver = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(object);
        let maybe: Maybe<bool> = if (*key).is_element() {
            JSReceiver::has_own_property(isolate, receiver, (*key).index())
        } else {
            JSReceiver::has_own_property_name(isolate, receiver, (*key).name())
        };
        if maybe.is_nothing() {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        rt::dcheck!(!Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::from_just(&raw const maybe)).base.base.base,
        );
    } else if is_string(object.deref_2().base) {
        return TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(isolate)
                .boolean_value(if (*key).is_element() {
                    (*key).index()
                        < String::length(cast::<String, JSAny, _, Tagged<String>>(object.deref_2()).arrow()) as usize
                } else {
                    Name::equals(
                        (*key).name().arrow().arrow().arrow(),
                        Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).length_string()),
                    )
                })
                .base
                .base
                .base,
        );
    } else if is_null_or_undefined(object.deref_2().base) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::UndefinedOrNullToObject));
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base)
}

pub unsafe fn runtime_has_own_const_data_property(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_own_const_data_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_own_const_data_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    let property = DirectHandle::from_handle(args.at::<Object>(1));
    let mut success = false;
    rt::local!(
        PropertyKey,
        key = PropertyKey::construct_with_success::<
            DirectHandle<Object>,
            MaybeDirectHandle<Name>,
            DirectHandle<Name>,
            MaybeDirectHandle<Object>,
            DirectHandle<JSReceiver>,
            MaybeDirectHandle<String>,
            DirectHandle<String>,
        >(isolate, property, &raw mut success)
    );
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    if is_js_object(object.deref_object()) {
        let js_obj = cast::<JSObject, Object, _, DirectHandle<JSObject>>(object);
        rt::local!(
            it = LookupIterator::construct_with_key_and_lookup_start_object(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(js_obj),
                *key,
                DirectHandle::<JSAny>::from_direct_handle_js_object(js_obj),
                LookupIteratorConfiguration::OWN
            )
        );
        match LookupIterator::state(it) {
            LookupIteratorState::NOT_FOUND => {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).boolean_value(false).base.base.base,
                );
            }
            LookupIteratorState::DATA => {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate)
                        .boolean_value(matches!(LookupIterator::constness(it), PropertyConstness::Const))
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_dict_property_const_tracking_enabled_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_dict_property_const_tracking_enabled_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(false).base.base.base)
}

pub unsafe fn runtime_add_dictionary_property(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_dictionary_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_dictionary_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::from_handle(args.at::<JSObject>(0));
    let name = DirectHandle::from_handle(args.at::<Name>(1));
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    // DCHECK(is_unique_name(*name));
    let property_details = PropertyDetails::with_kind_and_constness(
        PropertyKind::Data,
        NONE,
        PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
        0,
    );
    let mut dictionary = DirectHandle::with_object(
        JSReceiver::property_dictionary(receiver.arrow().arrow().arrow() as *const JSReceiver),
        isolate,
    );
    assign_return_failure_on_exception!(
        isolate,
        &raw mut dictionary,
        BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
            BaseDictionaryShape<DirectHandle<Name>>,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(isolate, dictionary, name, value, property_details, ptr::null_mut())
    );
    if Name::is_interesting(name.arrow().arrow().arrow(), isolate) {
        NameDictionary::set_may_have_interesting_properties(dictionary.arrow().arrow().arrow(), true);
    }
    JSReceiver::set_properties(
        receiver.arrow().arrow().arrow() as *mut JSReceiver,
        TaggedUnion::from_tagged(dictionary.deref()),
    );
    value.deref_object()
}

pub unsafe fn runtime_add_private_brand(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_private_brand_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_private_brand_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 4);
    let receiver = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let brand = DirectHandle::from_handle(args.at::<Symbol>(1));
    let mut context = DirectHandle::from_handle(args.at::<Context>(2));
    let mut depth = args.smi_value_at(3);
    // DCHECK(brand->is_any_private_name());
    rt::local!(
        it = LookupIterator::construct(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(receiver),
            DirectHandle::<Name>::from_direct_handle_symbol(brand),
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
        context = direct_handle_tagged::<Context, Tagged<Context>>(
            cast::<Context, Object, _, Tagged<Context>>(Context::get_no_cell(
                context.arrow().arrow().arrow(),
                ContextField::PREVIOUS_INDEX as i32,
            )),
            isolate,
        );
        depth -= 1;
    }
    // DCHECK_EQ(context->scope_info()->scope_type(), ScopeType::CLASS_SCOPE);
    let added_brand = Object::add_data_property(
        it,
        DirectHandle::<Object>::from_direct_handle_context(context),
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
pub unsafe fn runtime_object_create(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 section 19.1.2.2 Object.create ( O [ , Properties ] )
    // TODO(verwaest): Support the common cases with precached map directly in
    // an Object.create stub.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_create_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_create_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let maybe_prototype = DirectHandle::from_handle(args.at::<Object>(0));
    let properties = DirectHandle::from_handle(args.at::<Object>(1));
    let mut obj = DirectHandle::<JSObject>::new();
    // 1. If Type(O) is neither Object nor Null, throw a TypeError exception.
    let mut prototype = DirectHandle::<JSPrototype>::new();
    if !try_cast_direct_handle::<
        _,
        _,
        TaggedObject,
        CastTraitsImpl<JSReceiver>,
        CastTraitsJSReceiver,
        CastTraitsImpl<Null>,
        CastTraitsNull,
    >(maybe_prototype, &raw mut prototype)
    {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::ProtoObjectOrNull, maybe_prototype)
        );
    }
    // 2. Let obj be ObjectCreate(O).
    assign_return_failure_on_exception!(isolate, &raw mut obj, JSObject::object_create(isolate, prototype));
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
        isolate: *mut Isolate,
        lookup_start_obj: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
        maybe_receiver: MaybeDirectHandle<JSAny>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> MaybeDirectHandle<Object> {
        let mut receiver = DirectHandle::<JSAny>::new();
        if !maybe_receiver.to_handle(&raw mut receiver) {
            receiver = lookup_start_obj;
        }
        if is_null_or_undefined(lookup_start_obj.deref_2().base) {
            let maybe_property = Object::no_side_effects_to_maybe_string(isolate, key);
            let mut property_name = DirectHandle::<String>::new();
            if maybe_property.to_handle(&raw mut property_name) {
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
        rt::local!(
            PropertyKey,
            lookup_key = PropertyKey::construct_with_success::<
                DirectHandle<Object>,
                MaybeDirectHandle<Name>,
                DirectHandle<Name>,
                MaybeDirectHandle<Object>,
                DirectHandle<JSReceiver>,
                MaybeDirectHandle<String>,
                DirectHandle<String>,
            >(isolate, key, &raw mut success)
        );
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
            && Symbol::is_any_private_name(cast::<Symbol, Object, _, Tagged<Symbol>>(key.deref_object()).arrow())
        {
            let can_store = JSReceiver::check_private_name_store(it, false);
            maybe_return_null!(can_store);
            if !Maybe::from_just(&raw const can_store) {
                return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
        }
        maybe_return_null!(Object::set_property(it, value, store_origin, should_throw));
        MaybeDirectHandle::from_direct_handle(value)
    }

    pub unsafe fn set_object_property(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
        should_throw: Maybe<ShouldThrow>,
    ) -> MaybeDirectHandle<Object> {
        Self::set_object_property_js_any(
            isolate,
            object,
            key,
            value,
            MaybeDirectHandle::from_direct_handle(object),
            store_origin,
            should_throw,
        )
    }

    pub unsafe fn define_object_own_property(
        isolate: *mut Isolate,
        object: DirectHandle<JSAny>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Object> {
        if is_null_or_undefined(object.deref_2().base) {
            let maybe_property = Object::no_side_effects_to_maybe_string(isolate, key);
            let mut property_name = DirectHandle::<String>::new();
            if maybe_property.to_handle(&raw mut property_name) {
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
        rt::local!(
            PropertyKey,
            lookup_key = PropertyKey::construct_with_success::<
                DirectHandle<Object>,
                MaybeDirectHandle<Name>,
                DirectHandle<Name>,
                MaybeDirectHandle<Object>,
                DirectHandle<JSReceiver>,
                MaybeDirectHandle<String>,
                DirectHandle<String>,
            >(isolate, key, &raw mut success)
        );
        if !success {
            return MaybeDirectHandle::new();
        }
        if is_symbol(key.deref_object())
            && Symbol::is_any_private_name(cast::<Symbol, Object, _, Tagged<Symbol>>(key.deref_object()).arrow())
        {
            rt::local!(
                it = LookupIterator::construct_with_key(isolate, object, *lookup_key, LookupIteratorConfiguration::OWN)
            );
            let can_store = JSReceiver::check_private_name_store(it, true);
            maybe_return_null!(can_store);
            // If the state is ACCESS_CHECK, the faliled access check callback
            // is configured but it did't throw.
            // DCHECK_IMPLIES(it.is_found(), it.state() == LookupIterator::ACCESS_CHECK && !can_store.from_just());
            if !Maybe::from_just(&raw const can_store) {
                return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                ));
            }
            maybe_return_null!(JSReceiver::add_private_field(it, value, nothing_should_throw()));
        } else if JSReceiver::create_data_property_js_any(isolate, object, *lookup_key, value, nothing_should_throw())
            .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(value)
    }
}

pub unsafe fn runtime_internal_set_prototype(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_internal_set_prototype_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_internal_set_prototype_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let obj = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let prototype = DirectHandle::from_handle(args.at::<Object>(1));
    maybe_return!(
        JSReceiver::set_prototype(isolate, obj, prototype, false, ShouldThrow::ThrowOnError),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(obj.deref().base.base)
}

pub unsafe fn runtime_optimize_object_for_adding_multiple_properties(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_optimize_object_for_adding_multiple_properties_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_optimize_object_for_adding_multiple_properties_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::from_handle(args.at::<JSObject>(0));
    let properties = args.smi_value_at(1);
    // Conservative upper limit to prevent fuzz tests from going OOM.
    if properties > 100000 {
        return Isolate::throw_illegal_operation(isolate);
    }
    if JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver)
        && !is_js_global_proxy_heap_object(object.deref().base)
    {
        JSObject::normalize_properties(
            isolate,
            object,
            PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES,
            properties,
            c"OptimizeForAdding".as_ptr(),
        );
    }
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_object_values(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_values_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_values_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let mut values = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut values,
        JSReceiver::get_own_values(isolate, receiver, ENUMERABLE_STRINGS, true)
    );
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_values_skip_fast_path_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_values_skip_fast_path_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let mut value = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut value,
        JSReceiver::get_own_values(isolate, receiver, ENUMERABLE_STRINGS, false)
    );
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::from_direct_handle_fixed_array(value),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_object_entries(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_entries_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_entries_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let mut entries = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut entries,
        JSReceiver::get_own_entries(isolate, receiver, ENUMERABLE_STRINGS, true)
    );
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_entries_skip_fast_path_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_entries_skip_fast_path_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let mut entries = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut entries,
        JSReceiver::get_own_entries(isolate, receiver, ENUMERABLE_STRINGS, false)
    );
    TaggedObject::from_tagged_impl(
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::from_direct_handle_fixed_array(entries),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_object_is_extensible(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_object_is_extensible_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_object_is_extensible_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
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
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_js_receiver_prevent_extensions_throw(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_prevent_extensions_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_prevent_extensions_throw_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<JSReceiver>(0));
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_prevent_extensions_dont_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_prevent_extensions_dont_throw_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let result =
        JSReceiver::prevent_extensions(isolate, cast::<JSReceiver, JSReceiver, _, _>(object), ShouldThrow::DontThrow);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::from_just(&raw const result),
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_js_receiver_get_prototype_of(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_get_prototype_of_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_get_prototype_of_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let mut result = DirectHandle::<JSPrototype>::new();
    if !JSReceiver::get_prototype(isolate, receiver).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref_3().base.base);
}

pub unsafe fn runtime_js_receiver_set_prototype_of_throw(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_set_prototype_of_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_set_prototype_of_throw_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let proto = DirectHandle::from_handle(args.at::<Object>(1));
    maybe_return!(
        JSReceiver::set_prototype(isolate, object, proto, true, ShouldThrow::ThrowOnError),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(object.deref().base.base)
}

pub unsafe fn runtime_js_receiver_set_prototype_of_dont_throw(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_js_receiver_set_prototype_of_dont_throw_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_js_receiver_set_prototype_of_dont_throw_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let proto = DirectHandle::from_handle(args.at::<Object>(1));
    let result = JSReceiver::set_prototype(isolate, object, proto, true, ShouldThrow::DontThrow);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::from_just(&raw const result),
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_get_property(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK(args.length() == 3 || args.length() == 2);
    let lookup_start_obj = DirectHandle::from_handle(args.at::<JSAny>(0));
    let mut key_obj = DirectHandle::from_handle(args.at::<Object>(1));
    let mut receiver_obj = lookup_start_obj;
    if args.length() == 3 {
        receiver_obj = DirectHandle::from_handle(args.at::<JSAny>(2));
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
        && String::as_array_index(
            cast::<String, Object, _, Tagged<String>>(key_obj.deref_object()).arrow(),
            &raw mut index,
        )
    {
        key_obj = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            { AllocationType::Young as u8 },
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            index,
        ));
    }
    if is_js_object(lookup_start_obj.deref_2().base) {
        let lookup_start_object = cast::<JSObject, JSAny, _, DirectHandle<JSObject>>(lookup_start_obj);
        if is_name(key_obj.deref_object())
            && (!is_special_receiver_map(HeapObject::map(
                lookup_start_object.arrow().arrow().arrow() as *const HeapObject
            )) || (is_js_global_object(lookup_start_obj.deref_2().base)
                && !Map::has_named_interceptor(
                    HeapObject::map(lookup_start_object.arrow().arrow().arrow() as *const HeapObject).arrow(),
                )))
        {
            let mut key = cast::<Name, Object, _, DirectHandle<Name>>(key_obj);
            key = Factory::internalize_name_name_2(Isolate::factory(isolate), key);
            key_obj = DirectHandle::<Object>::from_direct_handle_name(key);
            if is_js_global_object_heap_object(lookup_start_object.deref().base) {
                check!(
                    !Map::is_access_check_needed(
                        HeapObject::map(lookup_start_object.arrow().arrow().arrow() as *const HeapObject).arrow()
                    ),
                    c"!lookup_start_object->map()->is_access_check_needed()"
                );
                // Attempt dictionary lookup.
                let dictionary = JSGlobalObject::global_dictionary(
                    cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(lookup_start_object.deref()).arrow(),
                    ACQUIRE_LOAD,
                );
                let entry =
                    HashTable::find_entry::<
                        _,
                        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                        { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                        GlobalDictionaryShape,
                        BaseNameDictionaryShape,
                    >(
                        dictionary.arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>, isolate, key
                    );
                if entry.is_found() {
                    let cell = GlobalDictionary::cell_at(dictionary.arrow(), entry);
                    if matches!(PropertyCell::property_details(cell.arrow()).kind(), PropertyKind::Data) {
                        let value = PropertyCell::value(cell.arrow());
                        if !is_property_cell_hole_object(value) {
                            return value;
                        }
                        // If value is the hole (meaning, absent) do the general lookup.
                    }
                }
            } else if !JSReceiver::has_fast_properties(lookup_start_object.arrow().arrow().arrow() as *const JSReceiver)
            {
                // Attempt dictionary lookup.
                let dictionary =
                    JSReceiver::property_dictionary(lookup_start_object.arrow().arrow().arrow() as *const JSReceiver);
                let entry = HashTable::find_entry::<
                    _,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                    BaseNameDictionaryShape,
                    BaseNameDictionaryShape,
                >(
                    dictionary.arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>, isolate, key
                );
                if entry.is_found()
                    && matches!(
                        Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                            dictionary.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                            entry
                        )
                        .kind(),
                        PropertyKind::Data
                    )
                {
                    let val = Dictionary::value_at::<
                        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                        { NameDictionary::ENTRY_VALUE_INDEX },
                    >(
                        dictionary.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, entry
                    );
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
            let mut elements_kind = JSObject::get_elements_kind(lookup_start_object.arrow().arrow().arrow());
            if is_double_elements_kind(elements_kind) {
                if Smi::to_int(key_obj.deref_object())
                    >= *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                        JSObject::elements(lookup_start_object.arrow().arrow().arrow()).arrow(),
                    )) as i32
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
    } else if is_string(lookup_start_obj.deref_2().base) && is_smi_object(key_obj.deref_object()) {
        // Fast case for string indexing using [] with a smi index.
        let str_ = cast::<String, JSAny, _, DirectHandle<String>>(lookup_start_obj);
        let smi_index = cast::<Smi, Object, _, TaggedSmi>(key_obj.deref_object()).value() as u32;
        if smi_index < String::length(str_.arrow().arrow().arrow()) {
            let factory = Isolate::factory(isolate);
            return TaggedObject::from_tagged_impl(
                FactoryBase::<Factory>::lookup_single_character_string_from_code(
                    factory as *mut FactoryBase<Factory>,
                    String::get(
                        String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, str_, AllocationType::Young)
                            .arrow()
                            .arrow()
                            .arrow(),
                        smi_index,
                    ),
                )
                .deref()
                .base
                .base,
            );
        }
    }
    // Fall back to get_object_property.
    return_result_or_failure_3!(
        result,
        isolate,
        Runtime::get_object_property(isolate, lookup_start_obj, key_obj, receiver_obj, ptr::null_mut())
    );
}

pub unsafe fn runtime_set_keyed_property(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_keyed_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_keyed_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let object = DirectHandle::from_handle(args.at::<JSAny>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    return_result_or_failure!(
        isolate,
        Runtime::set_object_property(isolate, object, key, value, StoreOrigin::MaybeKeyed, nothing_should_throw())
    );
}

pub unsafe fn runtime_define_object_own_property(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_object_own_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_object_own_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let object = DirectHandle::from_handle(args.at::<JSAny>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    return_result_or_failure!(
        isolate,
        Runtime::define_object_own_property(isolate, object, key, value, StoreOrigin::MaybeKeyed)
    );
}

pub unsafe fn runtime_set_named_property(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_named_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_named_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let object = DirectHandle::from_handle(args.at::<JSAny>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    return_result_or_failure!(
        isolate,
        Runtime::set_object_property(isolate, object, key, value, StoreOrigin::Named, nothing_should_throw())
    );
}

/// ES6 section 12.5.4.
pub unsafe fn delete_property(
    isolate: *mut Isolate,
    object: DirectHandle<Object>,
    key: DirectHandle<Object>,
    language_mode: LanguageMode,
) -> TaggedObject {
    let mut receiver = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut receiver,
        Object::to_object_object_direct_handle(isolate, object, ptr::null())
    );
    let result = Runtime::delete_object_property(isolate, receiver, key, language_mode);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_delete_property(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_delete_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_delete_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    let language_mode = args.smi_value_at(2);
    delete_property(isolate, object, key, LanguageMode::from_raw((language_mode != 0) as u8))
}

pub unsafe fn runtime_shrink_name_dictionary(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shrink_name_dictionary_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_shrink_name_dictionary_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let dictionary = DirectHandle::from_handle(args.at::<NameDictionary>(0));
    TaggedObject::from_tagged_impl(
        Dictionary::<NameDictionary, NameDictionaryShape>::shrink(isolate, dictionary).deref().base.base,
    )
}

pub unsafe fn runtime_shrink_swiss_name_dictionary(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_shrink_swiss_name_dictionary_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_shrink_swiss_name_dictionary_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let dictionary = DirectHandle::from_handle(args.at::<SwissNameDictionary>(0));
    TaggedObject::from_tagged_impl(SwissNameDictionary::shrink_direct_handle(isolate, dictionary).deref().base.base)
}

/// ES6 section 12.9.3, operator in.
pub unsafe fn runtime_has_property(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 section 12.9.3, operator in.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    // Check that {object} is actually a receiver.
    if !is_js_receiver(object.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_object_direct_handle_object(MessageTemplate::InvalidInOperatorUse, key, object)
        );
    }
    let receiver = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(object);
    // Convert the {key} to a name.
    let mut name = DirectHandle::<Name>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut name,
        Object::to_name::<
            _,
            MaybeDirectHandle<Name>,
            DirectHandle<Name>,
            MaybeDirectHandle<Object>,
            _,
            _,
            DirectHandle<String>,
        >(isolate, key)
    );
    // Lookup the {name} on {receiver}.
    let maybe = JSReceiver::has_property_isolate(isolate, receiver, name);
    if maybe.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::from_just(&raw const maybe)).base.base.base,
    )
}

pub unsafe fn runtime_get_own_property_keys(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_own_property_keys_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_own_property_keys_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let filter_value = args.smi_value_at(1);
    let filter = filter_value as PropertyFilter;
    let mut keys = DirectHandle::<FixedArray>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut keys,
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
        Factory::new_js_array_with_elements(
            Isolate::factory(isolate),
            DirectHandle::from_direct_handle_fixed_array(keys),
            ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_to_fast_properties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_fast_properties_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_fast_properties_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    if is_js_object(object.deref_object()) && !is_js_global_object(object.deref_object()) {
        JSObject::migrate_slow_to_fast(cast::<JSObject, Object, _, _>(object), 0, c"RuntimeToFastProperties".as_ptr());
    }
    object.deref_object()
}

pub unsafe fn runtime_allocate_heap_number(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_allocate_heap_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_allocate_heap_number_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::new_heap_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_new_object(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_new_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_new_object_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let target = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let new_target = DirectHandle::from_handle(args.at::<JSReceiver>(1));
    return_result_or_failure_2!(
        isolate,
        JSObject::make(
            target,
            new_target,
            DirectHandle::from_handle(Handle::<AllocationSite>::null()),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper
        ),
        JSObject
    );
}

pub unsafe fn runtime_get_derived_map(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_derived_map_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_derived_map_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let target = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let new_target = DirectHandle::from_handle(args.at::<JSReceiver>(1));
    let rab_gsab = DirectHandle::from_handle(args.at::<Object>(2));
    if is_true_object(rab_gsab.deref_object()) {
        return_result_or_failure!(
            isolate,
            JSFunction::get_derived_rab_gsab_typed_array_map(isolate, target, new_target),
            Map
        );
    } else {
        return_result_or_failure_2!(isolate, JSFunction::get_derived_map(isolate, target, new_target), Map);
    }
}

pub unsafe fn runtime_complete_inobject_slack_tracking_for_map(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_complete_inobject_slack_tracking_for_map_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_complete_inobject_slack_tracking_for_map_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let initial_map = DirectHandle::from_handle(args.at::<Map>(0));
    MapUpdater::complete_inobject_slack_tracking(isolate, initial_map.deref());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_try_migrate_instance(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_try_migrate_instance_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_try_migrate_instance_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let js_object = DirectHandle::from_handle(args.at::<JSObject>(0));
    // It could have been a DCHECK but we call this function directly from tests.
    if !Map::is_deprecated(HeapObject::map(js_object.arrow().arrow().arrow() as *const HeapObject).arrow()) {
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_try_migrate_instance_and_mark_map_as_migration_target_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_try_migrate_instance_and_mark_map_as_migration_target_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let js_object = DirectHandle::from_handle(args.at::<JSObject>(0));
    // DCHECK(js_object->map()->is_deprecated());
    if !JSObject::try_migrate_instance(isolate, js_object) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    Map::set_is_migration_target(HeapObject::map(js_object.arrow().arrow().arrow() as *const HeapObject).arrow(), true);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn is_valid_accessor(isolate: *mut Isolate, obj: DirectHandle<Object>) -> bool {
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Implements part of 8.12.9 define_own_property.
    // There are 3 cases that lead here:
    // Step 4b - define a new accessor property.
    // Steps 9c & 12 - replace an existing data property with an accessor property.
    // Step 12 - update an existing accessor property with an accessor or generic
    //           descriptor.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_accessor_property_unchecked_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_accessor_property_unchecked_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(5, args.length());
    let obj = DirectHandle::from_handle(args.at::<JSObject>(0));
    check!(!is_null(obj.deref().base), c"!IsNull(*obj)");
    let name = DirectHandle::from_handle(args.at::<Name>(1));
    let getter = DirectHandle::from_handle(args.at::<Object>(2));
    check!(is_valid_accessor(isolate, getter), c"IsValidAccessor(isolate, getter)");
    let setter = DirectHandle::from_handle(args.at::<Object>(3));
    check!(is_valid_accessor(isolate, setter), c"IsValidAccessor(isolate, setter)");
    let attrs = property_attributes_from_int(args.smi_value_at(4));
    if JSObject::define_own_accessor_ignore_attributes_js_object(obj, name, getter, setter, attrs).is_empty() {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_function_name(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_function_name_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_function_name_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let name = DirectHandle::from_handle(args.at::<Name>(1));
    rt::dcheck!(is_js_function(value.deref_object()));
    let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(value);
    // DCHECK(!function->shared()->has_shared_name());
    DirectHandle::with_object(HeapObject::map(function.arrow().arrow().arrow() as *const HeapObject), isolate);
    if !JSFunction::set_name(
        isolate,
        function,
        name,
        DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
    ) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    // Class constructors do not reserve in-object space for name field.
    // DCHECK_IMPLIES(!is_class_constructor(function->shared()->kind()), *function_map == function->map());
    value.deref_object()
}

pub unsafe fn runtime_define_keyed_own_property_in_literal(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_keyed_own_property_in_literal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_keyed_own_property_in_literal_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(6, args.length());
    let object = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let name = args.at::<Object>(1);
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    let flag = args.smi_value_at(3);
    let maybe_vector = args.at::<HeapObject>(4);
    if !is_undefined(maybe_vector.deref_heap_object()) {
        let index = args.tagged_index_value_at(5);
        rt::dcheck!(is_name(name.deref_object()));
        rt::dcheck!(is_feedback_vector_heap_object(maybe_vector.deref_heap_object()));
        let vector = cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(maybe_vector);
        rt::local!(nexus = FeedbackNexus::construct(isolate, vector, FeedbackVector::to_slot(index as isize)));
        if matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::UNINITIALIZED) {
            if is_unique_name(name.deref_object()) {
                FeedbackNexus::configure_monomorphic(
                    nexus,
                    DirectHandle::from_handle(cast::<Name, Object, _, Handle<Name>>(name)),
                    direct_handle_tagged::<Map, Tagged<Map>>(
                        HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject),
                        isolate,
                    ),
                    &MaybeObjectDirectHandle::new(),
                );
            } else {
                FeedbackNexus::configure_megamorphic_with_property_type(nexus, IcCheckType::Property);
            }
        } else if matches!(FeedbackNexus::ic_state(nexus), InlineCacheState::MONOMORPHIC) {
            if FeedbackNexus::get_first_map(nexus).base.base.ne(HeapObject::map(
                object.arrow().arrow().arrow() as *const HeapObject
            )
            .base
            .base)
                || FeedbackNexus::get_name(nexus).base.base.ne(name.deref_object().base)
            {
                FeedbackNexus::configure_megamorphic_with_property_type(nexus, IcCheckType::Property);
            }
        }
    }
    let flags = DefineKeyedOwnPropertyInLiteralFlags::with_mask(flag);
    if bitand_4(flags, DefineKeyedOwnPropertyInLiteralFlag::SetFunctionName).to_mask_type() != 0 {
        rt::dcheck!(is_name(name.deref_object()));
        rt::dcheck!(is_js_function(value.deref_object()));
        let function = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(value);
        // DCHECK(!function->shared()->has_shared_name());
        DirectHandle::with_object(HeapObject::map(function.arrow().arrow().arrow() as *const HeapObject), isolate);
        if !JSFunction::set_name(
            isolate,
            function,
            DirectHandle::from_handle(cast::<Name, Object, _, Handle<Name>>(name)),
            DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        ) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        // Class constructors do not reserve in-object space for name field.
        // DCHECK_IMPLIES(!is_class_constructor(function->shared()->kind()), *function_map == function->map());
    }
    rt::local!(PropertyKey, key = PropertyKey::construct::<Object>(isolate, name));
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(object),
            *key,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(object),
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_fast_packed_elements_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_fast_packed_elements_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let obj = cast::<HeapObject, Object, _, TaggedHeapObject>(args.index(0));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate)
            .boolean_value(is_fast_packed_elements_kind(Map::elements_kind(HeapObject::map(obj.arrow()).arrow())))
            .base
            .base
            .base,
    )
}

pub unsafe fn runtime_is_js_receiver(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_js_receiver_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_js_receiver_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(is_js_receiver(obj)).base.base.base,
    )
}

pub unsafe fn runtime_get_function_name(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_function_name_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_function_name_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    TaggedObject::from_tagged_impl(JSFunction::get_name(isolate, function).deref().base.base)
}

pub unsafe fn runtime_define_getter_property_unchecked(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_getter_property_unchecked_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_getter_property_unchecked_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let object = DirectHandle::from_handle(args.at::<JSObject>(0));
    let name = DirectHandle::from_handle(args.at::<Name>(1));
    let getter = DirectHandle::from_handle(args.at::<JSFunction>(2));
    let attrs = property_attributes_from_int(args.smi_value_at(3));
    if String::length(
        cast::<String, String, _, Tagged<String>>(SharedFunctionInfo::name(
            JSFunction::shared(getter.arrow().arrow().arrow()).arrow(),
        ))
        .arrow(),
    ) == 0
    {
        let getter_map =
            DirectHandle::with_object(HeapObject::map(getter.arrow().arrow().arrow() as *const HeapObject), isolate);
        if !JSFunction::set_name(
            isolate,
            getter,
            name,
            DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::get_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        ) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        let _cmp = cmp_eq_impl_tagged(
            getter_map.deref(),
            HeapObject::map(getter.arrow().arrow().arrow() as *const HeapObject),
        );
        rt::check!(_cmp, v8_fatal, c"*getter_map == getter->map()");
    }
    if JSObject::define_own_accessor_ignore_attributes_js_object(
        object,
        name,
        DirectHandle::from_direct_handle_js_function(getter),
        DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        attrs,
    )
    .is_empty()
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_set_data_properties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_data_properties_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_data_properties_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let target = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let source = DirectHandle::from_handle(args.at::<Object>(1));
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

pub unsafe fn runtime_copy_data_properties(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_copy_data_properties_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_copy_data_properties_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let target = DirectHandle::from_handle(args.at::<JSObject>(0));
    let source = DirectHandle::from_handle(args.at::<Object>(1));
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_copy_data_properties_with_excluded_properties_on_stack_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_copy_data_properties_with_excluded_properties_on_stack_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let source = DirectHandle::from_handle(args.at::<Object>(0));
    let excluded_property_count = args.smi_value_at(1);
    // The excluded_property_base is passed as a raw stack pointer. This is safe
    // because the stack pointer is aligned, so it looks like a Smi to the GC.
    let excluded_property_base = args.index(2).base.ptr() as *mut usize;
    rt::dcheck!((excluded_property_base as usize as u32 as isize & SMI_TAG_MASK) == SMI_TAG as isize);
    // Also make sure that the given base pointer points to to on-stack values.
    // If source is undefined or null, throw a non-coercible error.
    if is_null_or_undefined(source.deref_object()) {
        return ErrorUtils::throw_load_from_null_or_undefined(isolate, source, MaybeDirectHandle::new());
    }
    rt::scoped!(
        DirectHandleVector<Object>,
        excluded_properties = DirectHandleVector::<Object>::new_isolate(isolate, excluded_property_count as usize)
    );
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
            && String::as_array_index(
                cast::<String, Object, _, Tagged<String>>(property.deref_object()).arrow(),
                &raw mut property_num,
            )
        {
            property = Handle::<Object>::from_handle(FactoryBase::<Factory>::new_number_from_uint::<
                { AllocationType::Young as u8 },
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                property_num,
            ));
        }
        *DirectHandleVector::index_mut(&raw mut excluded_properties, i as usize) = DirectHandle::from_handle(property);
    }
    let target = DirectHandle::from_handle(Factory::new_js_object(
        Isolate::factory(isolate),
        DirectHandle::from_handle(Isolate::object_function(isolate)),
        AllocationType::Young,
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ));
    maybe_return!(
        JSReceiver::set_or_copy_data_properties(
            isolate,
            DirectHandle::from_direct_handle_js_object(target),
            source,
            PropertiesEnumerationMode::PropertyAdditionOrder,
            Vector::with_data(
                DirectHandleVector::data_mut(&raw mut excluded_properties),
                DirectHandleVector::size(&raw const excluded_properties)
            ),
            false
        ),
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(target.deref().base.base)
}

pub unsafe fn runtime_define_setter_property_unchecked(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_setter_property_unchecked_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_setter_property_unchecked_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let object = DirectHandle::from_handle(args.at::<JSObject>(0));
    let name = DirectHandle::from_handle(args.at::<Name>(1));
    let setter = DirectHandle::from_handle(args.at::<JSFunction>(2));
    let attrs = property_attributes_from_int(args.smi_value_at(3));
    if String::length(
        cast::<String, String, _, Tagged<String>>(SharedFunctionInfo::name(
            JSFunction::shared(setter.arrow().arrow().arrow()).arrow(),
        ))
        .arrow(),
    ) == 0
    {
        let setter_map =
            DirectHandle::with_object(HeapObject::map(setter.arrow().arrow().arrow() as *const HeapObject), isolate);
        if !JSFunction::set_name(
            isolate,
            setter,
            name,
            DirectHandle::from_handle_internalized_string(FactoryBase::<Factory>::set_string_2(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        ) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        let _cmp = cmp_eq_impl_tagged(
            setter_map.deref(),
            HeapObject::map(setter.arrow().arrow().arrow() as *const HeapObject),
        );
        rt::check!(_cmp, v8_fatal, c"*setter_map == setter->map()");
    }
    if JSObject::define_own_accessor_ignore_attributes_js_object(
        object,
        name,
        DirectHandle::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
        DirectHandle::from_direct_handle_js_function(setter),
        attrs,
    )
    .is_empty()
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

pub unsafe fn runtime_to_object(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_object_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering.
    unreachable!()
}

pub unsafe fn runtime_to_number(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_number_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = DirectHandle::from_handle(args.at::<Object>(0));
    let mut result = DirectHandle::<Number>::new();
    if !Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, input).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return result.deref_2().base;
}

pub unsafe fn runtime_to_numeric(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_numeric_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_numeric_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = args.at::<Object>(0);
    return_result_or_failure_2!(
        isolate,
        Object::to_numeric::<_, MaybeHandle<Object>, MaybeHandle<Numeric>>(isolate, input)
    );
}

pub unsafe fn runtime_to_length(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_length_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_length_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = DirectHandle::from_handle(args.at::<Object>(0));
    return_result_or_failure_2!(isolate, Object::to_length(isolate, input));
}

pub unsafe fn runtime_to_string(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = DirectHandle::from_handle(args.at::<Object>(0));
    return_result_or_failure!(
        isolate,
        Object::to_string::<_, MaybeDirectHandle<String>, DirectHandle<String>>(isolate, input),
        String
    );
}

pub unsafe fn runtime_to_name(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_name_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_name_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let input = DirectHandle::from_handle(args.at::<Object>(0));
    return_result_or_failure!(
        isolate,
        Object::to_name::<
            _,
            MaybeDirectHandle<Name>,
            DirectHandle<Name>,
            MaybeDirectHandle<Object>,
            _,
            _,
            DirectHandle<String>,
        >(isolate, input),
        Name
    );
}

pub unsafe fn runtime_has_in_prototype_chain(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_in_prototype_chain_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_in_prototype_chain_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::from_handle(args.at::<Object>(0));
    let prototype = DirectHandle::from_handle(args.at::<Object>(1));
    if !is_js_receiver(object.deref_object()) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let result = JSReceiver::has_in_prototype_chain(isolate, cast::<JSReceiver, Object, _, _>(object), prototype);
    maybe_return!(
        result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::from_just(&raw const result)).base.base.base,
    )
}

/// ES6 section 7.4.7 CreateIterResultObject ( value, done )
pub unsafe fn runtime_create_iter_result_object(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // ES6 section 7.4.7 CreateIterResultObject ( value, done )
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_iter_result_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_iter_result_object_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let value = DirectHandle::from_handle(args.at::<Object>(0));
    let done = DirectHandle::from_handle(args.at::<Object>(1));
    TaggedObject::from_tagged_impl(
        Factory::new_js_iterator_result(
            Isolate::factory(isolate),
            value,
            Object::boolean_value(done.deref_object(), isolate),
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_create_data_property(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_data_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_data_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let o = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    let mut success = false;
    rt::local!(
        PropertyKey,
        lookup_key = PropertyKey::construct_with_success::<
            DirectHandle<Object>,
            MaybeDirectHandle<Name>,
            DirectHandle<Name>,
            MaybeDirectHandle<Object>,
            DirectHandle<JSReceiver>,
            MaybeDirectHandle<String>,
            DirectHandle<String>,
        >(isolate, key, &raw mut success)
    );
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_own_property_ignore_attributes_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_own_property_ignore_attributes_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let o = DirectHandle::from_handle(args.at::<JSObject>(0));
    let key = DirectHandle::from_handle(args.at::<String>(1));
    let value = DirectHandle::from_handle(args.at::<Object>(2));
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
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // Returns a PropertyDescriptorObject (property-descriptor-object.h)
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_own_property_descriptor_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_own_property_descriptor_object_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let object = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let name = DirectHandle::from_handle(args.at::<Name>(1));
    let mut desc = PropertyDescriptor::new();
    let found = JSReceiver::get_own_property_descriptor_isolate(
        isolate,
        object,
        DirectHandle::from_direct_handle_name(name),
        &raw mut desc,
    );
    maybe_return!(
        found,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    if !Maybe::from_just(&raw const found) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        PropertyDescriptor::to_property_descriptor_object(&raw mut desc, isolate).deref().base.base,
    )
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
    isolate: *mut Isolate,
    context: DirectHandle<Context>,
    desc: DirectHandle<String>,
    brand: Handle<Object>,
    is_static_flag: IsStaticFlag,
    results: *mut vector<PrivateMember, allocator<PrivateMember>>,
) {
    let scope_info = DirectHandle::with_object(Context::scope_info(context.arrow().arrow().arrow()), isolate);
    let mut lookup_result = rt::room!(VariableLookupResult);
    let context_index = ScopeInfo::context_slot_index_with_lookup_result(
        scope_info.arrow().arrow().arrow(),
        desc.deref(),
        &raw mut lookup_result,
    );
    if context_index == -1
        || !is_private_method_or_accessor_variable_mode(lookup_result.mode)
        || lookup_result.is_static_flag != is_static_flag
    {
        return;
    }
    let slot_value = Handle::<Object>::with_object_object(
        Context::get_no_cell(context.arrow().arrow().arrow(), context_index),
        isolate,
    );
    rt::dcheck!(
        !matches!(lookup_result.mode, VariableMode::PrivateMethod) || is_js_function(slot_value.deref_object())
    );
    rt::dcheck!(
        !!matches!(lookup_result.mode, VariableMode::PrivateMethod) || is_accessor_pair(slot_value.deref_object())
    );
    vector::push_back_move_3(
        results,
        &mut PrivateMember {
            type_: if matches!(lookup_result.mode, VariableMode::PrivateMethod) {
                PrivateMemberType::PrivateMethod
            } else {
                PrivateMemberType::PrivateAccessor
            },
            brand_or_field_symbol: brand,
            value: slot_value,
        },
    );
}

pub unsafe fn collect_private_members_from_receiver(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    desc: DirectHandle<String>,
    results: *mut vector<PrivateMember, allocator<PrivateMember>>,
) -> Maybe<bool> {
    let key_filter = PRIVATE_NAMES_ONLY;
    let mut keys = DirectHandle::<FixedArray>::new();
    if !KeyAccumulator::get_keys_isolate(
        isolate,
        receiver,
        KeyCollectionMode::OwnOnly,
        key_filter,
        GetKeysConversion::ConvertToString,
        false,
        false,
    )
    .to_direct_handle(&raw mut keys)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    if is_js_function_heap_object(receiver.deref().base) {
        let func =
            Handle::with_object(cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(receiver.deref()), isolate);
        let shared = DirectHandle::with_object(JSFunction::shared(func.arrow().arrow()), isolate);
        if SharedFunctionInfo::is_class_constructor(shared.arrow().arrow().arrow())
            && SharedFunctionInfo::has_static_private_methods_or_accessors(shared.arrow().arrow().arrow())
        {
            let receiver_context = DirectHandle::with_object(
                JSFunction::context(cast::<JSFunction, JSReceiver, _, Tagged<JSFunction>>(receiver.deref()).arrow()),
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
    let keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        keys.arrow().arrow().arrow() as *const FixedArrayBase
    ));
    for i in 0..keys_len {
        let obj_key = DirectHandle::<Object>::with_object_object(
            <TaggedArrayBase<FixedArray, Object>>::get(
                keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            isolate,
        );
        let symbol = Handle::with_object(cast::<Symbol, Object, _, Tagged<Symbol>>(obj_key.deref_object()), isolate);
        check!(Symbol::is_any_private_name(symbol.arrow().arrow()), c"symbol->is_any_private_name()");
        let mut value = Handle::<Object>::new();
        if !Object::get_property_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            DirectHandle::from_handle_symbol(symbol),
        )
        .to(&raw mut value)
        {
            rt::dcheck!(Isolate::has_exception(isolate));
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        if Symbol::is_private_brand(symbol.arrow().arrow()) {
            let value_context =
                DirectHandle::with_object(cast::<Context, Object, _, Tagged<Context>>(value.deref_object()), isolate);
            collect_private_methods_and_accessors_from_context(
                isolate,
                value_context,
                desc,
                Handle::from_handle(symbol),
                IsStaticFlag::NotStatic,
                results,
            );
        } else {
            let symbol_desc = DirectHandle::with_object(
                cast::<String, Union<String, Undefined>, _, Tagged<String>>(Symbol::description(
                    symbol.arrow().arrow(),
                )),
                isolate,
            );
            if String::equals(symbol_desc.arrow().arrow().arrow(), desc.deref()) {
                vector::push_back_move_3(
                    results,
                    &mut PrivateMember {
                        type_: PrivateMemberType::PrivateField,
                        brand_or_field_symbol: Handle::from_handle(symbol),
                        value,
                    },
                );
            }
        }
    }
    just(true)
}

pub unsafe fn find_private_members_from_receiver(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    desc: DirectHandle<String>,
    not_found_message: MessageTemplate,
    result: *mut PrivateMember,
) -> Maybe<bool> {
    rt::scoped!(vector<PrivateMember, allocator<PrivateMember>>, results = vector::<PrivateMember, allocator<PrivateMember>>::new());
    maybe_return!(collect_private_members_from_receiver(isolate, receiver, desc, &raw mut results), nothing_bool());
    if vector::empty(&raw const results) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_error_with_args_string(Isolate::factory(isolate), not_found_message, desc)
                    .deref()
                    .base
                    .base,
            ),
            ptr::null_mut(),
            false,
        );
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    } else if vector::size(&raw const results) > 1 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::ConflictingPrivateName,
                    desc,
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    *result = *vector::index_mut(&raw mut results, 0);
    just(true)
}

impl Runtime {
    pub unsafe fn has_private_member(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        rt::scoped!(vector<PrivateMember, allocator<PrivateMember>>, results = vector::<PrivateMember, allocator<PrivateMember>>::new());
        maybe_return_null!(collect_private_members_from_receiver(isolate, receiver, desc, &raw mut results));
        if vector::size(&raw const results) > 1 {
            throw_new_error!(isolate, new_error_with_args_string(MessageTemplate::ConflictingPrivateName, desc));
        }
        MaybeDirectHandle::from_handle(FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            !vector::empty(&raw const results),
        ))
    }

    pub unsafe fn get_private_member(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String>,
    ) -> MaybeDirectHandle<Object> {
        let mut result = PrivateMember::new();
        maybe_return_null!(find_private_members_from_receiver(
            isolate,
            receiver,
            desc,
            MessageTemplate::InvalidPrivateMemberRead,
            &raw mut result
        ));
        match result.type_ {
            PrivateMemberType::PrivateField | PrivateMemberType::PrivateMethod => {
                MaybeDirectHandle::<Object>::from_handle(result.value)
            }
            PrivateMemberType::PrivateAccessor => {
                // The accessors are collected from the contexts, so there is no need to
                // perform brand checks.
                let pair = cast::<AccessorPair, Object, _, Handle<AccessorPair>>(result.value);
                if is_null_object(AccessorPair::getter(pair.arrow().arrow())) {
                    throw_new_error!(
                        isolate,
                        new_error_with_args_string(MessageTemplate::InvalidPrivateGetterAccess, desc)
                    );
                }
                // DCHECK(is_js_function(pair->getter()));
                let getter = DirectHandle::with_object(
                    cast::<JSFunction, Object, _, Tagged<JSFunction>>(AccessorPair::getter(pair.arrow().arrow())),
                    isolate,
                );
                MaybeDirectHandle::from_maybe_handle(Execution::call(
                    isolate,
                    DirectHandle::from_direct_handle_js_function(getter),
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    ConstVector::new(),
                ))
            }
        }
    }

    pub unsafe fn set_private_member(
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        desc: DirectHandle<String>,
        value: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let mut result = PrivateMember::new();
        maybe_return_null!(find_private_members_from_receiver(
            isolate,
            receiver,
            desc,
            MessageTemplate::InvalidPrivateMemberRead,
            &raw mut result
        ));
        match result.type_ {
            PrivateMemberType::PrivateField => {
                let symbol = cast::<Symbol, Object, _, Handle<Symbol>>(result.brand_or_field_symbol);
                return MaybeDirectHandle::from_maybe_handle(Object::set_property_isolate(
                    isolate,
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    DirectHandle::from_handle_symbol(symbol),
                    value,
                    StoreOrigin::MaybeKeyed,
                    nothing_should_throw(),
                ));
            }
            PrivateMemberType::PrivateMethod => {
                throw_new_error!(isolate, new_error_with_args_string(MessageTemplate::InvalidPrivateMethodWrite, desc));
            }
            PrivateMemberType::PrivateAccessor => {
                // The accessors are collected from the contexts, so there is no need to
                // perform brand checks.
                let pair = cast::<AccessorPair, Object, _, Handle<AccessorPair>>(result.value);
                if is_null_object(AccessorPair::setter(pair.arrow().arrow())) {
                    throw_new_error!(
                        isolate,
                        new_error_with_args_string(MessageTemplate::InvalidPrivateSetterAccess, desc)
                    );
                }
                // DCHECK(is_js_function(pair->setter()));
                let mut args: [DirectHandle<Object>; 1] = [value];
                let setter = DirectHandle::with_object(
                    cast::<JSFunction, Object, _, Tagged<JSFunction>>(AccessorPair::setter(pair.arrow().arrow())),
                    isolate,
                );
                return MaybeDirectHandle::from_maybe_handle(Execution::call(
                    isolate,
                    DirectHandle::from_direct_handle_js_function(setter),
                    DirectHandle::from_direct_handle_js_receiver(receiver),
                    vector_of_array_ref(&raw mut args).to_vector(),
                ));
            }
        }
    }
}

pub unsafe fn runtime_has_private_member(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_has_private_member_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_has_private_member_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    // DCHECK_EQ(args.length(), 2);
    let receiver = DirectHandle::from_handle(args.at::<Object>(0));
    let desc = args.at::<String>(1);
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

pub unsafe fn runtime_get_private_member(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_get_private_member_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_get_private_member_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    // DCHECK_EQ(args.length(), 2);
    let receiver = DirectHandle::from_handle(args.at::<Object>(0));
    let desc = args.at::<String>(1);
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

pub unsafe fn runtime_set_private_member(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_set_private_member_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_set_private_member_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // TODO(chromium:1381806) support specifying scopes, or selecting the right
    // one from the conflicting names.
    // DCHECK_EQ(args.length(), 3);
    let receiver = DirectHandle::from_handle(args.at::<Object>(0));
    let desc = args.at::<String>(1);
    if is_js_receiver(receiver.deref_object()) {
        let value = DirectHandle::from_handle(args.at::<Object>(2));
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

pub unsafe fn runtime_load_private_setter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_private_setter_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_private_setter_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let pair = DirectHandle::from_handle(args.at::<AccessorPair>(0));
    // DCHECK(is_js_function(pair->setter()));
    AccessorPair::setter(pair.arrow().arrow().arrow())
}

pub unsafe fn runtime_load_private_getter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_private_getter_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_private_getter_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let pair = DirectHandle::from_handle(args.at::<AccessorPair>(0));
    // DCHECK(is_js_function(pair->getter()));
    AccessorPair::getter(pair.arrow().arrow().arrow())
}

pub unsafe fn runtime_create_private_accessors(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_private_accessors_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_private_accessors_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 2);
    // DCHECK(IsNull(args[0]) || is_js_function(args[0]));
    // DCHECK(IsNull(args[1]) || is_js_function(args[1]));
    let pair = DirectHandle::from_handle(FactoryBase::<Factory>::new_accessor_pair(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    ));
    AccessorPair::set_components(pair.arrow().arrow().arrow(), args.index(0), args.index(1));
    TaggedObject::from_tagged_impl(pair.deref().base.base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_allocate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_allocate_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_allocate_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let at_least_space_for = args.smi_value_at(0);
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::new_swiss_name_dictionary::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            at_least_space_for as u32,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_add(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_add_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_add_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = DirectHandle::from_handle(args.at::<SwissNameDictionary>(0));
    let key = DirectHandle::from_handle(args.at::<Name>(1));
    let value = DirectHandle::from_handle(args.at::<Object>(2));
    let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(args.index(3)));
    // DCHECK(is_unique_name(*key));
    TaggedObject::from_tagged_impl(
        SwissNameDictionary::add(isolate, table, key, value, details, ptr::null_mut()).deref().base.base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_find_entry(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_find_entry_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_find_entry_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let key = cast::<Name, Object, _, Tagged<Name>>(args.index(1));
    let index = SwissNameDictionary::find_entry(table.arrow(), isolate, TaggedObject::from_tagged_impl(key.base.base));
    TaggedObject::from_tagged_impl(
        Smi::from_int(if index.is_found() { index.as_int() } else { SwissNameDictionary::NOT_FOUND_SENTINEL }).base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_update(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_update_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_update_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    let value = args.index(2);
    SwissNameDictionary::value_at_put_internal_index(table.arrow(), index, value);
    let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(args.index(3)));
    SwissNameDictionary::details_at_put_internal_index(table.arrow(), index, details);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_delete(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_delete_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_delete_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = DirectHandle::from_handle(args.at::<SwissNameDictionary>(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    TaggedObject::from_tagged_impl(
        SwissNameDictionary::delete_entry_direct_handle(isolate, table, index).deref().base.base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_equals(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_equals_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_equals_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let other = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    TaggedObject::from_tagged_impl(
        Smi::from_int(SwissNameDictionary::equals_for_testing(table.arrow(), other) as i32).base,
    )
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_elements_count(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_elements_count_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_elements_count_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    TaggedObject::from_tagged_impl(Smi::from_int(SwissNameDictionary::number_of_elements(table.arrow()) as i32).base)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_key_at(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_key_at_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_key_at_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    SwissNameDictionary::key_at_internal_index(table.arrow(), index)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_value_at(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_value_at_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_value_at_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    SwissNameDictionary::value_at(table.arrow(), index)
}

/// TODO(v8:11330) This is only here while the CSA/Torque implementation of
/// SwissNameDictionary is work in progress.
pub unsafe fn runtime_swiss_table_details_at(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    // TODO(v8:11330) This is only here while the CSA/Torque implementation of
    // SwissNameDictionary is work in progress.
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_swiss_table_details_at_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_swiss_table_details_at_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let table = cast::<SwissNameDictionary, Object, _, Tagged<SwissNameDictionary>>(args.index(0));
    let index = InternalIndex::new(args.smi_value_at(1) as usize);
    let d = SwissNameDictionary::details_at_internal_index(table.arrow(), index);
    TaggedObject::from_tagged_impl(d.as_smi().base)
}

pub unsafe fn runtime_iterable_to_list_with_interceptor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_iterable_to_list_with_interceptor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_iterable_to_list_with_interceptor_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let holder = DirectHandle::from_handle(args.at::<JSObject>(0));
    let interceptor = DirectHandle::with_object(
        JSInterceptorMap::indexed_interceptor(
            cast::<JSInterceptorMap, Map, _, Tagged<JSInterceptorMap>>(HeapObject::map(
                holder.arrow().arrow().arrow() as *const HeapObject
            ))
            .arrow(),
        ),
        isolate,
    );
    // DCHECK(interceptor->has_indexed_iterable_to_list());
    rt::object!(arguments = PropertyCallbackArguments::construct(isolate, holder.deref()));
    let result = PropertyCallbackArguments::call_indexed_iterable_to_list(arguments, isolate, interceptor);
    // An exception was thrown in the interceptor. Propagate.
    return_failure_if_exception_detector!(isolate);
    check!(is_js_array(result.deref_2().base), c"IsJSArray(*result)");
    // TODO(ishell): array with dictionary elements is likely too big to be
    // handled by spread operator anyway.
    check!(
        JSObject::has_fast_elements(
            cast::<JSArray, JSAny, _, DirectHandle<JSArray>>(result).arrow().arrow().arrow() as *const JSObject
        ),
        c"Cast<JSArray>(result)->HasFastElements()"
    );
    result.deref_2().base
}

pub unsafe fn runtime_check_fast_iterable_to_list_prototype(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_check_fast_iterable_to_list_prototype_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_check_fast_iterable_to_list_prototype_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let holder = DirectHandle::from_handle(args.at::<JSObject>(0));
    // DCHECK(IsJSInterceptorMap(holder->map()));
    let map = DirectHandle::with_object(
        cast::<JSInterceptorMap, Map, _, Tagged<JSInterceptorMap>>(HeapObject::map(
            holder.arrow().arrow().arrow() as *const HeapObject
        )),
        isolate,
    );
    // DCHECK(map->supports_fast_iterable_to_list());
    // The interceptor's prototype must be JSObject with
    // [Symbol.iterator] data property and "length" property accessor.
    if !is_js_object_heap_object(Map::prototype(map.arrow().arrow().arrow() as *const Map).base) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
    }
    let prototype = DirectHandle::with_object(
        cast::<JSObject, JSPrototype, _, Tagged<JSObject>>(Map::prototype(map.arrow().arrow().arrow() as *const Map)),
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
        let iterator_symbol = DirectHandle::<Name>::from_handle_symbol(FactoryBase::<Factory>::iterator_symbol(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        rt::local!(
            it_iterator = LookupIterator::construct(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(prototype),
                iterator_symbol,
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        if !matches!(LookupIterator::state(it_iterator), LookupIteratorState::DATA)
            || !matches!(LookupIterator::constness(it_iterator), PropertyConstness::Const)
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        let iterator_val =
            DirectHandle::from_handle(LookupIterator::get_data_value(it_iterator, AllowAllocation::new(true)));
        if !is_js_function(iterator_val.deref_object()) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        let iterator_func = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(iterator_val);
        if Code::builtin_id(
            JSFunction::code(iterator_func.arrow().arrow().arrow(), IsolateForSandbox::new(isolate)).arrow(),
        ) != builtin::ArrayPrototypeValues
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
    }
    // 2. Check if the prototype has expected "length" property accessor.
    let length_string = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
    ));
    let length_getter_template: DirectHandle<FunctionTemplateInfo> = {
        rt::local!(
            it_length = LookupIterator::construct(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_object(prototype),
                DirectHandle::<Name>::from_direct_handle(length_string),
                LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR
            )
        );
        if !matches!(LookupIterator::state(it_length), LookupIteratorState::ACCESSOR) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        let length_acc = LookupIterator::get_accessors(it_length);
        if !is_accessor_pair(length_acc.deref_object()) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
        let length_pair = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(length_acc);
        // Try to get getter's FunctionTemplateInfo assuming it's a lazy accessor
        // pair.
        if is_function_template_info(AccessorPair::getter(length_pair.arrow().arrow().arrow())) {
            direct_handle_tagged::<FunctionTemplateInfo, Tagged<FunctionTemplateInfo>>(
                cast::<FunctionTemplateInfo, Object, _, Tagged<FunctionTemplateInfo>>(AccessorPair::getter(
                    length_pair.arrow().arrow().arrow(),
                )),
                isolate,
            )
        } else if is_js_function(AccessorPair::getter(length_pair.arrow().arrow().arrow())) {
            let length_getter = cast::<JSFunction, Object, _, Tagged<JSFunction>>(AccessorPair::getter(
                length_pair.arrow().arrow().arrow(),
            ));
            if !SharedFunctionInfo::is_api_function(JSFunction::shared(length_getter.arrow()).arrow()) {
                return TaggedObject::from_tagged_impl(
                    ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base,
                );
            }
            direct_handle_tagged::<FunctionTemplateInfo, Tagged<FunctionTemplateInfo>>(
                SharedFunctionInfo::api_func_data(JSFunction::shared(length_getter.arrow()).arrow()),
                isolate,
            )
        } else {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).false_value().base.base.base);
        }
    };
    // 3. Find the expected length getter from the interface's prototype's
    // template and check that it matches the length_getter_template.
    let constructor = DirectHandle::with_object(
        cast::<JSFunction, Object, _, Tagged<JSFunction>>(Map::get_constructor(
            map.arrow().arrow().arrow() as *const Map
        )),
        isolate,
    );
    // DCHECK(constructor->shared()->is_api_function());
    let constructor_info = DirectHandle::with_object(
        SharedFunctionInfo::api_func_data(JSFunction::shared(constructor.arrow().arrow().arrow()).arrow()),
        isolate,
    );
    let proto_template_obj = DirectHandle::<Object>::with_object_object(
        TaggedObject::from_tagged_impl(
            FunctionTemplateInfo::get_prototype_template(constructor_info.arrow().arrow().arrow()).base.base,
        ),
        isolate,
    );
    rt::dcheck!(is_object_template_info(proto_template_obj.deref_object()));
    let proto_template = cast::<ObjectTemplateInfo, Object, _, DirectHandle<ObjectTemplateInfo>>(proto_template_obj);
    let mut found_matching_length_getter = false;
    // DCHECK(is_array_list(proto_template->property_list()));
    let properties = cast::<ArrayList, Union<ArrayList, Undefined>, _, Tagged<ArrayList>>(
        TemplateInfoWithProperties::property_list(
            proto_template.arrow().arrow().arrow() as *const TemplateInfoWithProperties
        ),
    );
    // The properties list consists of tuples describing each property:
    //  - <name, property details, property value> (data property),
    //  - <name, property details, getter, setter> (accessor property),
    //  - <name, intrinsic marker, property details, property value>
    //    (intrinsic data property).
    // See ApiNatives::add_data_property()/AddAccessorProperty() for details.
    let properties_length = ArrayList::length(properties.arrow());
    let mut i: i32 = 0;
    while i < properties_length {
        let name = cast::<Name, Object, _, Tagged<Name>>(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
            properties.arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
            i as u32,
        ));
        i += 1;
        let intrinsic_marker_or_details = TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
            properties.arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
            i as u32,
        );
        i = i.wrapping_add(1);
        if is_smi_object(intrinsic_marker_or_details) {
            let details = PropertyDetails::from_smi(cast::<Smi, Object, _, _>(intrinsic_marker_or_details));
            if matches!(details.kind(), PropertyKind::Data) {
                // This is a data property.
                i = i.wrapping_add(1); // skip value
            } else {
                // This is an accessor property.
                let getter = TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                    properties.arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                    i as u32,
                );
                i = i.wrapping_add(1);
                i = i.wrapping_add(1); // skip setter
                if name.base.base.eq(length_string.deref().base.base) {
                    // Found "length" property, check if the getter template matches.
                    if getter.base.eq(length_getter_template.deref().base.base) {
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
    let proto_map =
        DirectHandle::with_object(HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject), isolate);
    let new_cell = DirectHandle::<Object>::from_handle_smi_union(Map::get_or_create_prototype_chain_validity_cell(
        proto_map,
        isolate,
        ptr::null_mut(),
    ));
    check!(is_cell(new_cell.deref_object()), c"IsCell(*new_cell)");
    JSInterceptorMap::set_fast_case_validity_cell(
        map.arrow().arrow().arrow(),
        cast::<Cell, Object, _, _>(new_cell.deref_object()),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).true_value().base.base.base)
}
