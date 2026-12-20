// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-classes.cc

use crate::include::v8_local_handle::New;
use crate::include::v8_maybe::{NULL_MAYBE, nothing_should_throw};
use crate::opaque::{AllowAllocationTag, HeapObjectSizeTag};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_2, BitFieldU32_2_29, BitFieldValueKind};
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationType, ArgumentsType, NewJSObjectType, RELAXED_STORE, RELEASE_STORE, StoreOrigin, WhereToStart,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::arguments::{Arguments, ChangeValueScope};
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_on_exception, maybe_return, return_result_or_failure,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleNullJSPrototype, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::dictionary;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_object_direct_handle};
use crate::src::objects::contexts::{Context, ContextField, NativeContext};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    BaseNameDictionaryShape, GetMap, NameDictionary, NameDictionaryShape, NumberDictionary, NumberDictionaryBaseShape,
    NumberDictionaryShape,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{EntryToIndex, HashTable, HashTableBase};
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_descriptor_array, is_js_function, is_js_receiver, is_oddball,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::literal_objects::ClassBoilerplate;
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    CastTraitsJSReceiver, Object, WriteBarrierMode, is_access_check_needed_heap_object, is_constructor,
};
use crate::src::objects::oddball::{CastTraitsNull, Null};
use crate::src::objects::oddball_predicates::{is_null_object, is_the_hole_object};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyConstness, PropertyDetails, PropertyKind, PropertyLocation};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedJSPrototype, TaggedMaybeObject, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::union::{
    Union, UnionFixedArrayBaseSwissNameDictionary, UnionHeapNumberBigInt, UnionMapTheHole, UnionSwissNameDictionary,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime::Runtime;

pub unsafe fn runtime_throw_unsupported_super_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_throw_unsupported_super_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_unsupported_super_error_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_reference_error(Isolate::factory(isolate), MessageTemplate::UnsupportedSuper)
                .deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_throw_constructor_non_callable_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_throw_constructor_non_callable_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_constructor_non_callable_error_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let constructor = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(0));
    let name = DirectHandle::<String>::with_object(
        SharedFunctionInfo::name(JSFunction::shared(constructor.arrow().arrow().arrow()).arrow()),
        isolate,
    );
    let context = DirectHandle::<Context>::with_object(
        <Tagged<Context>>::from_tagged::<NativeContext>(JSFunction::native_context(
            constructor.arrow().arrow().arrow(),
        )),
        isolate,
    );
    let realm_type_error_function = DirectHandle::<JSFunction>::with_object(
        cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(Context::get_no_cell(
            context.arrow().arrow().arrow(),
            ContextField::TYPE_ERROR_FUNCTION_INDEX as i32,
        )),
        isolate,
    );
    if String::length(name.arrow().arrow().arrow()) == 0 {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_error_js_function_js_function(
                    Isolate::factory(isolate),
                    realm_type_error_function,
                    MessageTemplate::AnonymousConstructorNonCallable,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_error_js_function::<DirectHandle<String>, String>(
                Isolate::factory(isolate),
                realm_type_error_function,
                MessageTemplate::ConstructorNonCallable,
                name,
            )
            .deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_throw_static_prototype_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_throw_static_prototype_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_static_prototype_error_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::StaticPrototype).deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_throw_super_already_called_error(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_throw_super_already_called_error_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_super_already_called_error_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_reference_error(Isolate::factory(isolate), MessageTemplate::SuperAlreadyCalled)
                .deref()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_throw_super_not_called(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_throw_super_not_called_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_super_not_called_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_reference_error(Isolate::factory(isolate), MessageTemplate::SuperNotCalled).deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn throw_not_super_constructor(
    isolate: *mut Isolate,
    constructor: DirectHandle<Object>,
    function: DirectHandle<JSFunction>,
) -> TaggedObject {
    let mut super_name: DirectHandle<String> = if is_js_function(constructor.deref_object()) {
        direct_handle_tagged::<Tagged<String>, String>(
            SharedFunctionInfo::name(
                JSFunction::shared(
                    cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(constructor)
                        .arrow()
                        .arrow()
                        .arrow(),
                )
                .arrow(),
            ),
            isolate,
        )
    } else if is_oddball(constructor.deref_object()) {
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::null_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    } else {
        Object::no_side_effects_to_string(isolate, constructor)
    };
    // null constructor
    if String::length(super_name.arrow().arrow().arrow()) == 0 {
        super_name =
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::null_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
    }
    let function_name = Handle::<String>::with_object(
        SharedFunctionInfo::name(JSFunction::shared(function.arrow().arrow().arrow()).arrow()),
        isolate,
    );
    // anonymous class
    if String::length(function_name.arrow().arrow()) == 0 {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args::<DirectHandle<String>, String>(
                    Isolate::factory(isolate),
                    MessageTemplate::NotSuperConstructorAnonymousClass,
                    super_name,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    return Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_args_and_args_string_string_direct_handle(
                Isolate::factory(isolate),
                MessageTemplate::NotSuperConstructor,
                super_name,
                function_name,
            )
            .deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
}

pub unsafe fn runtime_throw_not_super_constructor(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_throw_not_super_constructor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_throw_not_super_constructor_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let constructor = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let function = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(1));
    throw_not_super_constructor(isolate, constructor, function)
}

pub trait KeyToName<Dictionary>: Sized {
    unsafe fn key_to_name(isolate: *mut Isolate, key: Handle<Object>) -> Handle<Name>;
}

pub unsafe fn key_to_name(isolate: *mut Isolate, key: Handle<Object>) -> Handle<Name> {
    cast::<Handle<Object>, Handle<Name>, Name, Object>(key)
}

impl KeyToName<NameDictionary> for *mut Isolate {
    #[inline(always)]
    unsafe fn key_to_name(isolate: Self, key: Handle<Object>) -> Handle<Name> { key_to_name(isolate, key) }
}

pub unsafe fn key_to_name_number_dictionary(isolate: *mut Isolate, key: Handle<Object>) -> Handle<Name> {
    Handle::from_handle::<String>(FactoryBase::<Factory>::number_to_string_with_number(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        DirectHandle::<Object>::from_handle(key),
        NumberCacheMode::Both,
    ))
}

impl KeyToName<NumberDictionary> for *mut Isolate {
    #[inline(always)]
    unsafe fn key_to_name(isolate: Self, key: Handle<Object>) -> Handle<Name> {
        key_to_name_number_dictionary(isolate, key)
    }
}

/// Gets |index|'th argument which may be a class constructor object, a class
/// prototype object or a class method. In the latter case the following
/// post-processing may be required:
/// 1) set method's name to a concatenation of |name_prefix| and |key| if the
///    method's shared function info indicates that method does not have a
///    shared name.
pub unsafe fn get_method_and_set_name<Dictionary: Copy>(
    isolate: *mut Isolate,
    args: *mut Arguments<{ ArgumentsType::Runtime as i32 }>,
    index: TaggedSmi,
    name_prefix: DirectHandle<String>,
    key: Handle<Object>,
) -> MaybeDirectHandle<Object>
where
    *mut Isolate: KeyToName<Dictionary>,
{
    let int_index = index.value();
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::FIRST_DYNAMIC_ARGUMENT_INDEX as i32 {
        return MaybeDirectHandle::from_handle::<Object>((*args).at::<Object>(int_index));
    }
    let method = DirectHandle::<JSFunction>::from_handle((*args).at::<JSFunction>(int_index));
    if !SharedFunctionInfo::has_shared_name(JSFunction::shared(method.arrow().arrow().arrow()).arrow()) {
        // TODO(ishell): method does not have a shared name at this point only if
        // the key is a computed property name. However, the bytecode generator
        // explicitly generates ToName bytecodes to ensure that the computed
        // property name is properly converted to Name. So, we can actually be smart
        // here and avoid converting Smi keys back to Name.
        let name =
            DirectHandle::<Name>::from_handle(<*mut Isolate as KeyToName<Dictionary>>::key_to_name(isolate, key));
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
    isolate: *mut Isolate,
    args: *mut Arguments<{ ArgumentsType::Runtime as i32 }>,
    index: TaggedObject,
) -> TaggedObject {
    let int_index = Smi::to_int(index);
    // Class constructor and prototype values do not require post processing.
    if int_index < ClassBoilerplate::FIRST_DYNAMIC_ARGUMENT_INDEX as i32 {
        return (*args).index(int_index);
    }
    let method = DirectHandle::<JSFunction>::from_handle((*args).at::<JSFunction>(int_index));
    TaggedObject::from_tagged_impl(method.deref().base.base)
}

pub unsafe fn shallow_copy_dictionary_template<Dictionary: Copy, T: Copy, const N: i32>(
    isolate: *mut Isolate,
    dictionary_template: DirectHandle<Dictionary>,
) -> Handle<Dictionary>
where
    DirectHandle<FixedArray>: New<DirectHandle<Dictionary>, Dictionary>,
    Dictionary: GetMap,
    HashTable<Dictionary, T>: EntryToIndex,
{
    let dictionary =
        dictionary::Dictionary::<Dictionary, T>::shallow_copy(isolate, dictionary_template, AllocationType::Young);
    // Clone all AccessorPairs in the dictionary.
    let mut range = HashTableBase::iterate_entries(dictionary.arrow().arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        let value = dictionary::Dictionary::<Dictionary, T>::value_at::<N>(
            dictionary.arrow().arrow() as *mut dictionary::Dictionary<Dictionary, T>,
            i,
        );
        if is_accessor_pair(value) {
            let mut pair = DirectHandle::<AccessorPair>::with_object(
                cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value),
                isolate,
            );
            pair = AccessorPair::copy(isolate, pair);
            dictionary::Dictionary::<Dictionary, T>::value_at_put::<N>(
                dictionary.arrow().arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                i,
                TaggedObject::from_tagged_impl(pair.deref().base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        InternalIndex::inc(&raw mut begin);
    }
    dictionary
}

pub unsafe fn substitute_values<Dictionary: Copy, T: Copy, const N: i32>(
    isolate: *mut Isolate,
    dictionary: DirectHandle<Dictionary>,
    args: *mut Arguments<{ ArgumentsType::Runtime as i32 }>,
) -> bool
where
    HashTable<Dictionary, T>: EntryToIndex,
    *mut Isolate: KeyToName<Dictionary>,
{
    // Replace all indices with proper methods.
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let mut range = HashTableBase::iterate_entries(dictionary.arrow().arrow().arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let maybe_key = HashTable::<Dictionary, T>::key_at(
                dictionary.arrow().arrow().arrow() as *mut HashTable<Dictionary, T>,
                i,
            );
            if !HashTable::<Dictionary, T>::is_key(roots, maybe_key) {
                break 'next;
            }
            let key = Handle::<Object>::with_object_object(maybe_key, isolate);
            let value = Handle::<Object>::with_object_object(
                dictionary::Dictionary::<Dictionary, T>::value_at::<N>(
                    dictionary.arrow().arrow().arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                    i,
                ),
                isolate,
            );
            if is_accessor_pair(value.deref_object()) {
                let pair = cast::<Handle<Object>, Handle<AccessorPair>, AccessorPair, Object>(value);
                let mut tmp = AccessorPair::getter(pair.arrow().arrow());
                if is_smi_object(tmp) {
                    let mut result = DirectHandle::<Object>::new();
                    if !get_method_and_set_name::<Dictionary>(
                        isolate,
                        args,
                        cast::<TaggedObject, TaggedSmi, Smi, Object>(tmp),
                        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::get_string(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        )),
                        key,
                    )
                    .to(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_getter(
                        pair.arrow().arrow(),
                        result.deref_object(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                tmp = AccessorPair::setter(pair.arrow().arrow());
                if is_smi_object(tmp) {
                    let mut result = DirectHandle::<Object>::new();
                    if !get_method_and_set_name::<Dictionary>(
                        isolate,
                        args,
                        cast::<TaggedObject, TaggedSmi, Smi, Object>(tmp),
                        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::set_string_2(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        )),
                        key,
                    )
                    .to(&raw mut result)
                    {
                        return false;
                    }
                    AccessorPair::set_setter(
                        pair.arrow().arrow(),
                        result.deref_object(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            } else if is_smi_object(value.deref_object()) {
                let mut result = DirectHandle::<Object>::new();
                if !get_method_and_set_name::<Dictionary>(
                    isolate,
                    args,
                    cast::<TaggedObject, TaggedSmi, Smi, Object>(value.deref_object()),
                    DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    )),
                    key,
                )
                .to(&raw mut result)
                {
                    return false;
                }
                dictionary::Dictionary::<Dictionary, T>::value_at_put::<N>(
                    dictionary.arrow().arrow().arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                    i,
                    result.deref_object(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    true
}

pub unsafe fn update_protectors(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSObject>,
    properties_dictionary: DirectHandle<NameDictionary>,
) {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let mut range =
        HashTableBase::iterate_entries(properties_dictionary.arrow().arrow().arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let maybe_key = HashTable::<NameDictionary, NameDictionaryShape>::key_at(
                properties_dictionary.arrow().arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                i,
            );
            if !HashTable::<NameDictionary, NameDictionaryShape>::is_key(roots, maybe_key) {
                break 'next;
            }
            let name =
                DirectHandle::<Name>::with_object(cast::<TaggedObject, Tagged<Name>, Name, Object>(maybe_key), isolate);
            LookupIterator::update_protector_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(receiver),
                name,
                MaybeDirectHandle::<Object>::new(),
                MaybeDirectHandle::<Object>::new(),
            );
        }
        InternalIndex::inc(&raw mut begin);
    }
}

pub unsafe fn update_protectors_descriptor_array(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSObject>,
    properties_template: DirectHandle<DescriptorArray>,
) {
    let nof_descriptors = DescriptorArray::number_of_descriptors(properties_template.arrow().arrow().arrow()) as i32;
    let mut range = InternalIndexRange::new(nof_descriptors as usize);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        let name = DirectHandle::<Name>::with_object(
            DescriptorArray::get_key(properties_template.arrow().arrow().arrow(), i),
            isolate,
        );
        LookupIterator::update_protector_isolate(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_object(receiver),
            name,
            MaybeDirectHandle::<Object>::new(),
            MaybeDirectHandle::<Object>::new(),
        );
        InternalIndex::inc(&raw mut begin);
    }
}

pub unsafe fn add_descriptors_by_template(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    descriptors_template: DirectHandle<DescriptorArray>,
    elements_dictionary_template: DirectHandle<NumberDictionary>,
    receiver: DirectHandle<JSObject>,
    args: *mut Arguments<{ ArgumentsType::Runtime as i32 }>,
) -> bool {
    let nof_descriptors = DescriptorArray::number_of_descriptors(descriptors_template.arrow().arrow().arrow()) as i32;
    let descriptors = DirectHandle::<DescriptorArray>::from_handle(DescriptorArray::allocate::<Isolate, Factory>(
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
        DirectHandle::<NumberDictionary>::from_handle(shallow_copy_dictionary_template::<
            NumberDictionary,
            NumberDictionaryShape,
            { NumberDictionary::ENTRY_VALUE_INDEX },
        >(isolate, elements_dictionary_template))
    };
    // Count the number of properties that must be in the instance and
    // create the property array to hold the constants.
    let mut count: u32 = 0;
    let mut range = InternalIndexRange::new(nof_descriptors as usize);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        let mut details = DescriptorArray::get_details(descriptors_template.arrow().arrow().arrow(), i);
        if matches!(details.location(), PropertyLocation::Descriptor) && matches!(details.kind(), PropertyKind::Data) {
            count = count.wrapping_add(1);
        }
        InternalIndex::inc(&raw mut begin);
    }
    let property_array = Factory::new_property_array(Isolate::factory(isolate), count, AllocationType::Young);
    // Read values from |descriptors_template| and store possibly post-processed
    // values into "instantiated" |descriptors| array.
    let mut field_index: i32 = 0;
    let in_object_field_count = Map::get_in_object_properties(map.arrow().arrow().arrow());
    let mut range_2 = InternalIndexRange::new(nof_descriptors as usize);
    let mut begin_2 = InternalIndexRange::begin(&raw mut range_2);
    let end_2 = InternalIndexRange::end(&raw mut range_2);
    while begin_2.ne(end_2) {
        let i = InternalIndex::deref(&raw mut begin_2);
        let mut value = DescriptorArray::get_strong_value(descriptors_template.arrow().arrow().arrow(), i);
        if is_accessor_pair(value) {
            let pair = AccessorPair::copy(
                isolate,
                direct_handle_tagged::<Tagged<AccessorPair>, AccessorPair>(
                    cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value),
                    isolate,
                ),
            );
            TaggedObject::assign(&raw mut value, pair.deref().base.base);
        }
        let name = DescriptorArray::get_key(descriptors_template.arrow().arrow().arrow(), i);
        // TODO(v8:5799): consider adding a ClassBoilerplate flag
        // "has_interesting_properties".
        if Name::is_interesting(name.arrow(), isolate) {
            Map::set_may_have_interesting_properties(map.arrow().arrow().arrow(), true);
        }
        let mut details = DescriptorArray::get_details(descriptors_template.arrow().arrow().arrow(), i);
        if matches!(details.location(), PropertyLocation::Descriptor) {
            if matches!(details.kind(), PropertyKind::Data) {
                if is_smi_object(value) {
                    value = get_method_with_shared_name(isolate, args, value);
                }
                details = details.copy_with_representation(Object::optimal_representation(value));
            } else if is_accessor_pair(value) {
                let pair = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value);
                let mut tmp = AccessorPair::getter(pair.arrow());
                if is_smi_object(tmp) {
                    AccessorPair::set_getter(
                        pair.arrow(),
                        get_method_with_shared_name(isolate, args, tmp),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
                tmp = AccessorPair::setter(pair.arrow());
                if is_smi_object(tmp) {
                    AccessorPair::set_setter(
                        pair.arrow(),
                        get_method_with_shared_name(isolate, args, tmp),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
        } else {
            unreachable!();
        }
        if matches!(details.location(), PropertyLocation::Descriptor) && matches!(details.kind(), PropertyKind::Data) {
            let is_inobject = field_index < in_object_field_count;
            let field_offset: i32 = if is_inobject {
                Map::get_in_object_property_offset(map.arrow().arrow().arrow(), field_index)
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
            PropertyArray::set(property_array.arrow().arrow().arrow(), field_index, value);
            field_index = field_index.wrapping_add(1);
            DescriptorArray::set_name(
                descriptors.arrow().arrow().arrow(),
                i,
                name,
                TaggedMaybeObject::from_tagged_field_type(FieldType::any()),
                details,
            );
        } else {
            DescriptorArray::set_name(
                descriptors.arrow().arrow().arrow(),
                i,
                name,
                TaggedMaybeObject::from_tagged_object(value),
                details,
            );
        }
        InternalIndex::inc(&raw mut begin_2);
    }
    update_protectors_descriptor_array(isolate, receiver, descriptors_template);
    Map::initialize_descriptors(map.arrow().arrow().arrow(), descriptors.deref());
    if HashTableBase::number_of_elements(elements_dictionary.arrow().arrow().arrow() as *const HashTableBase) > 0 {
        if !substitute_values::<NumberDictionary, NumberDictionaryShape, { NumberDictionary::ENTRY_VALUE_INDEX }>(
            isolate,
            elements_dictionary,
            args,
        ) {
            return false;
        }
        Map::set_elements_kind(map.arrow().arrow().arrow(), ElementsKind::DICTIONARY_ELEMENTS);
    }
    if count > 0 {
        Map::set_out_of_object_unused_property_fields(map.arrow().arrow().arrow(), 0);
    }
    // Atomically commit the changes.
    HeapObject::set_map_isolate::<Isolate>(
        receiver.arrow().arrow().arrow() as *mut HeapObject,
        isolate,
        map.deref(),
        RELEASE_STORE,
    );
    if HashTableBase::number_of_elements(elements_dictionary.arrow().arrow().arrow() as *const HashTableBase) > 0 {
        JSObject::set_elements(
            receiver.arrow().arrow().arrow(),
            <Tagged<FixedArrayBase>>::from_tagged::<NumberDictionary>(elements_dictionary.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PropertyArray::length(
        property_array.arrow().arrow().arrow(),
    )) > 0
    {
        JSReceiver::set_properties(
            receiver.arrow().arrow().arrow() as *mut JSReceiver,
            <TaggedUnion<UnionFixedArrayBaseSwissNameDictionary>>::from_tagged::<PropertyArray>(property_array.deref()),
        );
    }
    true
}

pub unsafe fn add_descriptors_by_template_name_dictionary(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    properties_dictionary_template: DirectHandle<NameDictionary>,
    elements_dictionary_template: DirectHandle<NumberDictionary>,
    computed_properties: DirectHandle<FixedArray>,
    receiver: DirectHandle<JSObject>,
    args: *mut Arguments<{ ArgumentsType::Runtime as i32 }>,
) -> bool {
    let computed_properties_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
        computed_properties.arrow().arrow().arrow() as *const FixedArrayBase,
    ));
    // Shallow-copy properties template.
    let properties_dictionary = shallow_copy_dictionary_template::<
        NameDictionary,
        NameDictionaryShape,
        { NameDictionary::ENTRY_VALUE_INDEX },
    >(isolate, properties_dictionary_template);
    let elements_dictionary = shallow_copy_dictionary_template::<
        NumberDictionary,
        NumberDictionaryShape,
        { NumberDictionary::ENTRY_VALUE_INDEX },
    >(isolate, elements_dictionary_template);
    // Merge computed properties with properties and elements dictionary
    // templates.
    for i in 0..computed_properties_length {
        let flags = Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            computed_properties.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i,
        ));
        let value_kind = BitFieldValueKind::decode_value_kind(flags as u32);
        let key_index =
            BitFieldU32_2_29::decode_u32_3::<{ BitFieldU32_2_29::MASK_U32 }, { BIT_FIELD_SHIFT_2 }>(flags as u32)
                as i32;
        let value = Smi::from_int(key_index.wrapping_add(1)); // Value follows name.
        let key = (*args).at::<Object>(key_index);
        let mut element: u32 = 0;
        let mut name = cast::<Handle<Object>, Handle<Name>, Name, Object>(key);
        if Name::as_array_index(name.arrow().arrow(), &raw mut element) {
            ClassBoilerplate::add_to_elements_template::<Isolate, NumberDictionaryBaseShape, Factory>(
                isolate,
                elements_dictionary,
                element,
                key_index,
                value_kind,
                value,
            );
        } else {
            name = Factory::internalize_name_name(Isolate::factory(isolate), name);
            ClassBoilerplate::add_to_properties_template::<Isolate, NameDictionary, BaseNameDictionaryShape, Factory>(
                isolate,
                properties_dictionary,
                name,
                key_index,
                value_kind,
                value,
            );
            if Name::is_interesting(name.arrow().arrow(), isolate) {
                // TODO(pthier): Add flags to swiss dictionaries.
                NameDictionary::set_may_have_interesting_properties(properties_dictionary.arrow().arrow(), true);
            }
        }
    }
    // Replace all indices with proper methods.
    if !substitute_values::<NameDictionary, NameDictionaryShape, { NameDictionary::ENTRY_VALUE_INDEX }>(
        isolate,
        DirectHandle::<NameDictionary>::from_handle(properties_dictionary),
        args,
    ) {
        return false;
    }
    update_protectors(isolate, receiver, DirectHandle::<NameDictionary>::from_handle(properties_dictionary));
    if HashTableBase::number_of_elements(elements_dictionary.arrow().arrow() as *const HashTableBase) > 0 {
        if !substitute_values::<NumberDictionary, NumberDictionaryShape, { NumberDictionary::ENTRY_VALUE_INDEX }>(
            isolate,
            DirectHandle::<NumberDictionary>::from_handle(elements_dictionary),
            args,
        ) {
            return false;
        }
        Map::set_elements_kind(map.arrow().arrow().arrow(), ElementsKind::DICTIONARY_ELEMENTS);
    }
    // Atomically commit the changes.
    HeapObject::set_map_isolate::<Isolate>(
        receiver.arrow().arrow().arrow() as *mut HeapObject,
        isolate,
        map.deref(),
        RELEASE_STORE,
    );
    JSReceiver::set_raw_properties_or_hash_relaxed_store_tag(
        receiver.arrow().arrow().arrow() as *mut JSReceiver,
        TaggedUnion::<UnionSwissNameDictionary, TaggedObject>::from_tagged::<NameDictionary>(
            properties_dictionary.deref(),
        ),
        RELAXED_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    if HashTableBase::number_of_elements(elements_dictionary.arrow().arrow() as *const HashTableBase) > 0 {
        JSObject::set_elements(
            receiver.arrow().arrow().arrow(),
            <Tagged<FixedArrayBase>>::from_tagged::<NumberDictionary>(elements_dictionary.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    true
}

pub unsafe fn create_class_prototype(isolate: *mut Isolate) -> DirectHandle<JSObject> {
    // For constant tracking we want to avoid the hassle of handling
    // in-object properties, so create a map with no in-object
    // properties.

    // TODO(ishell) Support caching of zero in-object properties map
    // by object_literal_map_from_cache().
    let map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
    DirectHandle::from_handle(Factory::new_js_object_from_map(
        Isolate::factory(isolate),
        map,
        AllocationType::Young,
        MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
        NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
    ))
}

pub unsafe fn init_class_prototype(
    isolate: *mut Isolate,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    prototype: DirectHandle<JSObject>,
    prototype_parent: DirectHandleNullJSPrototype,
    constructor: DirectHandle<JSFunction>,
    args: *mut Arguments<{ ArgumentsType::Runtime as i32 }>,
) -> bool {
    let mut map = DirectHandle::<Map>::with_object(
        HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject),
        isolate,
    );
    map = DirectHandle::<Map>::from_handle(Map::copy_drop_descriptors(isolate, map));
    Map::set_is_prototype_map(map.arrow().arrow().arrow(), true);
    Map::set_prototype_isolate(isolate, map, prototype_parent, true);
    Isolate::update_protectors_on_set_prototype(
        isolate,
        prototype,
        DirectHandle::<Object>::from_direct_handle_js_prototype(prototype_parent),
    );
    JSFunction::set_prototype_or_initial_map(
        constructor.arrow().arrow().arrow(),
        <TaggedUnion<UnionMapTheHole>>::from_tagged::<JSObject>(prototype.deref()),
        RELEASE_STORE,
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    Map::set_constructor(
        map.arrow().arrow().arrow(),
        TaggedObject::from_tagged_impl(constructor.deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let computed_properties = DirectHandle::<FixedArray>::with_object(
        ClassBoilerplate::instance_computed_properties(class_boilerplate.arrow().arrow().arrow()),
        isolate,
    );
    let elements_dictionary_template = DirectHandle::<NumberDictionary>::with_object(
        cast::<TaggedObject, Tagged<NumberDictionary>, NumberDictionary, Object>(
            ClassBoilerplate::instance_elements_template(class_boilerplate.arrow().arrow().arrow()),
        ),
        isolate,
    );
    let properties_template = Handle::<Object>::with_object_object(
        ClassBoilerplate::instance_properties_template(class_boilerplate.arrow().arrow().arrow()),
        isolate,
    );
    if is_descriptor_array(properties_template.deref_object()) {
        let descriptors_template =
            cast::<Handle<Object>, Handle<DescriptorArray>, DescriptorArray, Object>(properties_template);
        // The size of the prototype object is known at this point.
        // So we can create it now and then add the rest instance methods to the
        // map.
        add_descriptors_by_template(
            isolate,
            map,
            DirectHandle::<DescriptorArray>::from_handle(descriptors_template),
            elements_dictionary_template,
            prototype,
            args,
        )
    } else {
        Map::set_is_dictionary_map(map.arrow().arrow().arrow(), true);
        Map::set_is_migration_target(map.arrow().arrow().arrow(), false);
        Map::set_may_have_interesting_properties(map.arrow().arrow().arrow(), true);
        Map::set_construction_counter(map.arrow().arrow().arrow(), Map::NO_SLACK_TRACKING);
        let properties_dictionary_template = DirectHandle::<NameDictionary>::from_handle(cast::<
            Handle<Object>,
            Handle<NameDictionary>,
            NameDictionary,
            Object,
        >(properties_template));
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
    isolate: *mut Isolate,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    constructor_parent: DirectHandleNullJSPrototype,
    constructor: DirectHandle<JSFunction>,
    args: *mut Arguments<{ ArgumentsType::Runtime as i32 }>,
) -> bool {
    let mut map = DirectHandle::<Map>::with_object(
        HeapObject::map(constructor.arrow().arrow().arrow() as *const HeapObject),
        isolate,
    );
    map = DirectHandle::<Map>::from_handle(Map::copy_drop_descriptors(isolate, map));
    if !constructor_parent.is_null() {
        // Set map's prototype without enabling prototype setup mode for superclass
        // because it does not make sense.
        Map::set_prototype_isolate(isolate, map, constructor_parent, false);
        // Ensure that setup mode will never be enabled for superclass.
        JSObject::make_prototypes_fast(
            DirectHandle::<Object>::from_direct_handle_js_prototype(constructor_parent),
            WhereToStart::StartAtReceiver,
            isolate,
        );
    }
    let elements_dictionary_template = DirectHandle::<NumberDictionary>::with_object(
        cast::<TaggedObject, Tagged<NumberDictionary>, NumberDictionary, Object>(
            ClassBoilerplate::static_elements_template(class_boilerplate.arrow().arrow().arrow()),
        ),
        isolate,
    );
    let computed_properties = DirectHandle::<FixedArray>::with_object(
        ClassBoilerplate::static_computed_properties(class_boilerplate.arrow().arrow().arrow()),
        isolate,
    );
    let properties_template = Handle::<Object>::with_object_object(
        ClassBoilerplate::static_properties_template(class_boilerplate.arrow().arrow().arrow()),
        isolate,
    );
    if is_descriptor_array(properties_template.deref_object()) {
        let descriptors_template =
            cast::<Handle<Object>, Handle<DescriptorArray>, DescriptorArray, Object>(properties_template);
        add_descriptors_by_template(
            isolate,
            map,
            DirectHandle::<DescriptorArray>::from_handle(descriptors_template),
            elements_dictionary_template,
            DirectHandle::<JSObject>::from_direct_handle_js_function(constructor),
            args,
        )
    } else {
        Map::set_is_dictionary_map(map.arrow().arrow().arrow(), true);
        Map::initialize_descriptors(
            map.arrow().arrow().arrow(),
            <Tagged<DescriptorArray>>::from_tagged_read_only(
                ReadOnlyRoots::from_isolate(isolate).empty_descriptor_array(),
            ),
        );
        Map::set_is_migration_target(map.arrow().arrow().arrow(), false);
        Map::set_may_have_interesting_properties(map.arrow().arrow().arrow(), true);
        Map::set_construction_counter(map.arrow().arrow().arrow(), Map::NO_SLACK_TRACKING);
        let properties_dictionary_template = DirectHandle::<NameDictionary>::from_handle(cast::<
            Handle<Object>,
            Handle<NameDictionary>,
            NameDictionary,
            Object,
        >(properties_template));
        add_descriptors_by_template_name_dictionary(
            isolate,
            map,
            properties_dictionary_template,
            elements_dictionary_template,
            computed_properties,
            DirectHandle::<JSObject>::from_direct_handle_js_function(constructor),
            args,
        )
    }
}

pub unsafe fn define_class(
    isolate: *mut Isolate,
    class_boilerplate: DirectHandle<ClassBoilerplate>,
    super_class: DirectHandle<Object>,
    constructor: DirectHandle<JSFunction>,
    args: *mut Arguments<{ ArgumentsType::Runtime as i32 }>,
) -> MaybeDirectHandle<Object> {
    let mut prototype_parent = DirectHandleNullJSPrototype::new();
    let mut constructor_parent = DirectHandleNullJSPrototype::new();
    if is_the_hole_object(super_class.deref_object()) {
        prototype_parent =
            DirectHandleNullJSPrototype::from_handle_js_object(Isolate::initial_object_prototype(isolate));
    } else if is_null_object(super_class.deref_object()) {
        prototype_parent = DirectHandleNullJSPrototype::from_handle_null(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
    } else if is_constructor(super_class.deref_object()) {
        let mut maybe_prototype_parent = DirectHandle::<Object>::new();
        if !Runtime::get_object_property(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<UnionHeapNumberBigInt>, UnionHeapNumberBigInt, Object>(
                super_class,
            ),
            DirectHandle::<Object>::from_handle_internalized_string(FactoryBase::<Factory>::prototype_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            DirectHandle::<UnionHeapNumberBigInt>::new(),
            std::ptr::null_mut::<bool>(),
        )
        .to(&raw mut maybe_prototype_parent)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !try_cast_object_direct_handle::<
            Union<JSReceiver, Null>,
            CastTraitsImpl<JSReceiver>,
            CastTraitsJSReceiver,
            CastTraitsImpl<Null>,
            CastTraitsNull,
        >(maybe_prototype_parent, &raw mut prototype_parent)
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_object(
                        Isolate::factory(isolate),
                        MessageTemplate::PrototypeParentNotAnObject,
                        maybe_prototype_parent,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Create new handle to avoid |constructor_parent| corruption because of
        // |super_class| handle value overwriting via storing to
        // args[ClassBoilerplate::PROTOTYPE_ARGUMENT_INDEX] below.
        constructor_parent = direct_handle_tagged::<TaggedJSPrototype, Union<JSReceiver, Null>>(
            cast::<TaggedObject, TaggedJSPrototype, Union<JSReceiver, Null>, Object>(super_class.deref_object()),
            isolate,
        );
    } else {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_object(
                    Isolate::factory(isolate),
                    MessageTemplate::ExtendsValueNotConstructor,
                    super_class,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let prototype = create_class_prototype(isolate);
    // Temporarily change ClassBoilerplate::PROTOTYPE_ARGUMENT_INDEX for the
    // subsequent calls, but use a scope to make sure to change it back before
    // returning, to not corrupt the caller's argument frame (in particular, for
    // the interpreter, to not clobber the register frame).
    let _set_prototype_value_scope = rt::scoped(ChangeValueScope::<{ ArgumentsType::Runtime as i32 }>::new(
        isolate,
        args,
        ClassBoilerplate::PROTOTYPE_ARGUMENT_INDEX as i32,
        TaggedObject::from_tagged_impl(prototype.deref().base.base),
    ));
    if !init_class_constructor(isolate, class_boilerplate, constructor_parent, constructor, args)
        || !init_class_prototype(isolate, class_boilerplate, prototype, prototype_parent, constructor, args)
    {
        return MaybeDirectHandle::new();
    }
    if (*V8_FLAGS.p()).log_maps.to_bool() {
        let empty_map = DirectHandle::<Map>::new();
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::map_event(
                Isolate::v8_file_logger(isolate),
                c"InitialMap".as_ptr(),
                empty_map,
                direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(constructor.arrow().arrow().arrow() as *const HeapObject),
                    isolate,
                ),
                c"init class constructor".as_ptr(),
                DirectHandle::<HeapObject>::from_handle_string(SharedFunctionInfo::debug_name(
                    isolate,
                    direct_handle_tagged::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                        JSFunction::shared(constructor.arrow().arrow().arrow()),
                        isolate,
                    ),
                    StrongAlias::<AllowAllocationTag, bool>::from_move(true),
                )),
            );
        }
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::map_event(
                Isolate::v8_file_logger(isolate),
                c"InitialMap".as_ptr(),
                empty_map,
                direct_handle_tagged::<Tagged<Map>, Map>(
                    HeapObject::map(prototype.arrow().arrow().arrow() as *const HeapObject),
                    isolate,
                ),
                c"init class prototype".as_ptr(),
                DirectHandle::<HeapObject>::new(),
            );
        }
    }
    MaybeDirectHandle::from_direct_handle_js_object(prototype)
}

pub unsafe fn runtime_define_class(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_define_class_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_define_class_impl(
    mut args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let class_boilerplate = DirectHandle::<ClassBoilerplate>::from_handle(args.at::<ClassBoilerplate>(0));
    let constructor = DirectHandle::<JSFunction>::from_handle(args.at::<JSFunction>(1));
    let super_class = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    return_result_or_failure!(
        define_class(isolate, class_boilerplate, super_class, constructor, &raw mut args),
        isolate
    );
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SuperMode {
    Load,
    Store,
}

pub unsafe fn get_super_holder(
    isolate: *mut Isolate,
    home_object_proto: DirectHandle<Object>,
    mode: SuperMode,
    key: *mut PropertyKey,
) -> MaybeDirectHandle<JSReceiver> {
    if !is_js_receiver(home_object_proto.deref_object()) {
        let message: MessageTemplate = if matches!(mode, SuperMode::Load) {
            MessageTemplate::NonObjectPropertyLoadWithProperty
        } else {
            MessageTemplate::NonObjectPropertyStoreWithProperty
        };
        let name = PropertyKey::get_name(key, isolate);
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_direct_handle::<Name>(
                    Isolate::factory(isolate),
                    message,
                    home_object_proto,
                    name,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(
        home_object_proto,
    ))
}

pub unsafe fn load_from_super(
    isolate: *mut Isolate,
    receiver: DirectHandle<UnionHeapNumberBigInt>,
    home_object_proto: DirectHandle<Object>,
    key: *mut PropertyKey,
) -> MaybeDirectHandle<Object> {
    let mut holder = DirectHandle::<JSReceiver>::new();
    if !get_super_holder(isolate, home_object_proto, SuperMode::Load, key).to(&raw mut holder) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *key,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    let mut result = DirectHandle::<Object>::new();
    assign_return_on_exception!(&raw mut result, Object::get_property(it, false));
    MaybeDirectHandle::from_direct_handle(result)
}

pub unsafe fn get_home_object_prototype(
    isolate: *mut Isolate,
    home_object: DirectHandle<JSObject>,
) -> MaybeDirectHandle<Object> {
    if is_access_check_needed_heap_object(home_object.deref().base)
        && !Isolate::may_access(
            isolate,
            DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate)),
            home_object,
        )
    {
        if Isolate::report_failed_access_check(isolate, home_object).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        unreachable!();
    }
    rt::local!(
        iter = PrototypeIterator::construct(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_object(home_object),
            WhereToStart::StartAtPrototype,
            WhereToEnd::END_AT_NULL
        )
    );
    MaybeDirectHandle::<Object>::from_direct_handle_js_prototype(PrototypeIterator::get_current_with_iterator::<
        Union<JSReceiver, Null>,
    >(iter))
}

pub unsafe fn runtime_load_from_super(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_from_super_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_from_super_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let home_object = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(1));
    let name = DirectHandle::<Name>::from_handle(args.at::<Name>(2));
    let mut home_object_proto = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut home_object_proto,
        get_home_object_prototype(isolate, home_object),
        isolate
    );
    rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
    return_result_or_failure!(load_from_super(isolate, receiver, home_object_proto, key), isolate);
}

pub unsafe fn runtime_load_keyed_from_super(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_load_keyed_from_super_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_load_keyed_from_super_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let home_object = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(1));
    let key = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    let mut home_object_proto = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut home_object_proto,
        get_home_object_prototype(isolate, home_object),
        isolate
    );
    let mut success = false;
    rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, &raw mut success));
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return_result_or_failure!(load_from_super(isolate, receiver, home_object_proto, lookup_key), isolate);
}

pub unsafe fn store_to_super(
    isolate: *mut Isolate,
    home_object_proto: DirectHandle<Object>,
    receiver: DirectHandle<UnionHeapNumberBigInt>,
    key: *mut PropertyKey,
    value: DirectHandle<Object>,
    store_origin: StoreOrigin,
) -> MaybeDirectHandle<Object> {
    let mut holder = DirectHandle::<JSReceiver>::new();
    if !get_super_holder(isolate, home_object_proto, SuperMode::Store, key).to(&raw mut holder) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(
        it = LookupIterator::construct_with_key_and_lookup_start_object(
            isolate,
            receiver,
            *key,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(holder),
            LookupIteratorConfiguration::DEFAULT
        )
    );
    maybe_return!(
        Object::set_super_property(it, value, store_origin, nothing_should_throw()),
        MaybeDirectHandle::<Object>::new()
    );
    MaybeDirectHandle::from_direct_handle(value)
}

pub unsafe fn runtime_store_to_super(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_to_super_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_to_super_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let home_object = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(1));
    let name = DirectHandle::<Name>::from_handle(args.at::<Name>(2));
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(3));
    let mut home_object_proto = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut home_object_proto,
        get_home_object_prototype(isolate, home_object),
        isolate
    );
    rt::local!(key = PropertyKey::construct_direct_handle(isolate, name));
    return_result_or_failure!(
        store_to_super(isolate, home_object_proto, receiver, key, value, StoreOrigin::Named),
        isolate
    );
}

pub unsafe fn runtime_store_keyed_to_super(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_store_keyed_to_super_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_store_keyed_to_super_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<UnionHeapNumberBigInt>::from_handle(args.at::<UnionHeapNumberBigInt>(0));
    let home_object = DirectHandle::<JSObject>::from_handle(args.at::<JSObject>(1));
    let key = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    let value = DirectHandle::<Object>::from_handle(args.at::<Object>(3));
    let mut home_object_proto = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        &raw mut home_object_proto,
        get_home_object_prototype(isolate, home_object),
        isolate
    );
    let mut success = false;
    rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, &raw mut success));
    if !success {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return_result_or_failure!(
        store_to_super(isolate, home_object_proto, receiver, lookup_key, value, StoreOrigin::MaybeKeyed),
        isolate
    );
}
