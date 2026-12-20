// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-forin.cc

use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{allocation_type, kStartAtReceiver};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::elements_kind::IsFastPackedElementsKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{
    HeapObject, IsJSArray_Tagged_HeapObject, IsJSModuleNamespace, IsJSObject_Tagged_HeapObject,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::keys::{FastKeyAccumulator, get_keys_conversion, key_collection_mode};
use crate::src::objects::lookup::{LookupIterator, PropertyKey};
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsNull, IsUndefined};
use crate::src::objects::property_details::{
    ABSENT, DONT_ENUM, ENUMERABLE_STRINGS, PropertyAttributes, kInvalidEnumCacheSentinel,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::ForInEnumeratorHolder;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn TryCreateEnumeratorHolder(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    accumulator: *mut FastKeyAccumulator,
) -> MaybeDirectHandle<ForInEnumeratorHolder> {
    if !(*v8_flags.p()).forin_enumerator_holder.to_bool() {
        return MaybeDirectHandle::<ForInEnumeratorHolder>::new();
    }
    if !IsJSObject_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
        return MaybeDirectHandle::<ForInEnumeratorHolder>::new();
    }
    let object =
        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(receiver, SourceLocation::CurrentIfDebug());
    if !FastKeyAccumulator::has_empty_prototype(accumulator) {
        return MaybeDirectHandle::<ForInEnumeratorHolder>::new();
    }
    let elements_kind = JSObject::GetElementsKind(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if !IsFastPackedElementsKind(elements_kind) {
        return MaybeDirectHandle::<ForInEnumeratorHolder>::new();
    }
    let elem_len: u32;
    if IsJSArray_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
        let length = JSArray::length(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSArray>(
                object.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
        .base;
        if !IsSmi_Tagged_Object(length) || Smi::ToInt(length) <= 0 {
            return MaybeDirectHandle::<ForInEnumeratorHolder>::new();
        }
        elem_len = Smi::ToInt(length) as u32;
    } else {
        elem_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ));
        if elem_len == 0 || !Smi::IsValid_u32(elem_len) {
            return MaybeDirectHandle::<ForInEnumeratorHolder>::new();
        }
    }
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    if !Map::OnlyHasSimpleProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
        return MaybeDirectHandle::<ForInEnumeratorHolder>::new();
    }
    let mut enum_length = Map::EnumLength(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if enum_length == kInvalidEnumCacheSentinel {
        enum_length = Map::NumberOfEnumerableProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if enum_length > 0 {
            let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            let keys = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                EnumCache::keys(
                    DescriptorArray::enum_cache(descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                ),
                isolate,
            );
            if enum_length as u32
                <= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                ))
            {
                Map::SetEnumLength(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), enum_length);
            } else {
                FastKeyAccumulator::InitializeFastPropertyEnumCache(isolate, map, enum_length, allocation_type::kOld);
            }
        } else {
            Map::SetEnumLength(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), 0);
        }
    }
    if elem_len > FixedArray::kMaxLength.wrapping_sub(enum_length as u32) {
        return MaybeDirectHandle::<ForInEnumeratorHolder>::new();
    }
    let named_keys: DirectHandle<FixedArray> = if enum_length > 0 {
        internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FixedArray>(
            EnumCache::keys(
                DescriptorArray::enum_cache(
                    Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                )
                .op_arrow(),
            ),
            isolate,
        )
    } else {
        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ))
    };
    let int_elem_len = elem_len as i32;
    MaybeDirectHandle::<ForInEnumeratorHolder>::new_T_259::<ForInEnumeratorHolder>(Factory::NewForInEnumeratorHolder(
        Isolate::factory(isolate),
        map,
        named_keys,
        Smi::FromInt(int_elem_len),
        Smi::FromInt(int_elem_len.wrapping_add(enum_length)),
        allocation_type::kYoung,
    ))
}

/// Returns either a FixedArray of keys, a ForInEnumeratorHolder (if {receiver}
/// has fast packed elements, simple properties, and an empty prototype chain),
/// or, if the given {receiver} has an enum cache that contains all enumerable
/// properties of the {receiver} and its prototypes have none, the map of the
/// {receiver}. This is used to speed up the check for deletions during a
/// for-in.
pub unsafe fn Enumerate(isolate: *mut Isolate, receiver: DirectHandle<JSReceiver>) -> MaybeDirectHandle<HeapObject> {
    JSObject::MakePrototypesFast(DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver), kStartAtReceiver, isolate);
    rt::local!(accumulator, FastKeyAccumulator);
    FastKeyAccumulator::ctor(
        accumulator,
        isolate,
        receiver,
        key_collection_mode::kIncludePrototypes,
        ENUMERABLE_STRINGS,
        true,
        false,
    );
    // Test if we have an enum cache for {receiver}.
    if !FastKeyAccumulator::has_initialized_and_usable_enum_cache(accumulator) {
        let mut holder = DirectHandle::<ForInEnumeratorHolder>::new();
        if TryCreateEnumeratorHolder(isolate, receiver, accumulator)
            .internal_ToHandle_T_const_282_87837(&raw mut holder)
        {
            return MaybeDirectHandle::<HeapObject>::new_T_259::<ForInEnumeratorHolder>(holder);
        }
        let mut keys = Handle::<FixedArray>::new();
        let mut is_from_enum_cache = false;
        if !FastKeyAccumulator::GetKeys(
            accumulator,
            if FastKeyAccumulator::may_have_elements(accumulator) {
                get_keys_conversion::kConvertToString
            } else {
                get_keys_conversion::kNoNumbers
            },
            &raw mut is_from_enum_cache,
        )
        .internal_To_T_const_80_722a3(&raw mut keys)
        {
            return MaybeDirectHandle::<HeapObject>::new_NullMaybeType(kNullMaybe);
        }
        // Test again, since cache may have been built by GetKeys() calls above.
        if !FastKeyAccumulator::has_initialized_and_usable_enum_cache(accumulator) {
            if is_from_enum_cache {
                // Don't leak the enum cache.
                keys = Factory::CopyFixedArray(Isolate::factory(isolate), keys);
            }
            return MaybeDirectHandle::<HeapObject>::new_T_263::<FixedArray>(keys);
        }
    }
    MaybeDirectHandle::<HeapObject>::new_T_259::<Map>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
        HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    ))
}

/// This is a slight modification of JSReceiver::HasProperty, dealing with
/// the oddities of JSProxy and JSModuleNamespace in for-in filter.
pub unsafe fn HasEnumerableProperty(
    isolate: *mut Isolate,
    receiver: DirectHandle<JSReceiver>,
    key: DirectHandle<Object>,
) -> MaybeDirectHandle<Object> {
    let mut success = false;
    let mut result = v8_Just_T_148_b0ff5::<PropertyAttributes>(ABSENT);
    rt::local!(lookup_key, PropertyKey);
    PropertyKey::ctor_Object_DirectHandle(lookup_key, isolate, key, &raw mut success);
    if !success {
        return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    rt::local!(it, LookupIterator);
    LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_PropertyKey_ref__a2a8a(
        it,
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver),
        *lookup_key,
        LookupIterator::DEFAULT,
    );
    loop {
        'next: {
            match LookupIterator::state(it) {
                LookupIterator::TRANSITION => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::JSPROXY => {
                    // For proxies we have to invoke the [[GetOwnProperty]] trap.
                    result = JSProxy::GetPropertyAttributes(it);
                    if result.v8_IsNothing_const_179c1() {
                        return MaybeDirectHandle::<Object>::new();
                    }
                    if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const result) == ABSENT {
                        // Continue lookup on the proxy's prototype.
                        let proxy = LookupIterator::GetHolder::<JSProxy>(it);
                        let mut prototype = DirectHandle::<Object>::new();
                        if !JSProxy::GetPrototype(proxy).internal_To_T_const_289_76f8d::<Object>(&raw mut prototype) {
                            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                        }
                        if IsNull(prototype.internal_op_deref_const_1a7e3()) {
                            return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                                FactoryBase::<Factory>::internal_undefined_value_cd139(
                                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                                ),
                            );
                        }
                        // We already have a stack-check in JSProxy::GetPrototype.
                        return HasEnumerableProperty(
                            isolate,
                            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
                                prototype,
                                SourceLocation::CurrentIfDebug(),
                            ),
                            key,
                        );
                    } else if (Maybe::<u32>::v8_FromJust_const_fc48b(&raw const result) & DONT_ENUM) as i32 != 0 {
                        return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                            FactoryBase::<Factory>::internal_undefined_value_cd139(
                                Isolate::factory(isolate) as *mut FactoryBase<Factory>
                            ),
                        );
                    } else {
                        return MaybeDirectHandle::<Object>::new_T_259::<Name>(LookupIterator::GetName(it));
                    }
                }
                LookupIterator::MODULE_NAMESPACE => {
                    // It triggers evaluation, because this access is like calling
                    // [[GetOwnProperty]] on deferred namespace object.
                    if JSDeferredModuleNamespace::TriggersEvaluation(it) {
                        let holder = LookupIterator::GetHolder::<JSDeferredModuleNamespace>(it);
                        JSDeferredModuleNamespace::EvaluateModuleSync(isolate, holder);
                        let isolate_2 = isolate;
                        if Isolate::has_exception(isolate_2) {
                            return MaybeDirectHandle::<Object>::new_NullMaybeType(kNullMaybe);
                        }
                    }
                    break 'next;
                }
                LookupIterator::STRING_LOOKUP_START_OBJECT => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                LookupIterator::WASM_OBJECT => {
                    // Continue to the prototype, if present.
                    break 'next;
                }
                LookupIterator::INTERCEPTOR => {
                    result = JSObject::GetPropertyAttributesWithInterceptor(it);
                    if result.v8_IsNothing_const_179c1() {
                        return MaybeDirectHandle::<Object>::new();
                    }
                    if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const result) != ABSENT {
                        return MaybeDirectHandle::<Object>::new_T_259::<Name>(LookupIterator::GetName(it));
                    }
                    break 'next;
                }
                LookupIterator::ACCESS_CHECK => {
                    if LookupIterator::HasAccess(it) {
                        break 'next;
                    }
                    result = JSObject::GetPropertyAttributesWithFailedAccessCheck(it);
                    if result.v8_IsNothing_const_179c1() {
                        return MaybeDirectHandle::<Object>::new();
                    }
                    if Maybe::<u32>::v8_FromJust_const_fc48b(&raw const result) != ABSENT {
                        return MaybeDirectHandle::<Object>::new_T_259::<Name>(LookupIterator::GetName(it));
                    }
                    return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
                }
                LookupIterator::TYPED_ARRAY_INDEX_NOT_FOUND => {
                    // TypedArray out-of-bounds access.
                    return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
                }
                LookupIterator::ACCESSOR => {
                    if IsJSModuleNamespace(LookupIterator::GetHolder::<Object>(it).internal_op_deref_const_1a7e3()) {
                        result = JSModuleNamespace::GetPropertyAttributes(it);
                        if result.v8_IsNothing_const_179c1() {
                            return MaybeDirectHandle::<Object>::new();
                        }
                    }
                    return MaybeDirectHandle::<Object>::new_T_259::<Name>(LookupIterator::GetName(it));
                }
                LookupIterator::DATA => {
                    return MaybeDirectHandle::<Object>::new_T_259::<Name>(LookupIterator::GetName(it));
                }
                LookupIterator::NOT_FOUND => {
                    return MaybeDirectHandle::<Object>::new_T_263::<Undefined>(
                        FactoryBase::<Factory>::internal_undefined_value_cd139(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    );
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        LookupIterator::Next(it);
    }
}

pub unsafe fn Runtime_ForInEnumerate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ForInEnumerate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ForInEnumerate(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let mut result = DirectHandle::<HeapObject>::new();
    let isolate_2 = isolate;
    if !Enumerate(isolate, receiver).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_e170f().base)
}

pub unsafe fn Runtime_ForInHasProperty(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ForInHasProperty(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ForInHasProperty(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(args.at::<JSReceiver>(0));
    let key = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let mut result = DirectHandle::<Object>::new();
    let isolate_2 = isolate;
    if !HasEnumerableProperty(isolate, receiver, key).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate)
            .boolean_value(!IsUndefined(result.internal_op_deref_const_1a7e3()))
            .base
            .base
            .base,
    )
}
