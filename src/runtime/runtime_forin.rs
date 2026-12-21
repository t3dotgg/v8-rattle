// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-forin.cc

use crate::include::v8_maybe::{NULL_MAYBE, just};
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{AllocationType, WhereToStart};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception_5, assign_return_on_exception};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::is_fast_packed_elements_kind;
use crate::src::objects::fixed_array::FixedArray;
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
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_null_object, is_undefined_object};
use crate::src::objects::property_details::{ABSENT, DONT_ENUM, ENUMERABLE_STRINGS, INVALID_ENUM_CACHE_SENTINEL};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::ForInEnumeratorHolder;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn try_create_enumerator_holder(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    accumulator: Ptr<FastKeyAccumulator>,
) -> MaybeDirectHandle<ForInEnumeratorHolder> {
    if !V8_FLAGS.forin_enumerator_holder.to_value() {
        return MaybeDirectHandle::new();
    }
    if !is_js_object_heap_object(receiver.deref().base) {
        return MaybeDirectHandle::new();
    }
    let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(receiver);
    if !accumulator.has_empty_prototype() {
        return MaybeDirectHandle::new();
    }
    let elements_kind = object.get_elements_kind();
    if !is_fast_packed_elements_kind(elements_kind) {
        return MaybeDirectHandle::new();
    }
    let elem_len: u32;
    if is_js_array_heap_object(object.deref().base) {
        let length = cast::<JSArray, JSObject, _, Tagged<JSArray>>(object.deref()).length().base;
        if !is_smi_object(length) || Smi::to_int(length) <= 0 {
            return MaybeDirectHandle::new();
        }
        elem_len = Smi::to_int(length) as u32;
    } else {
        elem_len = *Ptr::to(&mut object.elements().ulength()).value_move();
        if elem_len == 0 || !Smi::is_valid_u32(elem_len) {
            return MaybeDirectHandle::new();
        }
    }
    let map = <DirectHandle<Map>>::with_object(object.map(), isolate);
    if !map.only_has_simple_properties() {
        return MaybeDirectHandle::new();
    }
    // DCHECK(!map->is_dictionary_map());
    let mut enum_length = map.enum_length();
    if enum_length == INVALID_ENUM_CACHE_SENTINEL {
        enum_length = map.number_of_enumerable_properties();
        if enum_length > 0 {
            let descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
            let keys = <DirectHandle<FixedArray>>::with_object(descriptors.enum_cache().keys(), isolate);
            if enum_length as u32 <= *Ptr::to(&mut keys.ulength()).value_move() {
                map.set_enum_length(enum_length);
            } else {
                FastKeyAccumulator::initialize_fast_property_enum_cache(isolate, map, enum_length, AllocationType::Old);
            }
        } else {
            map.set_enum_length(0);
        }
    }
    if elem_len > FixedArray::MAX_LENGTH.wrapping_sub(enum_length as u32) {
        return MaybeDirectHandle::new();
    }
    let named_keys: DirectHandle<FixedArray> = if enum_length > 0 {
        direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(
            map.instance_descriptors().enum_cache().keys(),
            isolate,
        )
    } else {
        <DirectHandle<FixedArray>>::from_handle(isolate.factory().empty_fixed_array())
    };
    let int_elem_len = elem_len as i32;
    MaybeDirectHandle::from_direct_handle(isolate.factory().new_for_in_enumerator_holder(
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
pub unsafe fn enumerate(isolate: Ptr<Isolate>, receiver: DirectHandle<JSReceiver>) -> MaybeDirectHandle<HeapObject> {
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
    if !accumulator.has_initialized_and_usable_enum_cache() {
        let mut holder = <DirectHandle<ForInEnumeratorHolder>>::new();
        if try_create_enumerator_holder(isolate, receiver, accumulator).to_handle(holder.p()) {
            return MaybeDirectHandle::<HeapObject>::from_direct_handle_for_in_enumerator_holder(holder);
        }
        let mut keys = Handle_2::<FixedArray>::new();
        let mut is_from_enum_cache = false;
        assign_return_on_exception!(
            keys.p(),
            accumulator.get_keys(
                if accumulator.may_have_elements() {
                    GetKeysConversion::ConvertToString
                } else {
                    GetKeysConversion::NoNumbers
                },
                is_from_enum_cache.p()
            )
        );
        // Test again, since cache may have been built by get_keys() calls above.
        if !accumulator.has_initialized_and_usable_enum_cache() {
            if is_from_enum_cache {
                // Don't leak the enum cache.
                keys = isolate.factory().copy_fixed_array(keys);
            }
            return MaybeDirectHandle::from_handle::<FixedArray, _>(keys);
        }
    }
    // DCHECK(!IsJSModuleNamespace(*receiver));
    MaybeDirectHandle::<HeapObject>::from_direct_handle_map(direct_handle_tagged(receiver.map(), isolate))
}

/// This is a slight modification of JSReceiver::has_property, dealing with
/// the oddities of JSProxy and JSModuleNamespace in for-in filter.
pub unsafe fn has_enumerable_property(
    isolate: Ptr<Isolate>,
    receiver: DirectHandle<JSReceiver>,
    key: DirectHandle<Object, Handle<Object>>,
) -> MaybeDirectHandle<Object> {
    let mut success = false;
    let mut result = just(ABSENT);
    rt::local!(lookup_key = PropertyKey::construct_with_success_direct_handle(isolate, key, success.p()));
    if !success {
        return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
    }
    rt::local!(
        it = LookupIterator::construct_with_key(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(receiver),
            *lookup_key,
            LookupIteratorConfiguration::DEFAULT
        )
    );
    loop {
        'next: {
            match it.state() {
                LookupIteratorState::TRANSITION => {
                    unreachable!();
                }
                LookupIteratorState::JSPROXY => {
                    // For proxies we have to invoke the [[GetOwnProperty]] trap.
                    result = JSProxy::get_property_attributes(it);
                    if result.is_nothing() {
                        return MaybeDirectHandle::new();
                    }
                    if result.from_just() == ABSENT {
                        // Continue lookup on the proxy's prototype.
                        let proxy = it.get_holder::<JSProxy, Handle_2<JSProxy>>();
                        let mut prototype = DirectHandle::<Object, Handle<Object>>::new();
                        if !JSProxy::get_prototype(proxy).to_js_prototype(prototype.p()) {
                            rt::dcheck!(isolate.has_exception());
                            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                        }
                        if is_null_object(prototype.deref_object()) {
                            return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
                        }
                        // We already have a stack-check in JSProxy::get_prototype.
                        return has_enumerable_property(isolate, cast::<JSReceiver, Object, _, _>(prototype), key);
                    } else if (result.from_just() & DONT_ENUM) as i32 != 0 {
                        return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
                    } else {
                        return MaybeDirectHandle::<Object>::from_direct_handle_name(it.get_name());
                    }
                }
                LookupIteratorState::MODULE_NAMESPACE => {
                    // It triggers evaluation, because this access is like calling
                    // [[GetOwnProperty]] on deferred namespace object.
                    if JSDeferredModuleNamespace::triggers_evaluation(it) {
                        let holder = it.get_holder::<JSDeferredModuleNamespace, Handle_2<JSDeferredModuleNamespace>>();
                        JSDeferredModuleNamespace::evaluate_module_sync(isolate, holder);
                        if isolate.has_exception() {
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
                    if result.from_just() != ABSENT {
                        return MaybeDirectHandle::<Object>::from_direct_handle_name(it.get_name());
                    }
                }
                LookupIteratorState::ACCESS_CHECK => {
                    if it.has_access() {
                        break 'next;
                    }
                    result = JSObject::get_property_attributes_with_failed_access_check(it);
                    if result.is_nothing() {
                        return MaybeDirectHandle::new();
                    }
                    if result.from_just() != ABSENT {
                        return MaybeDirectHandle::<Object>::from_direct_handle_name(it.get_name());
                    }
                    return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
                }
                LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND => {
                    // TypedArray out-of-bounds access.
                    return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
                }
                LookupIteratorState::ACCESSOR => {
                    if is_js_module_namespace(it.get_holder::<Object, Handle<Object>>().deref_object()) {
                        result = JSModuleNamespace::get_property_attributes(it);
                        if result.is_nothing() {
                            return MaybeDirectHandle::new();
                        }
                        // DCHECK_EQ(0, result.from_just() & DONT_ENUM);
                    }
                    return MaybeDirectHandle::<Object>::from_direct_handle_name(it.get_name());
                }
                LookupIteratorState::DATA => {
                    return MaybeDirectHandle::<Object>::from_direct_handle_name(it.get_name());
                }
                LookupIteratorState::NOT_FOUND => {
                    return MaybeDirectHandle::from_handle::<Undefined, _>(isolate.factory().undefined_value());
                }
            }
        }
        it.next();
    }
}

pub unsafe fn runtime_for_in_enumerate(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_for_in_enumerate_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_for_in_enumerate_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let receiver = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let mut result = <DirectHandle<HeapObject>>::new();
    if !enumerate(isolate, receiver).to(result.p()) {
        rt::dcheck!(isolate.has_exception());
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!isolate.has_exception());
    return TaggedObject::from_tagged_impl(result.deref_heap_object().base);
}

pub unsafe fn runtime_for_in_has_property(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_for_in_has_property_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_for_in_has_property_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let receiver = <DirectHandle<JSReceiver>>::from_handle(args.at::<JSReceiver, Handle_2<JSReceiver>>(0));
    let key = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let mut result = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_5!(isolate, result.p(), has_enumerable_property(isolate, receiver, key));
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(!is_undefined_object(result.deref_object())).base.base.base,
    )
}
