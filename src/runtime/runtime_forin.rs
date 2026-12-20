// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-forin.cc

use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just};
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{AllocationType, WhereToStart};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception, assign_return_on_exception};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::elements_kind::is_fast_packed_elements_kind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, is_js_array_heap_object, is_js_module_namespace, is_js_object_heap_object,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{FastKeyAccumulator, GetKeysConversion, KeyCollectionMode};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration, LookupIteratorState, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_null_object, is_undefined_object};
use crate::src::objects::property_details::{ABSENT, DONT_ENUM, ENUMERABLE_STRINGS, INVALID_ENUM_CACHE_SENTINEL};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::ForInEnumeratorHolder;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn try_create_enumerator_holder(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    accumulator: *mut FastKeyAccumulator,
) -> MaybeDirectHandle<ForInEnumeratorHolder> {
    if !V8_FLAGS.forin_enumerator_holder.to_value() {
        return MaybeDirectHandle::new();
    }
    if !is_js_object_heap_object(receiver.deref().base) {
        return MaybeDirectHandle::new();
    }
    let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(receiver);
    if !FastKeyAccumulator::has_empty_prototype(accumulator) {
        return MaybeDirectHandle::new();
    }
    let elements_kind = JSObject::get_elements_kind(object.arrow().arrow().arrow());
    if !is_fast_packed_elements_kind(elements_kind) {
        return MaybeDirectHandle::new();
    }
    let elem_len: u32;
    if is_js_array_heap_object(object.deref().base) {
        let length = JSArray::length(cast::<JSArray, JSObject, _, Tagged<JSArray>>(object.deref()).arrow()).base;
        if !is_smi_object(length) || Smi::to_int(length) <= 0 {
            return MaybeDirectHandle::new();
        }
        elem_len = Smi::to_int(length) as u32;
    } else {
        elem_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            JSObject::elements(object.arrow().arrow().arrow()).arrow(),
        ));
        if elem_len == 0 || !Smi::is_valid_u32(elem_len) {
            return MaybeDirectHandle::new();
        }
    }
    let map = DirectHandle::with_object(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate);
    if !Map::only_has_simple_properties(map.arrow().arrow().arrow()) {
        return MaybeDirectHandle::new();
    }
    // DCHECK(!map->is_dictionary_map());
    let mut enum_length = Map::enum_length(map.arrow().arrow().arrow());
    if enum_length == INVALID_ENUM_CACHE_SENTINEL {
        enum_length = Map::number_of_enumerable_properties(map.arrow().arrow().arrow());
        if enum_length > 0 {
            let descriptors =
                DirectHandle::with_object(Map::instance_descriptors(map.arrow().arrow().arrow()), isolate);
            let keys = DirectHandle::with_object(
                EnumCache::keys(DescriptorArray::enum_cache(descriptors.arrow().arrow().arrow()).arrow()),
                isolate,
            );
            if enum_length as u32
                <= *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    keys.arrow().arrow().arrow() as *const FixedArrayBase
                ))
            {
                Map::set_enum_length(map.arrow().arrow().arrow(), enum_length);
            } else {
                FastKeyAccumulator::initialize_fast_property_enum_cache(isolate, map, enum_length, AllocationType::Old);
            }
        } else {
            Map::set_enum_length(map.arrow().arrow().arrow(), 0);
        }
    }
    if elem_len > FixedArray::MAX_LENGTH.wrapping_sub(enum_length as u32) {
        return MaybeDirectHandle::new();
    }
    let named_keys: DirectHandle<FixedArray> = if enum_length > 0 {
        direct_handle_tagged::<FixedArray, Tagged<FixedArray>>(
            EnumCache::keys(
                DescriptorArray::enum_cache(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow()).arrow(),
            ),
            isolate,
        )
    } else {
        DirectHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ))
    };
    let int_elem_len = elem_len as i32;
    MaybeDirectHandle::from_direct_handle(Factory::new_for_in_enumerator_holder(
        Isolate::factory(isolate),
        map,
        named_keys,
        Smi::from_int(int_elem_len),
        Smi::from_int(int_elem_len.wrapping_add(enum_length)),
        AllocationType::Young,
    ))
}

/// Returns either a FixedArray of keys, a ForInEnumeratorHolder (if {receiver}
/// has fast packed elements, simple properties, and an empty prototype chain),
/// or, if the given {receiver} has an enum cache that contains all enumerable
/// properties of the {receiver} and its prototypes have none, the map of the
/// {receiver}. This is used to speed up the check for deletions during a
/// for-in.
pub unsafe fn enumerate(isolate: *mut Isolate, receiver: DirectHandle<JSReceiver>) -> MaybeDirectHandle<HeapObject> {
    JSObject::make_prototypes_fast(
        DirectHandle::from_direct_handle_js_receiver(receiver),
        WhereToStart::StartAtReceiver,
        isolate,
    );
    rt::local!(
        accumulator = FastKeyAccumulator::construct(
            isolate,
            receiver,
            KeyCollectionMode::IncludePrototypes,
            ENUMERABLE_STRINGS,
            true,
            false
        )
    );
    // Test if we have an enum cache for {receiver}.
    if !FastKeyAccumulator::has_initialized_and_usable_enum_cache(accumulator) {
        let mut holder = DirectHandle::<ForInEnumeratorHolder>::new();
        if try_create_enumerator_holder(isolate, receiver, accumulator).to_handle(&raw mut holder) {
            return MaybeDirectHandle::<HeapObject>::from_direct_handle_for_in_enumerator_holder(holder);
        }
        let mut keys = Handle::<FixedArray>::new();
        let mut is_from_enum_cache = false;
        assign_return_on_exception!(
            &raw mut keys,
            FastKeyAccumulator::get_keys(
                accumulator,
                if FastKeyAccumulator::may_have_elements(accumulator) {
                    GetKeysConversion::ConvertToString
                } else {
                    GetKeysConversion::NoNumbers
                },
                &raw mut is_from_enum_cache
            )
        );
        // Test again, since cache may have been built by get_keys() calls above.
        if !FastKeyAccumulator::has_initialized_and_usable_enum_cache(accumulator) {
            if is_from_enum_cache {
                // Don't leak the enum cache.
                keys = Factory::copy_fixed_array(Isolate::factory(isolate), keys);
            }
            return MaybeDirectHandle::from_handle(keys);
        }
    }
    // DCHECK(!IsJSModuleNamespace(*receiver));
    MaybeDirectHandle::<HeapObject>::from_direct_handle_map(direct_handle_tagged::<Map, Tagged<Map>>(
        HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject),
        isolate,
    ))
}

/// This is a slight modification of JSReceiver::has_property, dealing with
/// the oddities of JSProxy and JSModuleNamespace in for-in filter.
pub unsafe fn has_enumerable_property(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    key: DirectHandle<Object>,
) -> MaybeDirectHandle<Object> {
    let mut success = false;
    let mut result = just(ABSENT);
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
        return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
    }
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::<JSAny>::from_direct_handle_js_receiver(receiver),
            *lookup_key,
            LookupIteratorConfiguration::DEFAULT
        )
    );
    loop {
        'next: {
            match LookupIterator::state(it) {
                LookupIteratorState::TRANSITION => {
                    unreachable!();
                }
                LookupIteratorState::JSPROXY => {
                    // For proxies we have to invoke the [[GetOwnProperty]] trap.
                    result = JSProxy::get_property_attributes(it);
                    if result.is_nothing() {
                        return MaybeDirectHandle::new();
                    }
                    if Maybe::from_just(&raw const result) == ABSENT {
                        // Continue lookup on the proxy's prototype.
                        let proxy = LookupIterator::get_holder::<JSProxy>(it);
                        let mut prototype = DirectHandle::<Object>::new();
                        if !JSProxy::get_prototype(proxy).to_object(&raw mut prototype) {
                            rt::dcheck!(Isolate::has_exception(isolate));
                            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if is_null_object(prototype.deref_object()) {
                            return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            ));
                        }
                        // We already have a stack-check in JSProxy::get_prototype.
                        return has_enumerable_property(isolate, cast::<JSReceiver, Object, _, _>(prototype), key);
                    } else if (Maybe::from_just(&raw const result) & DONT_ENUM) as i32 != 0 {
                        return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        ));
                    } else {
                        return MaybeDirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it));
                    }
                }
                LookupIteratorState::MODULE_NAMESPACE => {
                    // It triggers evaluation, because this access is like calling
                    // [[GetOwnProperty]] on deferred namespace object.
                    if JSDeferredModuleNamespace::triggers_evaluation(it) {
                        let holder = LookupIterator::get_holder::<JSDeferredModuleNamespace>(it);
                        JSDeferredModuleNamespace::evaluate_module_sync(isolate, holder);
                        if Isolate::has_exception(isolate) {
                            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                    }
                }
                LookupIteratorState::STRING_LOOKUP_START_OBJECT => {
                    unreachable!();
                }
                LookupIteratorState::WASM_OBJECT => {
                    // Continue to the prototype, if present.
                }
                LookupIteratorState::INTERCEPTOR => {
                    result = JSObject::get_property_attributes_with_interceptor(it);
                    if result.is_nothing() {
                        return MaybeDirectHandle::new();
                    }
                    if Maybe::from_just(&raw const result) != ABSENT {
                        return MaybeDirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it));
                    }
                }
                LookupIteratorState::ACCESS_CHECK => {
                    if LookupIterator::has_access(it) {
                        break 'next;
                    }
                    result = JSObject::get_property_attributes_with_failed_access_check(it);
                    if result.is_nothing() {
                        return MaybeDirectHandle::new();
                    }
                    if Maybe::from_just(&raw const result) != ABSENT {
                        return MaybeDirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it));
                    }
                    return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>));
                }
                LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                    // TypedArray out-of-bounds access.
                    return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>));
                }
                LookupIteratorState::ACCESSOR => {
                    if is_js_module_namespace(LookupIterator::get_holder::<Object>(it).deref_object()) {
                        result = JSModuleNamespace::get_property_attributes(it);
                        if result.is_nothing() {
                            return MaybeDirectHandle::new();
                        }
                        // DCHECK_EQ(0, result.from_just() & DONT_ENUM);
                    }
                    return MaybeDirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it));
                }
                LookupIteratorState::DATA => {
                    return MaybeDirectHandle::<Object>::from_direct_handle_name(LookupIterator::get_name(it));
                }
                LookupIteratorState::NOT_FOUND => {
                    return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::undefined_value(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>));
                }
            }
        }
        LookupIterator::next(it);
    }
}

pub unsafe fn runtime_for_in_enumerate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_for_in_enumerate_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_for_in_enumerate_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let mut result = DirectHandle::<HeapObject>::new();
    if !enumerate(isolate, receiver).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref_heap_object().base);
}

pub unsafe fn runtime_for_in_has_property(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_for_in_has_property_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_for_in_has_property_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let receiver = DirectHandle::from_handle(args.at::<JSReceiver>(0));
    let key = DirectHandle::from_handle(args.at::<Object>(1));
    let mut result = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(isolate, &raw mut result, has_enumerable_property(isolate, receiver, key));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(!is_undefined_object(result.deref_object())).base.base.base,
    )
}
