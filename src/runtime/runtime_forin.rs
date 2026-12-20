// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-forin.cc

use crate::include::v8_maybe::{Just_PropertyAttributes, Maybe_PropertyAttributes, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{allocation_type, kStartAtReceiver};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_DescriptorArray, DirectHandle_FixedArray, DirectHandle_ForInEnumeratorHolder, DirectHandle_HeapObject,
    DirectHandle_JSAny, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Object, HandleScope, Handle_FixedArray,
    direct_handle_FixedArray, direct_handle_Map,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_ForInEnumeratorHolder, MaybeDirectHandle_HeapObject, MaybeDirectHandle_Object,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_JSArray_JSObject_Tagged, Cast_JSObject_JSReceiver_DirectHandle, Cast_JSReceiver_Object_DirectHandle,
};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::elements_kind::IsFastPackedElementsKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsJSArray_Tagged_HeapObject, IsJSModuleNamespace, IsJSObject_Tagged_HeapObject,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{FastKeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::oddball_predicates::{IsNull, IsUndefined};
use crate::src::objects::property_details::{ABSENT, DONT_ENUM, ENUMERABLE_STRINGS, kInvalidEnumCacheSentinel};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn TryCreateEnumeratorHolder(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    accumulator: *mut FastKeyAccumulator,
) -> MaybeDirectHandle_ForInEnumeratorHolder {
    if !(*v8_flags.p()).forin_enumerator_holder.to_bool() {
        return MaybeDirectHandle_ForInEnumeratorHolder::new();
    }
    if !IsJSObject_Tagged_HeapObject(receiver.op_deref().base) {
        return MaybeDirectHandle_ForInEnumeratorHolder::new();
    }
    let object = Cast_JSObject_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
    if !FastKeyAccumulator::has_empty_prototype(accumulator) {
        return MaybeDirectHandle_ForInEnumeratorHolder::new();
    }
    let elements_kind = JSObject::GetElementsKind(object.op_arrow().op_arrow().op_arrow());
    if !IsFastPackedElementsKind(elements_kind) {
        return MaybeDirectHandle_ForInEnumeratorHolder::new();
    }
    let mut elem_len: u32 = 0;
    if IsJSArray_Tagged_HeapObject(object.op_deref().base) {
        let length = JSArray::length(
            Cast_JSArray_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
        )
        .base;
        if !IsSmi_Tagged_Object(length) || Smi::ToInt(length) <= 0 {
            return MaybeDirectHandle_ForInEnumeratorHolder::new();
        }
        elem_len = Smi::ToInt(length) as u32;
    } else {
        elem_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            JSObject::elements(object.op_arrow().op_arrow().op_arrow()).op_arrow(),
        ));
        if elem_len == 0 || !Smi::IsValid_u32(elem_len) {
            return MaybeDirectHandle_ForInEnumeratorHolder::new();
        }
    }
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
        isolate,
    );
    if !Map::OnlyHasSimpleProperties(map.op_arrow().op_arrow().op_arrow()) {
        return MaybeDirectHandle_ForInEnumeratorHolder::new();
    }
    let mut enum_length = Map::EnumLength(map.op_arrow().op_arrow().op_arrow());
    if enum_length == kInvalidEnumCacheSentinel {
        enum_length = Map::NumberOfEnumerableProperties(map.op_arrow().op_arrow().op_arrow());
        if enum_length > 0 {
            let descriptors = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            let keys = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                EnumCache::keys(DescriptorArray::enum_cache(descriptors.op_arrow().op_arrow().op_arrow()).op_arrow()),
                isolate,
            );
            if enum_length as u32
                <= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
                ))
            {
                Map::SetEnumLength(map.op_arrow().op_arrow().op_arrow(), enum_length);
            } else {
                FastKeyAccumulator::InitializeFastPropertyEnumCache(isolate, map, enum_length, allocation_type::kOld);
            }
        } else {
            Map::SetEnumLength(map.op_arrow().op_arrow().op_arrow(), 0);
        }
    }
    if elem_len > FixedArray::kMaxLength.wrapping_sub(enum_length as u32) {
        return MaybeDirectHandle_ForInEnumeratorHolder::new();
    }
    let named_keys: DirectHandle_FixedArray = if enum_length > 0 {
        direct_handle_FixedArray(
            EnumCache::keys(
                DescriptorArray::enum_cache(Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow())
                    .op_arrow(),
            ),
            isolate,
        )
    } else {
        DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase_Factory
        ))
    };
    let int_elem_len = elem_len as i32;
    MaybeDirectHandle_ForInEnumeratorHolder::new_ForInEnumeratorHolder(Factory::NewForInEnumeratorHolder(
        Isolate::factory(isolate),
        map,
        named_keys,
        Smi::FromInt(int_elem_len),
        Smi::FromInt(int_elem_len.wrapping_add(enum_length)),
        allocation_type::kYoung,
    ))
}

// Returns either a FixedArray of keys, a ForInEnumeratorHolder (if {receiver}
// has fast packed elements, simple properties, and an empty prototype chain),
// or, if the given {receiver} has an enum cache that contains all enumerable
// properties of the {receiver} and its prototypes have none, the map of the
// {receiver}. This is used to speed up the check for deletions during a
// for-in.
pub unsafe fn Enumerate(isolate: *mut Isolate, receiver: DirectHandle_JSReceiver) -> MaybeDirectHandle_HeapObject {
    JSObject::MakePrototypesFast(
        DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        kStartAtReceiver,
        isolate,
    );
    let mut accumulator = rt::room!(FastKeyAccumulator);
    FastKeyAccumulator::ctor(
        &raw mut accumulator,
        isolate,
        receiver,
        key_collection_mode::kIncludePrototypes,
        ENUMERABLE_STRINGS,
        true,
        false,
    );
    // Test if we have an enum cache for {receiver}.
    if !FastKeyAccumulator::has_initialized_and_usable_enum_cache(&raw mut accumulator) {
        let mut holder = DirectHandle_ForInEnumeratorHolder::new();
        if TryCreateEnumeratorHolder(isolate, receiver, &raw mut accumulator)
            .ToHandle_ForInEnumeratorHolder(&raw mut holder)
        {
            return MaybeDirectHandle_HeapObject::new_ForInEnumeratorHolder(holder);
        }
        let mut keys = Handle_FixedArray::new();
        let mut is_from_enum_cache: bool = false;
        if !FastKeyAccumulator::GetKeys(
            &raw mut accumulator,
            if FastKeyAccumulator::may_have_elements(&raw mut accumulator) {
                get_keys_conversion::kConvertToString
            } else {
                get_keys_conversion::kNoNumbers
            },
            &raw mut is_from_enum_cache,
        )
        .To_FixedArray(&raw mut keys)
        {
            return MaybeDirectHandle_HeapObject::new_NullMaybeType(kNullMaybe);
        }
        // Test again, since cache may have been built by GetKeys() calls above.
        if !FastKeyAccumulator::has_initialized_and_usable_enum_cache(&raw mut accumulator) {
            if is_from_enum_cache {
                // Don't leak the enum cache.
                keys = Factory::CopyFixedArray(Isolate::factory(isolate), keys);
            }
            return MaybeDirectHandle_HeapObject::new_FixedArray(keys);
        }
    }
    MaybeDirectHandle_HeapObject::new_Map(direct_handle_Map(
        HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject),
        isolate,
    ))
}

// This is a slight modification of JSReceiver::HasProperty, dealing with
// the oddities of JSProxy and JSModuleNamespace in for-in filter.
pub unsafe fn HasEnumerableProperty(
    isolate: *mut Isolate,
    receiver: DirectHandle_JSReceiver,
    key: DirectHandle_Object,
) -> MaybeDirectHandle_Object {
    let mut success: bool = false;
    let mut result = Just_PropertyAttributes(ABSENT);
    let mut lookup_key = rt::room!(PropertyKey);
    PropertyKey::ctor_Object_DirectHandle_bool_ptr(&raw mut lookup_key, isolate, key, &raw mut success);
    if !success {
        return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    let mut it = rt::room!(LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        &raw mut it,
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver),
        lookup_key,
        LookupIterator::DEFAULT,
    );
    loop {
        'next: {
            match LookupIterator::state(&raw const it) {
                LookupIterator::TRANSITION => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::JSPROXY => {
                    // For proxies we have to invoke the [[GetOwnProperty]] trap.
                    result = JSProxy::GetPropertyAttributes(&raw mut it);
                    if result.IsNothing() {
                        return MaybeDirectHandle_Object::new();
                    }
                    if Maybe_PropertyAttributes::FromJust(&raw const result) as i32 == ABSENT as i32 {
                        // Continue lookup on the proxy's prototype.
                        let proxy = LookupIterator::GetHolder_JSProxy(&raw const it);
                        let mut prototype = DirectHandle_Object::new();
                        if !JSProxy::GetPrototype(proxy).To_Object(&raw mut prototype) {
                            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                        }
                        if IsNull(prototype.op_deref()) {
                            return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                            ));
                        }
                        // We already have a stack-check in JSProxy::GetPrototype.
                        return HasEnumerableProperty(
                            isolate,
                            Cast_JSReceiver_Object_DirectHandle(prototype, SourceLocation::CurrentIfDebug()),
                            key,
                        );
                    } else if (Maybe_PropertyAttributes::FromJust(&raw const result) as i32 & DONT_ENUM as i32) != 0 {
                        return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                            Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        ));
                    } else {
                        return MaybeDirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(
                            &raw mut it,
                        ));
                    }
                }
                LookupIterator::MODULE_NAMESPACE => {
                    // It triggers evaluation, because this access is like calling
                    // [[GetOwnProperty]] on deferred namespace object.
                    if JSDeferredModuleNamespace::TriggersEvaluation(&raw mut it) {
                        let holder = LookupIterator::GetHolder_JSDeferredModuleNamespace(&raw const it);
                        JSDeferredModuleNamespace::EvaluateModuleSync(isolate, holder);
                        let isolate__ = isolate;
                        if Isolate::has_exception(isolate__) {
                            return MaybeDirectHandle_Object::new_NullMaybeType(kNullMaybe);
                        }
                    }
                    break 'next;
                }
                LookupIterator::STRING_LOOKUP_START_OBJECT => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::WASM_OBJECT => break 'next,
                LookupIterator::INTERCEPTOR => {
                    result = JSObject::GetPropertyAttributesWithInterceptor(&raw mut it);
                    if result.IsNothing() {
                        return MaybeDirectHandle_Object::new();
                    }
                    if Maybe_PropertyAttributes::FromJust(&raw const result) as i32 != ABSENT as i32 {
                        return MaybeDirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(
                            &raw mut it,
                        ));
                    }
                    break 'next;
                }
                LookupIterator::ACCESS_CHECK => {
                    if LookupIterator::HasAccess(&raw const it) {
                        break 'next;
                    }
                    result = JSObject::GetPropertyAttributesWithFailedAccessCheck(&raw mut it);
                    if result.IsNothing() {
                        return MaybeDirectHandle_Object::new();
                    }
                    if Maybe_PropertyAttributes::FromJust(&raw const result) as i32 != ABSENT as i32 {
                        return MaybeDirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(
                            &raw mut it,
                        ));
                    }
                    return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    ));
                }
                LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                    // TypedArray out-of-bounds access.
                    return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    ));
                }
                LookupIterator::ACCESSOR => {
                    if IsJSModuleNamespace(LookupIterator::GetHolder_Object(&raw const it).op_deref()) {
                        result = JSModuleNamespace::GetPropertyAttributes(&raw mut it);
                        if result.IsNothing() {
                            return MaybeDirectHandle_Object::new();
                        }
                    }
                    return MaybeDirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(&raw mut it));
                }
                LookupIterator::DATA => {
                    return MaybeDirectHandle_Object::new_Name_DirectHandle_Name(LookupIterator::GetName(&raw mut it));
                }
                LookupIterator::NOT_FOUND => {
                    return MaybeDirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    ));
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        LookupIterator::Next(&raw mut it);
    }
}

pub unsafe fn Runtime_ForInEnumerate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ForInEnumerate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ForInEnumerate(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let mut result__ = DirectHandle_HeapObject::new();
    let isolate__ = isolate;
    if !Enumerate(isolate, receiver).To_HeapObject(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base)
}

pub unsafe fn Runtime_ForInHasProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ForInHasProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ForInHasProperty(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_JSReceiver::new_JSReceiver(RuntimeArguments::at_JSReceiver(&raw const args, 0));
    let key = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let mut result = DirectHandle_Object::new();
    let isolate__ = isolate;
    if !HasEnumerableProperty(isolate, receiver, key).To_Object(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(!IsUndefined(result.op_deref())).base.base.base,
    )
}
