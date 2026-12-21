// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-classes.cc

use crate::include::v8_maybe::nothing;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitField};
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::common::globals::{
    AllocationType, HeapObjectReferenceType, NewJSObjectType, RELAXED_STORE, RELEASE_STORE, ShouldThrow, StoreOrigin,
    WhereToStart,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::{ChangeValueScope, RuntimeArguments};
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_5, assign_return_on_exception, assign_return_on_exception_2,
    assign_return_on_exception_6, maybe_return, return_on_exception, return_result_or_failure, throw_new_error,
    throw_new_error_return_failure,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::logging::log::log;
use crate::src::objects::dictionary;
use crate::src::objects::casting::{CastTraitsImpl, CastTraitsImplUnion, cast, try_cast_direct_handle};
use crate::src::objects::contexts::{Context, ContextField};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryShape, ValueAt,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_descriptor_array, is_js_function, is_js_receiver, is_oddball,
};
use crate::src::objects::internal_index::InternalIndexRange;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::literal_objects::{ClassBoilerplate, ClassBoilerplateValueKind};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    CastTraitsJSReceiver, Object, WriteBarrierMode, is_access_check_needed_heap_object, is_constructor,
};
use crate::src::objects::oddball::{CastTraitsNull, Null};
use crate::src::objects::oddball_predicates::{is_null_object, is_the_hole_object};
use crate::src::objects::property_details::{PropertyConstness, PropertyDetails, PropertyKind, PropertyLocation};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{
    Tagged, TaggedObject, TaggedSmi, TaggedUnion, TaggedUnionMapJSReceiver, TaggedUnionSwissNameDictionary,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{JSAny, JSPrototype, MaybeObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object, src::objects::name::is_unique_name_name};

pub unsafe fn runtime_throw_unsupported_super_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_unsupported_super_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_unsupported_super_error_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_reference_error(MessageTemplate::UnsupportedSuper));
}

pub unsafe fn runtime_throw_constructor_non_callable_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_constructor_non_callable_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_constructor_non_callable_error_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let constructor = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let name = <DirectHandle<String>>::with_object(constructor.shared().name(), isolate);
    let context =
        <DirectHandle<Context>>::with_object(<Tagged<Context>>::from_tagged(constructor.native_context()), isolate);
    // DCHECK(IsNativeContext(*context));
    let realm_type_error_function = <DirectHandle<JSFunction>>::with_object(
        cast::<JSFunction, Object, _, Tagged<JSFunction>>(
            context.get_no_cell(ContextField::TYPE_ERROR_FUNCTION_INDEX as i32),
        ),
        isolate,
    );
    if name.length() == 0 {
        throw_new_error_return_failure!(
            isolate,
            new_error_js_function_js_function(
                realm_type_error_function,
                MessageTemplate::AnonymousConstructorNonCallable
            )
        );
    }
    throw_new_error_return_failure!(
        isolate,
        new_error_js_function_string_direct_handle(
            realm_type_error_function,
            MessageTemplate::ConstructorNonCallable,
            name
        )
    );
}

pub unsafe fn runtime_throw_static_prototype_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_static_prototype_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_static_prototype_error_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::StaticPrototype));
}

pub unsafe fn runtime_throw_super_already_called_error(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_super_already_called_error_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_super_already_called_error_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_reference_error(MessageTemplate::SuperAlreadyCalled));
}

pub unsafe fn runtime_throw_super_not_called(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_super_not_called_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_super_not_called_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    throw_new_error_return_failure!(isolate, new_reference_error(MessageTemplate::SuperNotCalled));
}

pub unsafe fn throw_not_super_constructor(
    isolate: Ptr<Isolate>,
    constructor: DirectHandle<Object, Handle<Object>>,
    function: DirectHandle<JSFunction>,
) -> TaggedObject {
    let mut super_name: DirectHandle<String> = if is_js_function(constructor.deref_object()) {
        direct_handle_tagged::<String, _, Handle_2<String>>(
            cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(constructor).shared().name(),
            isolate,
        )
    } else if is_oddball(constructor.deref_object()) {
        <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().null_string())
    } else {
        Object::no_side_effects_to_string(isolate, constructor)
    };
    // null constructor
    if super_name.length() == 0 {
        super_name = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().null_string());
    }
    let function_name = Handle_2::with_object(function.shared().name(), isolate);
    // anonymous class
    if function_name.length() == 0 {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_string_direct_handle(
                MessageTemplate::NotSuperConstructorAnonymousClass,
                super_name
            )
        );
    }
    throw_new_error_return_failure!(
        isolate,
        new_type_error_with_2_args_string_handle_direct_handle(
            MessageTemplate::NotSuperConstructor,
            super_name,
            function_name
        )
    );
}

pub unsafe fn runtime_throw_not_super_constructor(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_throw_not_super_constructor_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_not_super_constructor_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let constructor = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(1));
    throw_not_super_constructor(isolate, constructor, function)
}

// DCHECK(is_name(*key));
pub unsafe fn key_to_name(isolate: Ptr<Isolate>, key: Handle<Object>) -> Handle_2<Name> {
    cast::<Name, Object, _, _>(key)
}

rt::forward!(Ptr<Isolate> as KeyToName<NameDictionary>: key_to_name(isolate: Self, key: Handle<Object>) -> Handle_2<Name> = key_to_name);

// DCHECK(IsNumber(*key));
pub unsafe fn key_to_name_number_dictionary(isolate: Ptr<Isolate>, key: Handle<Object>) -> Handle_2<Name> {
    Handle_2::from_handle(
        isolate.factory().number_to_string_with_number(DirectHandle::from_handle(key), NumberCacheMode::Both),
    )
}

rt::forward!(Ptr<Isolate> as KeyToName<NumberDictionary>: key_to_name(isolate: Self, key: Handle<Object>) -> Handle_2<Name> = key_to_name_number_dictionary);

pub trait KeyToName<Dictionary>: Sized {
    unsafe fn key_to_name(isolate: Ptr<Isolate>, key: Handle<Object>) -> Handle_2<Name>;
}

/// Gets |index|'th argument which may be a class constructor object, a class
/// prototype object or a class method. In the latter case the following
/// post-processing may be required:
/// 1) set method's name to a concatenation of |name_prefix| and |key| if the
///    method's shared function info indicates that method does not have a
///    shared name.
pub unsafe fn get_method_and_set_name<Dictionary: Copy>(
    isolate: Ptr<Isolate>,
    args: Ptr<RuntimeArguments>,
    index: TaggedSmi,
    name_prefix: DirectHandle<String>,
    key: Handle<Object>,
) -> MaybeDirectHandle<Object>
where
    Ptr<Isolate>: KeyToName<Dictionary>,
{
    let int_index = index.value();
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::FIRST_DYNAMIC_ARGUMENT_INDEX as i32 {
        return MaybeDirectHandle::from_handle::<Object, _>(args.at::<Object, Handle<Object>>(int_index));
    }
    let method = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(int_index));
    if !method.shared().has_shared_name() {
        // TODO(ishell): method does not have a shared name at this point only if
        // the key is a computed property name. However, the bytecode generator
        // explicitly generates ToName bytecodes to ensure that the computed
        // property name is properly converted to Name. So, we can actually be smart
        // here and avoid converting Smi keys back to Name.
        let name =
            <DirectHandle<Name>>::from_handle(<Ptr<Isolate> as KeyToName<Dictionary>>::key_to_name(isolate, key));
        if !JSFunction::set_name(isolate, method, name, name_prefix) {
            return MaybeDirectHandle::new();
        }
    }
    MaybeDirectHandle::<Object>::from_direct_handle_js_function(method)
}

/// Gets |index|'th argument which may be a class constructor object, a class
/// prototype object or a class method.
/// This is a simplified version of get_method_and_set_name()
/// function above that is used when it's guaranteed that the method has
/// shared name.
pub unsafe fn get_method_with_shared_name(
    isolate: Ptr<Isolate>,
    args: Ptr<RuntimeArguments>,
    index: TaggedObject,
) -> TaggedObject {
    let int_index = Smi::to_int(index);
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::FIRST_DYNAMIC_ARGUMENT_INDEX as i32 {
        return args.index(int_index);
    }
    let method = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(int_index));
    // DCHECK(method->shared()->has_shared_name());
    TaggedObject::from_tagged_impl(method.deref().base.base)
}

pub trait ShallowCopy<Derived>: Sized {
    unsafe fn shallow_copy(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<Derived>,
        allocation: AllocationType,
    ) -> Handle_2<Derived>;
}

pub unsafe fn shallow_copy_dictionary_template<Dictionary: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
    isolate: Ptr<Isolate>,
    dictionary_template: DirectHandle<Dictionary>,
) -> Handle_2<Dictionary>
where
    dictionary::Dictionary<Dictionary, T>: ShallowCopy<Dictionary> + ValueAt,
{
    let dictionary = <dictionary::Dictionary<Dictionary, T> as ShallowCopy<Dictionary>>::shallow_copy(
        isolate,
        dictionary_template,
        AllocationType::Young,
    );
    // Clone all AccessorPairs in the dictionary.
    let range = dictionary.arrow().arrow().cast::<HashTableBase>().iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        let value = <dictionary::Dictionary<Dictionary, T> as ValueAt>::value_at(
            &dictionary.arrow().arrow().cast::<dictionary::Dictionary<Dictionary, T>>(),
            i,
        );
        if is_accessor_pair(value) {
            let mut pair = <DirectHandle<AccessorPair>>::with_object(
                cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value),
                isolate,
            );
            pair = AccessorPair::copy(isolate, pair);
            dictionary.arrow().arrow().cast::<dictionary::Dictionary<Dictionary, T>>().value_at_put::<N, M, K>(
                i,
                TaggedObject::from_tagged_impl(pair.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        begin.inc();
    }
    dictionary
}

pub unsafe fn substitute_values<Dictionary: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
    isolate: Ptr<Isolate>,
    dictionary: DirectHandle<Dictionary>,
    args: Ptr<RuntimeArguments>,
) -> bool
where
    dictionary::Dictionary<Dictionary, T>: ValueAt,
    Ptr<Isolate>: KeyToName<Dictionary>,
{
    // Replace all indices with proper methods.
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let range = dictionary.arrow().arrow().arrow().cast::<HashTableBase>().iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let maybe_key = dictionary.arrow().arrow().arrow().cast::<HashTable<Dictionary, T>>().key_at::<N, M>(i);
            if !HashTable::<Dictionary, T>::is_key(roots, maybe_key) {
                break 'next;
            }
            let key = Handle::<Object>::with_object_object(maybe_key, isolate);
            let value = Handle::<Object>::with_object_object(
                <dictionary::Dictionary<Dictionary, T> as ValueAt>::value_at(
                    &dictionary.arrow().arrow().arrow().cast::<dictionary::Dictionary<Dictionary, T>>(),
                    i,
                ),
                isolate,
            );
            if is_accessor_pair(value.deref_object()) {
                let pair = cast::<AccessorPair, Object, _, Handle_2<AccessorPair>>(value);
                let mut tmp = pair.getter();
                if is_smi_object(tmp) {
                    let mut result = DirectHandle::<Object, Handle<Object>>::new();
                    if !get_method_and_set_name::<Dictionary>(
                        isolate,
                        args,
                        cast::<Smi, Object, _, _>(tmp),
                        DirectHandle::from_handle_internalized_string(isolate.factory().get_string()),
                        key,
                    )
                    .to_direct_handle_ptr(result.p())
                    {
                        // DCHECK((isolate)->has_exception());
                        return false;
                    }
                    pair.set_getter(result.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
                tmp = pair.setter();
                if is_smi_object(tmp) {
                    let mut result = DirectHandle::<Object, Handle<Object>>::new();
                    if !get_method_and_set_name::<Dictionary>(
                        isolate,
                        args,
                        cast::<Smi, Object, _, _>(tmp),
                        DirectHandle::from_handle_internalized_string(isolate.factory().set_string_2()),
                        key,
                    )
                    .to_direct_handle_ptr(result.p())
                    {
                        // DCHECK((isolate)->has_exception());
                        return false;
                    }
                    pair.set_setter(result.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
            } else if is_smi_object(value.deref_object()) {
                let mut result = DirectHandle::<Object, Handle<Object>>::new();
                if !get_method_and_set_name::<Dictionary>(
                    isolate,
                    args,
                    cast::<Smi, Object, _, _>(value.deref_object()),
                    DirectHandle::from_handle_internalized_string(isolate.factory().empty_string()),
                    key,
                )
                .to_direct_handle_ptr(result.p())
                {
                    // DCHECK((isolate)->has_exception());
                    return false;
                }
                dictionary
                    .arrow()
                    .arrow()
                    .arrow()
                    .cast::<dictionary::Dictionary<Dictionary, T>>()
                    .value_at_put::<N, M, K>(i, result.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
        }
        begin.inc();
    }
    true
}

pub unsafe fn update_protectors(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSObject>,
    properties_dictionary: DirectHandle<NameDictionary>,
) {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let range = properties_dictionary.iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let maybe_key = properties_dictionary.key_at::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }>(i);
            if !HashTable::<NameDictionary, NameDictionaryShape>::is_key(roots, maybe_key) {
                break 'next;
            }
            let name = <DirectHandle<Name>>::with_object(cast::<Name, Object, _, Tagged<Name>>(maybe_key), isolate);
            LookupIterator::update_protector_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_object(receiver),
                name,
                MaybeDirectHandle::new(),
                MaybeDirectHandle::new(),
            );
        }
        begin.inc();
    }
}

pub unsafe fn update_protectors_descriptor_array(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSObject>,
    properties_template: DirectHandle<DescriptorArray>,
) {
    let nof_descriptors = properties_template.number_of_descriptors() as i32;
    let range = InternalIndexRange::new(nof_descriptors as usize);
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        let name = <DirectHandle<Name>>::with_object(properties_template.get_key(i), isolate);
        LookupIterator::update_protector_isolate(
            isolate,
            DirectHandle::from_direct_handle_js_object(receiver),
            name,
            MaybeDirectHandle::new(),
            MaybeDirectHandle::new(),
        );
        begin.inc();
    }
}

pub unsafe fn add_descriptors_by_template(
    isolate: Ptr<Isolate>,
    map: DirectHandle<Map>,
    descriptors_template: DirectHandle<DescriptorArray>,
    elements_dictionary_template: DirectHandle<NumberDictionary>,
    receiver: DirectHandle<JSObject>,
    args: Ptr<RuntimeArguments>,
) -> bool {
    let nof_descriptors = descriptors_template.number_of_descriptors() as i32;
    let descriptors = <DirectHandle<DescriptorArray>>::from_handle(DescriptorArray::allocate_isolate(
        isolate,
        nof_descriptors,
        0,
        AllocationType::Young,
    ));
    let elements_dictionary: DirectHandle<NumberDictionary> = if elements_dictionary_template
        .deref()
        .base
        .base
        .eq(ReadOnlyRoots::from_isolate(isolate).empty_slow_element_dictionary().base.base.base)
    {
        elements_dictionary_template
    } else {
        <DirectHandle<NumberDictionary>>::from_handle(shallow_copy_dictionary_template::<
            _,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_VALUE_INDEX },
        >(isolate, elements_dictionary_template))
    };
    // Count the number of properties that must be in the instance and
    // create the property array to hold the constants.
    let mut count: u32 = 0;
    let range = InternalIndexRange::new(nof_descriptors as usize);
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        let mut details = descriptors_template.get_details(i);
        if matches!(details.location(), PropertyLocation::Descriptor) && matches!(details.kind(), PropertyKind::Data) {
            count = count.wrapping_add(1);
        }
        begin.inc();
    }
    let property_array = isolate.factory().new_property_array(count, AllocationType::Young);
    // Read values from |descriptors_template| and store possibly post-processed
    // values into "instantiated" |descriptors| array.
    let mut field_index: i32 = 0;
    let in_object_field_count = map.get_in_object_properties();
    let range_2 = InternalIndexRange::new(nof_descriptors as usize);
    let begin_2 = range_2.begin();
    let end_2 = range_2.end();
    while begin_2.ne(end_2) {
        let i = begin_2.deref();
        let mut value = descriptors_template.get_strong_value(i);
        if is_accessor_pair(value) {
            let pair = AccessorPair::copy(
                isolate,
                direct_handle_tagged(cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value), isolate),
            );
            value.assign(pair.deref().base.base);
        }
        let name = descriptors_template.get_key(i);
        // TODO(v8:5799): consider adding a ClassBoilerplate flag
        // "has_interesting_properties".
        if name.is_interesting(isolate) {
            map.set_may_have_interesting_properties(true);
        }
        rt::dcheck!(is_unique_name_name(name));
        let mut details = descriptors_template.get_details(i);
        if matches!(details.location(), PropertyLocation::Descriptor) {
            if matches!(details.kind(), PropertyKind::Data) {
                if is_smi_object(value) {
                    value = get_method_with_shared_name(isolate, args, value);
                }
                details = details.copy_with_representation(Object::optimal_representation(value));
            } else if is_accessor_pair(value) {
                let pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value);
                let mut tmp = pair.getter();
                if is_smi_object(tmp) {
                    pair.set_getter(
                        get_method_with_shared_name(isolate, args, tmp),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                tmp = pair.setter();
                if is_smi_object(tmp) {
                    pair.set_setter(
                        get_method_with_shared_name(isolate, args, tmp),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
        } else {
            unreachable!();
        }
        rt::dcheck!(Object::fits_representation(value, details.representation(), true));
        if matches!(details.location(), PropertyLocation::Descriptor) && matches!(details.kind(), PropertyKind::Data) {
            let is_inobject = field_index < in_object_field_count;
            let field_offset: i32 = if is_inobject {
                map.get_in_object_property_offset(field_index)
            } else {
                <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(
                    field_index.wrapping_sub(in_object_field_count),
                )
            };
            details = PropertyDetails::with_kind_and_location_and_field_offset(
                details.kind(),
                details.attributes(),
                PropertyLocation::Field,
                PropertyConstness::Const,
                details.representation(),
                field_offset,
                is_inobject,
            )
            .set_pointer(details.pointer());
            property_array.set(field_index, value);
            field_index = field_index.wrapping_add(1);
            descriptors.set_name(i, name, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_field_type(FieldType::any()), details);
        } else {
            descriptors.set_name(i, name, TaggedUnion::from_tagged_object(value), details);
        }
        begin_2.inc();
    }
    update_protectors_descriptor_array(isolate, receiver, descriptors_template);
    map.initialize_descriptors(descriptors.deref());
    if elements_dictionary.number_of_elements() > 0 {
        if !substitute_values::<
            _,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_VALUE_INDEX },
        >(isolate, elements_dictionary, args)
        {
            return false;
        }
        map.set_elements_kind(ElementsKind::DICTIONARY_ELEMENTS);
    }
    if count > 0 {
        map.set_out_of_object_unused_property_fields(0);
    }
    // Atomically commit the changes.
    receiver.set_map_isolate::<Isolate>(isolate, map.deref(), RELEASE_STORE);
    if elements_dictionary.number_of_elements() > 0 {
        receiver.set_elements(Tagged::from_tagged(elements_dictionary.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
    if *Ptr::to(&mut property_array.length()).value_move() > 0 {
        receiver.set_properties(TaggedUnion::from_tagged(property_array.deref()));
    }
    true
}

pub unsafe fn add_descriptors_by_template_name_dictionary(
    isolate: Ptr<Isolate>,
    map: DirectHandle<Map>,
    properties_dictionary_template: DirectHandle<NameDictionary>,
    elements_dictionary_template: DirectHandle<NumberDictionary>,
    computed_properties: DirectHandle<FixedArray>,
    receiver: DirectHandle<JSObject>,
    args: Ptr<RuntimeArguments>,
) -> bool {
    let computed_properties_length = *Ptr::to(&mut computed_properties.ulength()).value_move();
    // Shallow-copy properties template.
    let properties_dictionary = shallow_copy_dictionary_template::<
        _,
        NameDictionaryShape,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { NameDictionary::ENTRY_VALUE_INDEX },
    >(isolate, properties_dictionary_template);
    let elements_dictionary = shallow_copy_dictionary_template::<
        _,
        NumberDictionaryShape,
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
        { NumberDictionary::ENTRY_VALUE_INDEX },
    >(isolate, elements_dictionary_template);
    // Merge computed properties with properties and elements dictionary
    // templates.
    for i in 0..computed_properties_length {
        let flags = Smi::to_int(computed_properties.get(i));
        let value_kind = <BitField<ClassBoilerplateValueKind, 0, 2>>::decode(flags as u32);
        let key_index = BitField::<u32, 2, 29, u32>::decode::<
            { BitField::<u32, 2, 29, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_2 },
        >(flags as u32) as i32;
        let value = Smi::from_int(key_index.wrapping_add(1)); // Value follows name.
        let key = args.at::<Object, Handle<Object>>(key_index);
        // DCHECK(is_name(*key));
        let mut element: u32 = 0;
        let mut name = cast::<Name, Object, _, Handle_2<Name>>(key);
        if name.as_array_index(element.p()) {
            ClassBoilerplate::add_to_elements_template(
                isolate,
                elements_dictionary,
                element,
                key_index,
                value_kind,
                value,
            );
        } else {
            name = isolate.factory().internalize_name_name(name);
            ClassBoilerplate::add_to_properties_template(
                isolate,
                properties_dictionary,
                name,
                key_index,
                value_kind,
                value,
            );
        }
    }
    // Replace all indices with proper methods.
    if !substitute_values::<
        _,
        NameDictionaryShape,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        { NameDictionary::ENTRY_VALUE_INDEX },
    >(isolate, <DirectHandle<NameDictionary>>::from_handle(properties_dictionary), args)
    {
        return false;
    }
    update_protectors(isolate, receiver, DirectHandle::from_handle(properties_dictionary));
    if elements_dictionary.number_of_elements() > 0 {
        if !substitute_values::<
            _,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_VALUE_INDEX },
        >(isolate, <DirectHandle<NumberDictionary>>::from_handle(elements_dictionary), args)
        {
            return false;
        }
        map.set_elements_kind(ElementsKind::DICTIONARY_ELEMENTS);
    }
    // Atomically commit the changes.
    receiver.set_map_isolate::<Isolate>(isolate, map.deref(), RELEASE_STORE);
    receiver.set_raw_properties_or_hash_relaxed_store_tag(
        TaggedUnionSwissNameDictionary::from_tagged(properties_dictionary.deref()),
        RELAXED_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    if elements_dictionary.number_of_elements() > 0 {
        receiver.set_elements(Tagged::from_tagged(elements_dictionary.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
    true
}

pub unsafe fn create_class_prototype(isolate: Ptr<Isolate>) -> DirectHandle<JSObject> {
    // For constant tracking we want to avoid the hassle of handling
    // in-object properties, so create a map with no in-object
    // properties.

    // TODO(ishell) Support caching of zero in-object properties map
    // by object_literal_map_from_cache().
    let map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    DirectHandle::from_handle(isolate.factory().new_js_object_from_map(
        map,
        AllocationType::Young,
        MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ))
}

pub unsafe fn init_class_prototype(
    isolate: Ptr<Isolate>,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    prototype: DirectHandle<JSObject>,
    prototype_parent: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    constructor: DirectHandle<JSFunction>,
    args: Ptr<RuntimeArguments>,
) -> bool {
    let mut map = <DirectHandle<Map>>::with_object(prototype.map(), isolate);
    map = <DirectHandle<Map>>::from_handle(Map::copy_drop_descriptors(isolate, map));
    map.set_is_prototype_map(true);
    Map::set_prototype_isolate(isolate, map, prototype_parent, true);
    isolate
        .update_protectors_on_set_prototype(prototype, DirectHandle::from_direct_handle_js_prototype(prototype_parent));
    constructor.set_prototype_or_initial_map(
        TaggedUnionMapJSReceiver::from_tagged(prototype.deref()),
        RELEASE_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    map.set_constructor(
        TaggedObject::from_tagged_impl(constructor.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let computed_properties =
        <DirectHandle<FixedArray>>::with_object(class_boilerplate.instance_computed_properties(), isolate);
    let elements_dictionary_template = <DirectHandle<NumberDictionary>>::with_object(
        cast::<NumberDictionary, Object, _, Tagged<NumberDictionary>>(class_boilerplate.instance_elements_template()),
        isolate,
    );
    let properties_template =
        Handle::<Object>::with_object_object(class_boilerplate.instance_properties_template(), isolate);
    if is_descriptor_array(properties_template.deref_object()) {
        let descriptors_template = cast::<DescriptorArray, Object, _, Handle_2<DescriptorArray>>(properties_template);
        // The size of the prototype object is known at this point.
        // So we can create it now and then add the rest instance methods to the
        // map.
        add_descriptors_by_template(
            isolate,
            map,
            DirectHandle::from_handle(descriptors_template),
            elements_dictionary_template,
            prototype,
            args,
        )
    } else {
        map.set_is_dictionary_map(true);
        map.set_is_migration_target(false);
        map.set_may_have_interesting_properties(true);
        map.set_construction_counter(Map::NO_SLACK_TRACKING);
        let properties_dictionary_template =
            <DirectHandle<NameDictionary>>::from_handle(cast::<NameDictionary, Object, _, Handle_2<NameDictionary>>(
                properties_template,
            ));
        add_descriptors_by_template_name_dictionary(
            isolate,
            map,
            properties_dictionary_template,
            elements_dictionary_template,
            computed_properties,
            prototype,
            args,
        )
    }
}

pub unsafe fn init_class_constructor(
    isolate: Ptr<Isolate>,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    constructor_parent: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    constructor: DirectHandle<JSFunction>,
    args: Ptr<RuntimeArguments>,
) -> bool {
    let mut map = <DirectHandle<Map>>::with_object(constructor.map(), isolate);
    map = <DirectHandle<Map>>::from_handle(Map::copy_drop_descriptors(isolate, map));
    // DCHECK(map->is_prototype_map());
    if !constructor_parent.is_null() {
        // Set map's prototype without enabling prototype setup mode for superclass
        // because it does not make sense.
        Map::set_prototype_isolate(isolate, map, constructor_parent, false);
        // Ensure that setup mode will never be enabled for superclass.
        JSObject::make_prototypes_fast(
            DirectHandle::from_direct_handle_js_prototype(constructor_parent),
            WhereToStart::StartAtReceiver,
            isolate,
        );
    }
    let elements_dictionary_template = <DirectHandle<NumberDictionary>>::with_object(
        cast::<NumberDictionary, Object, _, Tagged<NumberDictionary>>(class_boilerplate.static_elements_template()),
        isolate,
    );
    let computed_properties =
        <DirectHandle<FixedArray>>::with_object(class_boilerplate.static_computed_properties(), isolate);
    let properties_template =
        Handle::<Object>::with_object_object(class_boilerplate.static_properties_template(), isolate);
    if is_descriptor_array(properties_template.deref_object()) {
        let descriptors_template = cast::<DescriptorArray, Object, _, Handle_2<DescriptorArray>>(properties_template);
        add_descriptors_by_template(
            isolate,
            map,
            DirectHandle::from_handle(descriptors_template),
            elements_dictionary_template,
            DirectHandle::from_direct_handle_js_function(constructor),
            args,
        )
    } else {
        map.set_is_dictionary_map(true);
        map.initialize_descriptors(Tagged::from_tagged_read_only(
            ReadOnlyRoots::from_isolate(isolate).empty_descriptor_array(),
        ));
        map.set_is_migration_target(false);
        map.set_may_have_interesting_properties(true);
        map.set_construction_counter(Map::NO_SLACK_TRACKING);
        let properties_dictionary_template =
            <DirectHandle<NameDictionary>>::from_handle(cast::<NameDictionary, Object, _, Handle_2<NameDictionary>>(
                properties_template,
            ));
        add_descriptors_by_template_name_dictionary(
            isolate,
            map,
            properties_dictionary_template,
            elements_dictionary_template,
            computed_properties,
            DirectHandle::from_direct_handle_js_function(constructor),
            args,
        )
    }
}

pub unsafe fn define_class(
    isolate: Ptr<Isolate>,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    super_class: DirectHandle<Object, Handle<Object>>,
    constructor: DirectHandle<JSFunction>,
    args: Ptr<RuntimeArguments>,
) -> MaybeDirectHandle<Object> {
    let mut prototype_parent = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
    let mut constructor_parent = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
    if is_the_hole_object(super_class.deref_object()) {
        prototype_parent =
            DirectHandle::<JSPrototype, Handle<JSPrototype>>::from_handle_js_object(isolate.initial_object_prototype());
    } else if is_null_object(super_class.deref_object()) {
        prototype_parent =
            DirectHandle::<JSPrototype, Handle<JSPrototype>>::from_handle_null(isolate.factory().null_value());
    } else if is_constructor(super_class.deref_object()) {
        // DCHECK(!is_js_function(*super_class) || !is_resumable_function(Cast<JSFunction>(super_class)->shared()->kind()));
        let mut maybe_prototype_parent = DirectHandle::<Object, Handle<Object>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(
            maybe_prototype_parent.p(),
            Runtime::get_object_property(
                isolate,
                cast::<JSAny, Object, _, _>(super_class),
                DirectHandle::from_handle_internalized_string(isolate.factory().prototype_string()),
                DirectHandle::new(),
                Ptr::null()
            )
        );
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
        >(maybe_prototype_parent, prototype_parent.p())
        {
            throw_new_error!(
                isolate,
                new_type_error_with_args_object_direct_handle(
                    MessageTemplate::PrototypeParentNotAnObject,
                    maybe_prototype_parent
                )
            );
        }
        // Create new handle to avoid |constructor_parent| corruption because of
        // |super_class| handle value overwriting via storing to
        // args[ClassBoilerplate::PROTOTYPE_ARGUMENT_INDEX] below.
        constructor_parent = direct_handle_tagged::<JSPrototype, _, Handle<JSPrototype>>(
            cast::<JSPrototype, Object, _, TaggedUnion<JSPrototype>>(super_class.deref_object()),
            isolate,
        );
    } else {
        throw_new_error!(
            isolate,
            new_type_error_with_args_object_direct_handle(MessageTemplate::ExtendsValueNotConstructor, super_class)
        );
    }
    let prototype = create_class_prototype(isolate);
    // DCHECK_EQ(*constructor, args[ClassBoilerplate::CONSTRUCTOR_ARGUMENT_INDEX]);
    // Temporarily change ClassBoilerplate::PROTOTYPE_ARGUMENT_INDEX for the
    // subsequent calls, but use a scope to make sure to change it back before
    // returning, to not corrupt the caller's argument frame (in particular, for
    // the interpreter, to not clobber the register frame).
    let _set_prototype_value_scope = rt::scoped(ChangeValueScope::new(
        isolate,
        args,
        ClassBoilerplate::PROTOTYPE_ARGUMENT_INDEX as i32,
        TaggedObject::from_tagged_impl(prototype.deref().base.base),
    ));
    if !init_class_constructor(isolate, class_boilerplate, constructor_parent, constructor, args)
        || !init_class_prototype(isolate, class_boilerplate, prototype, prototype_parent, constructor, args)
    {
        rt::dcheck!(isolate.has_exception());
        return MaybeDirectHandle::new();
    }
    if V8_FLAGS.log_maps.to_value() {
        let empty_map = <DirectHandle<Map>>::new();
        if V8_FLAGS.log.to_value() {
            isolate.v8_file_logger().map_event(
                c"InitialMap".p(),
                empty_map,
                direct_handle_tagged::<Map, _, Handle_2<Map>>(constructor.map(), isolate),
                c"init class constructor".p(),
                <DirectHandle<HeapObject>>::from_handle_string(SharedFunctionInfo::debug_name(
                    isolate,
                    direct_handle_tagged(constructor.shared(), isolate),
                    AllowAllocation::new(true),
                )),
            );
        }
        log!(
            isolate,
            map_event(
                c"InitialMap".p(),
                empty_map,
                direct_handle_tagged::<Map, _, Handle_2<Map>>(prototype.map(), isolate),
                c"init class prototype".p()
            )
        );
    }
    MaybeDirectHandle::from_direct_handle_js_object(prototype)
}

pub unsafe fn runtime_define_class(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_define_class_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_class_impl(mut args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_LE(ClassBoilerplate::FIRST_DYNAMIC_ARGUMENT_INDEX, args.length());
    let class_boilerplate =
        <DirectHandle<ClassBoilerplate>>::from_handle(args.at::<ClassBoilerplate, Handle_2<ClassBoilerplate>>(0));
    let constructor = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(1));
    let super_class = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    // DCHECK_EQ(class_boilerplate->arguments_count(), args.length());
    return_result_or_failure!(isolate, define_class(isolate, class_boilerplate, super_class, constructor, args.p()));
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SuperMode {
    Load,
    Store,
}

pub unsafe fn get_super_holder(
    isolate: Ptr<Isolate>,
    home_object_proto: DirectHandle<Object, Handle<Object>>,
    mode: SuperMode,
    key: Ptr<PropertyKey>,
) -> MaybeDirectHandle<JSReceiver> {
    if !is_js_receiver(home_object_proto.deref_object()) {
        let message: MessageTemplate = if matches!(mode, SuperMode::Load) {
            MessageTemplate::NonObjectPropertyLoadWithProperty
        } else {
            MessageTemplate::NonObjectPropertyStoreWithProperty
        };
        let name = key.get_name(isolate);
        throw_new_error!(isolate, new_type_error_with_2_args_name_object(message, home_object_proto, name));
    }
    MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(home_object_proto))
}

pub unsafe fn load_from_super(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSAny, Handle<JSAny>>,
    home_object_proto: DirectHandle<Object, Handle<Object>>,
    key: Ptr<PropertyKey>,
) -> MaybeDirectHandle<Object> {
    let mut holder = <DirectHandle<JSReceiver>>::new();
    assign_return_on_exception!(holder.p(), get_super_holder(isolate, home_object_proto, SuperMode::Load, key));
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *key,
            DirectHandle::from_direct_handle_js_receiver(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_on_exception_2!(result.p(), Object::get_property(it, false));
    MaybeDirectHandle::from_direct_handle_2(result)
}

pub unsafe fn get_home_object_prototype(
    isolate: Ptr<Isolate>,
    home_object: DirectHandle<JSObject>,
) -> MaybeDirectHandle<Object> {
    if is_access_check_needed_heap_object(home_object.deref().base)
        && !isolate.may_access(DirectHandle::from_handle(isolate.native_context()), home_object)
    {
        return_on_exception!(isolate.report_failed_access_check(home_object));
        unreachable!();
    }
    rt::local!(
        iter = PrototypeIterator::construct(
            isolate,
            DirectHandle::from_direct_handle_js_object(home_object),
            WhereToStart::StartAtPrototype,
            WhereToEnd::END_AT_NULL
        )
    );
    MaybeDirectHandle::<Object>::from_direct_handle_js_prototype(PrototypeIterator::get_current_with_iterator::<
        JSPrototype,
        Handle<JSPrototype>,
    >(iter))
}

pub unsafe fn runtime_load_from_super(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_from_super_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_from_super_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let home_object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(1));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(2));
    let mut home_object_proto = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        home_object_proto.p(),
        get_home_object_prototype(isolate, home_object)
    );
    rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
    return_result_or_failure!(isolate, load_from_super(isolate, receiver, home_object_proto, key));
}

pub unsafe fn runtime_load_keyed_from_super(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_load_keyed_from_super_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_keyed_from_super_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let home_object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(1));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let mut home_object_proto = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        home_object_proto.p(),
        get_home_object_prototype(isolate, home_object)
    );
    let mut success = false;
    rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, success.p()));
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return_result_or_failure!(isolate, load_from_super(isolate, receiver, home_object_proto, lookup_key));
}

pub unsafe fn store_to_super(
    isolate: Ptr<Isolate>,
    home_object_proto: DirectHandle<Object, Handle<Object>>,
    receiver: DirectHandle<JSAny, Handle<JSAny>>,
    key: Ptr<PropertyKey>,
    value: DirectHandle<Object, Handle<Object>>,
    store_origin: StoreOrigin,
) -> MaybeDirectHandle<Object> {
    let mut holder = <DirectHandle<JSReceiver>>::new();
    assign_return_on_exception!(holder.p(), get_super_holder(isolate, home_object_proto, SuperMode::Store, key));
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *key,
            DirectHandle::from_direct_handle_js_receiver(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    maybe_return!(
        Object::set_super_property(it, value, store_origin, nothing::<ShouldThrow>()),
        MaybeDirectHandle::<Object>::new()
    );
    MaybeDirectHandle::from_direct_handle_2(value)
}

pub unsafe fn runtime_store_to_super(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_to_super_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_to_super_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let home_object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(1));
    let name = <DirectHandle<Name>>::from_handle(args.at::<Name, Handle_2<Name>>(2));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(3));
    let mut home_object_proto = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        home_object_proto.p(),
        get_home_object_prototype(isolate, home_object)
    );
    rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
    return_result_or_failure!(
        isolate,
        store_to_super(isolate, home_object_proto, receiver, key, value, StoreOrigin::Named)
    );
}

pub unsafe fn runtime_store_keyed_to_super(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_store_keyed_to_super_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_keyed_to_super_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(4, args.length());
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(0));
    let home_object = <DirectHandle<JSObject>>::from_handle(args.at::<JSObject, Handle_2<JSObject>>(1));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(3));
    let mut home_object_proto = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(
        isolate,
        home_object_proto.p(),
        get_home_object_prototype(isolate, home_object)
    );
    let mut success = false;
    rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, success.p()));
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return_result_or_failure!(
        isolate,
        store_to_super(isolate, home_object_proto, receiver, lookup_key, value, StoreOrigin::MaybeKeyed)
    );
}
