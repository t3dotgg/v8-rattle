// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/keys.cc, src/objects/keys.h

use crate::include::v8_maybe::{Just_bool_148, Maybe_bool, Nothing_bool, kNullMaybe};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::{sort_AtomicSlot_9ce9, sort_AtomicSlot_bd54};
use crate::lib::__optional::optional::optional_i32;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::hashmap::TemplateHashMapImpl_Handle_Name_i32_54ca;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69;
use crate::src::common::assert_scope::AllowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, ExceptionStatus, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, exception_status,
    kAcquireLoad, kStartAtPrototype, kStartAtReceiver, op_lnot,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AccessCheckInfo, DirectHandle_DescriptorArray, DirectHandle_FixedArray, DirectHandle_GlobalDictionary,
    DirectHandle_InterceptorInfo, DirectHandle_JSArray, DirectHandle_JSObject, DirectHandle_JSObjectOrUndefined,
    DirectHandle_JSProxy, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Name, DirectHandle_NameDictionary,
    DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_PrototypeInfo, DirectHandle_String_,
    Handle_FixedArray, Handle_Name, Handle_ObjectHashSet, Handle_OrderedHashSet,
    direct_handle_AccessCheckInfo_Tagged_AccessCheckInfo, direct_handle_GlobalDictionary,
    direct_handle_InterceptorInfo, direct_handle_JSArray, direct_handle_JSReceiver, direct_handle_Map,
    direct_handle_NameDictionary, direct_handle_Object, handle_FixedArray,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_FixedArray, MaybeHandle_FixedArray};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::api_callbacks::{AccessCheckInfo, GetHolderForApi, InterceptorInfo};
use crate::src::objects::casting::{
    Cast_21d6, Cast_FixedArray_7e3f, Cast_InterceptorInfo_39bd, Cast_JSArray_e928, Cast_JSGlobalObject_JSObject_Tagged,
    Cast_JSObject_JSReceiver_DirectHandle, Cast_JSObject_JSReceiver_Tagged, Cast_JSProxy_JSReceiver_DirectHandle,
    Cast_JSReceiver_HeapObject_Tagged, Cast_JSReceiver_JSPrototype_Tagged, Cast_JSReceiver_Object_DirectHandle,
    Cast_Name_Object_DirectHandle, Cast_Name_Object_Tagged, Cast_OrderedHashSet_a259, Cast_PrototypeInfo_7e68,
    Cast_String__Object_DirectHandle, Cast_String__Object_Tagged, Cast_Symbol_Object_Tagged, Cast_d94a,
};
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    Dictionary_GlobalDictionary_84a6, Dictionary_NameDictionary_67b6, EnumIndexComparator_GlobalDictionary,
    EnumIndexComparator_NameDictionary, GlobalDictionary, NameDictionary,
};
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessor_vtable};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    HashTableBase, HashTable_GlobalDictionary_a754, HashTable_NameDictionary_bcd9,
    HashTable_ObjectHashSet_ObjectHashSetShape, ObjectHashSet,
};
use crate::src::objects::heap_object::{
    HeapObject, IsFixedArray, IsJSDeferredModuleNamespace_Tagged_HeapObject, IsJSGlobalObject_Tagged_HeapObject,
    IsJSModuleNamespace_Tagged_HeapObject, IsJSObject_Tagged_HeapObject, IsJSProxy_Tagged_HeapObject, IsName, IsString,
    IsSymbol, IsSymbol_Tagged_HeapObject, IsWasmObject_Tagged_HeapObject,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    IsAccessCheckNeeded_Tagged_HeapObject, IsCustomElementsReceiverMap, Object, UPDATE_WRITE_BARRIER, element_types,
};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable_OrderedHashSet_1};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ALL_PROPERTIES, DONT_ENUM, ENUMERABLE_STRINGS, ONLY_ENUMERABLE, PRIVATE_NAMES_ONLY, PropertyFilter, SKIP_STRINGS,
    SKIP_SYMBOLS, kInvalidEnumCacheSentinel, property_location,
};
use crate::src::objects::prototype::{PrototypeIterator, PrototypeIterator_WhereToEnd};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_DescriptorArray, Tagged_FixedArray, Tagged_GlobalDictionary, Tagged_JSObject, Tagged_JSReceiver, Tagged_Map,
    Tagged_NameDictionary, Tagged_Object, Tagged_PrototypeInfo, Tagged_Union_Smi_FixedArray_Undefined,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

pub unsafe fn AddKey(
    key: Tagged_Object,
    combined_keys: DirectHandle_FixedArray,
    descs: DirectHandle_DescriptorArray,
    nof_descriptors: i32,
    target: i32,
) -> i32 {
    let mut range_1 = InternalIndex_Range::new(nof_descriptors as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        if DescriptorArray::GetKey(descs.op_arrow().op_arrow().op_arrow(), i).base.base.op_eq_1_usize(key.base) {
            return 0;
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    TaggedArrayBase_FixedArray_Object::set(
        combined_keys.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
        target as u32,
        key,
        TaggedArrayBase_FixedArray_Object::kDefaultMode,
    );
    1
}

pub unsafe fn CombineKeys(
    isolate: *mut Isolate,
    own_keys: Handle_FixedArray,
    prototype_chain_keys: Handle_FixedArray,
    receiver: DirectHandle_JSReceiver,
    may_have_elements: bool,
) -> Handle_FixedArray {
    let prototype_chain_keys_length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*prototype_chain_keys.op_arrow().op_arrow()).base.base,
    ));
    if prototype_chain_keys_length == 0 {
        return own_keys;
    }
    let map = HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject);
    let nof_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
    if nof_descriptors == 0 && !may_have_elements {
        return prototype_chain_keys;
    }
    let descs = DirectHandle_DescriptorArray::new(Map::instance_descriptors(map.op_arrow()), isolate);
    let own_keys_length: u32 = if own_keys.base.is_null() {
        0
    } else {
        *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*own_keys.op_arrow().op_arrow()).base.base,
        ))
    };
    let combined_keys = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        own_keys_length.wrapping_add(prototype_chain_keys_length),
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    if own_keys_length != 0 {
        TaggedArrayBase_FixedArray_Object::CopyElements(
            isolate,
            combined_keys.op_deref(),
            0,
            own_keys.op_deref(),
            0,
            own_keys_length,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
    let mut target_keys_length = own_keys_length;
    for i in 0..prototype_chain_keys_length {
        target_keys_length = target_keys_length.wrapping_add(AddKey(
            TaggedArrayBase_FixedArray_Object::get(
                prototype_chain_keys.op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            ),
            DirectHandle_FixedArray::new_FixedArray(combined_keys),
            descs,
            nof_descriptors,
            target_keys_length as i32,
        ) as u32);
    }
    FixedArray::RightTrimOrEmpty_Handle(isolate, combined_keys, target_keys_length)
}

impl KeyAccumulator {
    // static
    pub unsafe fn GetKeys_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle_JSReceiver,
        mode: KeyCollectionMode,
        filter: PropertyFilter,
        keys_conversion: GetKeysConversion,
        is_for_in: bool,
        skip_indices: bool,
    ) -> MaybeHandle_FixedArray {
        let mut accumulator = rt::room!(FastKeyAccumulator);
        FastKeyAccumulator::ctor(&raw mut accumulator, isolate, object, mode, filter, is_for_in, skip_indices);
        let mut is_from_enum_cache: bool = false;
        let maybe_keys =
            FastKeyAccumulator::GetKeys(&raw mut accumulator, keys_conversion, &raw mut is_from_enum_cache);
        let mut keys = Handle_FixedArray::new();
        if !maybe_keys.To_FixedArray(&raw mut keys) {
            return MaybeHandle_FixedArray::new_NullMaybeType(kNullMaybe);
        }
        if is_from_enum_cache {
            keys = Factory::CopyFixedArray(Isolate::factory(isolate), keys);
        }
        MaybeHandle_FixedArray::new_FixedArray(keys)
    }

    pub unsafe fn GetKeys(this: *mut Self, convert: GetKeysConversion) -> Handle_FixedArray {
        if (*this).keys_.base.is_null() {
            return FactoryBase_Factory::empty_fixed_array(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory
            );
        }
        let result = OrderedHashSet::ConvertToKeysArray(Self::isolate(this), Self::keys(this), convert);
        if (*this).try_prototype_info_cache_ && !(*this).first_prototype_map_.is_null() {
            let mut prototype_info = DirectHandle_PrototypeInfo::new();
            Map::GetOrCreatePrototypeChainValidityCell(
                (*this).first_prototype_map_,
                (*this).isolate_,
                &raw mut prototype_info,
            );
            PrototypeInfo::set_prototype_chain_enum_cache(
                prototype_info.op_arrow().op_arrow().op_arrow(),
                Tagged_Union_Smi_FixedArray_Undefined::new_FixedArray(result.op_deref()),
                UPDATE_WRITE_BARRIER,
            );
        }
        result
    }

    pub unsafe fn keys(this: *mut Self) -> Handle_OrderedHashSet {
        Cast_OrderedHashSet_a259((*this).keys_, SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn AddKey(this: *mut Self, key: Tagged_Object, convert: AddKeyConversion) -> ExceptionStatus {
        Self::AddKey_DirectHandle_Object(this, direct_handle_Object(key, (*this).isolate_), convert)
    }

    pub unsafe fn AddKey_DirectHandle_Object(
        this: *mut Self,
        mut key: DirectHandle_Object,
        convert: AddKeyConversion,
    ) -> ExceptionStatus {
        if (*this).filter_ as i32 == PRIVATE_NAMES_ONLY as i32 {
            if !IsSymbol(key.op_deref()) {
                return exception_status::kSuccess;
            }
            if !Symbol::is_any_private_name(
                Cast_Symbol_Object_Tagged(key.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            ) {
                return exception_status::kSuccess;
            }
        } else if IsSymbol(key.op_deref()) {
            if ((*this).filter_ as i32 & SKIP_SYMBOLS as i32) != 0 {
                return exception_status::kSuccess;
            }
            if Symbol::is_any_private(
                Cast_Symbol_Object_Tagged(key.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
            ) {
                return exception_status::kSuccess;
            }
        } else if ((*this).filter_ as i32 & SKIP_STRINGS as i32) != 0 {
            return exception_status::kSuccess;
        }
        if Self::IsShadowed(this, key) {
            return exception_status::kSuccess;
        }
        if (*this).keys_.base.is_null() {
            (*this).keys_ =
                OrderedHashSet::Allocate_Isolate((*this).isolate_, 16, allocation_type::kYoung).ToHandleChecked();
        }
        let mut index: u32 = 0;
        if convert as i32 == CONVERT_TO_ARRAY_INDEX as i32
            && IsString(key.op_deref())
            && String_::AsArrayIndex(
                Cast_String__Object_DirectHandle(key, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                &raw mut index,
            )
        {
            key = DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                index,
            ));
        }
        let new_set_candidate = OrderedHashSet::Add_Handle(Self::isolate(this), Self::keys(this), key);
        let mut new_set = Handle_OrderedHashSet::new();
        if !new_set_candidate.ToHandle_OrderedHashSet(&raw mut new_set) {
            Isolate::clear_exception((*this).isolate_);
            let isolate__ = (*this).isolate_;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate__), message_template::kTooManyProperties)
                        .op_deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return exception_status::kException;
        }
        if new_set.op_deref().base.base.op_ne_1_usize((*this).keys_.op_deref().base.base) {
            // The keys_ Set is converted directly to a FixedArray in GetKeys which can
            // be left-trimmer. Hence the previous Set should not keep a pointer to the
            // new one.
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                &raw mut (*(*this).keys_.op_arrow().op_arrow()).base.base.base,
                OrderedHashTable_OrderedHashSet_1::NextTableIndex() as u32,
                Smi::zero(),
            );
            (*this).keys_ = new_set;
        }
        exception_status::kSuccess
    }

    pub unsafe fn AddKeys_DirectHandle_FixedArray(
        this: *mut Self,
        array: DirectHandle_FixedArray,
        convert: AddKeyConversion,
    ) -> ExceptionStatus {
        let add_length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*array.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..add_length {
            let current = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                TaggedArrayBase_FixedArray_Object::get(
                    array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                (*this).isolate_,
            );
            let status_enum_result = Self::AddKey_DirectHandle_Object(this, current, convert);
            if op_lnot(status_enum_result) {
                return status_enum_result;
            }
        }
        exception_status::kSuccess
    }

    pub unsafe fn AddKeys(this: *mut Self, array: DirectHandle_JSArray, convert: AddKeyConversion) -> ExceptionStatus {
        let accessor = JSObject::GetElementsAccessor(array.op_arrow().op_arrow().op_arrow() as *const JSObject);
        ((**(accessor as *const *const ElementsAccessor_vtable)).AddElementsToKeyAccumulator)(
            accessor,
            rt::same_bytes(DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(array)),
            this,
            convert,
        )
    }
}

pub unsafe fn FilterProxyKeys(
    accumulator: *mut KeyAccumulator,
    owner: DirectHandle_JSProxy,
    keys: DirectHandle_FixedArray,
    filter: PropertyFilter,
    skip_indices: bool,
) -> MaybeDirectHandle_FixedArray {
    if filter as i32 == ALL_PROPERTIES as i32 {
        // Nothing to do.
        return MaybeDirectHandle_FixedArray::new_FixedArray_DirectHandle_FixedArray(keys);
    }
    let isolate = KeyAccumulator::isolate(accumulator);
    let mut store_position: u32 = 0;
    let keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*keys.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    for i in 0..keys_len {
        let key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
            Cast_Name_Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if Object::FilterKey(Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base), filter) {
            continue;
        }
        if skip_indices {
            let mut index: u32 = 0;
            if Name::AsArrayIndex(key.op_arrow().op_arrow().op_arrow(), &raw mut index) {
                continue;
            }
        }
        if (filter as i32 & ONLY_ENUMERABLE as i32) != 0 {
            let mut desc = PropertyDescriptor::new();
            let found = JSProxy::GetOwnPropertyDescriptor(isolate, owner, key, &raw mut desc);
            if found.IsEmpty() {
                return MaybeDirectHandle_FixedArray::new();
            }
            if !Maybe_bool::FromJust_const(&raw const found) {
                continue;
            }
            if !PropertyDescriptor::enumerable(&raw const desc) {
                KeyAccumulator::AddShadowingKey(accumulator, DirectHandle_Object::new_Name_DirectHandle_Name(key));
                continue;
            }
        }
        // Keep this key.
        if store_position != i {
            TaggedArrayBase_FixedArray_Object::set(
                keys.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                store_position,
                Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        store_position = store_position.wrapping_add(1);
    }
    MaybeDirectHandle_FixedArray::new_FixedArray_DirectHandle_FixedArray(FixedArray::RightTrimOrEmpty_DirectHandle(
        isolate,
        keys,
        store_position,
    ))
}

impl KeyAccumulator {
    // Returns "nothing" in case of exception, "true" on success.
    pub unsafe fn AddKeysFromJSProxy(
        this: *mut Self,
        proxy: DirectHandle_JSProxy,
        mut keys: DirectHandle_FixedArray,
    ) -> Maybe_bool {
        // Postpone the enumerable check for for-in to the ForInFilter step.
        if !(*this).is_for_in_ {
            if !FilterProxyKeys(this, proxy, keys, (*this).filter_, (*this).skip_indices_).To_FixedArray(&raw mut keys)
            {
                return Maybe_bool::new_NullMaybeType(kNullMaybe);
            }
        }
        if op_lnot(Self::AddKeys_DirectHandle_FixedArray(this, keys, CONVERT_TO_ARRAY_INDEX)) {
            return Nothing_bool();
        }
        Just_bool_148(true)
    }

    pub unsafe fn CollectKeys(
        this: *mut Self,
        receiver: DirectHandle_JSReceiver,
        object: DirectHandle_JSReceiver,
    ) -> Maybe_bool {
        // Proxies have no hidden prototype and we should not trigger the
        // [[GetPrototypeOf]] trap on the last iteration when using
        // AdvanceFollowingProxies.
        if (*this).mode_ == key_collection_mode::kOwnOnly && IsJSProxy_Tagged_HeapObject(object.op_deref().base) {
            if Self::CollectOwnJSProxyKeys(
                this,
                receiver,
                Cast_JSProxy_JSReceiver_DirectHandle(object, SourceLocation::CurrentIfDebug()),
            )
            .IsEmpty()
            {
                return Nothing_bool();
            }
            return Just_bool_148(true);
        }
        let end: PrototypeIterator_WhereToEnd = if (*this).mode_ == key_collection_mode::kOwnOnly {
            PrototypeIterator::END_AT_NON_HIDDEN
        } else {
            PrototypeIterator::END_AT_NULL
        };
        {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(
                &raw mut iter,
                (*this).isolate_,
                object,
                kStartAtReceiver,
                end,
            );
            while !PrototypeIterator::IsAtEnd(&raw const iter) {
                // Start the shadow checks only after the first prototype has added
                // shadowing keys.
                if Self::HasShadowingKeys(this) {
                    (*this).skip_shadow_check_ = false;
                }
                let current = PrototypeIterator::GetCurrent_JSReceiver_PrototypeIterator_ref(&raw const iter);
                let mut result = Just_bool_148(false);
                if IsJSProxy_Tagged_HeapObject(current.op_deref().base) {
                    result = Self::CollectOwnJSProxyKeys(
                        this,
                        receiver,
                        Cast_JSProxy_JSReceiver_DirectHandle(current, SourceLocation::CurrentIfDebug()),
                    );
                } else if IsWasmObject_Tagged_HeapObject(current.op_deref().base) {
                    if (*this).mode_ == key_collection_mode::kIncludePrototypes {
                        // No keys to report, also no reason to stop iterating.
                        result = Just_bool_148(true);
                    }
                } else {
                    result = Self::CollectOwnKeys(
                        this,
                        Cast_JSObject_JSReceiver_DirectHandle(current, SourceLocation::CurrentIfDebug()),
                    );
                }
                if result.IsEmpty() {
                    return Nothing_bool();
                }
                if !Maybe_bool::FromJust_const(&raw const result) {
                    break;
                }
                // Iterate through proxies but ignore access checks case on API objects for
                // OWN_ONLY keys handled in CollectOwnKeys.
                if !PrototypeIterator::AdvanceFollowingProxiesIgnoringAccessChecks(&raw mut iter) {
                    return Nothing_bool();
                }
                if !(*this).last_non_empty_prototype_.is_null()
                    && (*this)
                        .last_non_empty_prototype_
                        .op_deref()
                        .base
                        .base
                        .op_eq_1_usize(current.op_deref().base.base)
                {
                    break;
                }
            }
        }
        Just_bool_148(true)
    }

    pub unsafe fn HasShadowingKeys(this: *mut Self) -> bool { !(*this).shadowing_keys_.base.is_null() }

    pub unsafe fn IsShadowed(this: *mut Self, key: DirectHandle_Object) -> bool {
        if !Self::HasShadowingKeys(this) || (*this).skip_shadow_check_ {
            return false;
        }
        ObjectHashSet::Has((*this).shadowing_keys_.op_arrow().op_arrow(), (*this).isolate_, key)
    }

    pub unsafe fn AddShadowingKey_Tagged_Object(
        this: *mut Self,
        key: Tagged_Object,
        allow_gc: *mut AllowGarbageCollection,
    ) {
        if (*this).mode_ == key_collection_mode::kOwnOnly {
            return;
        }
        Self::AddShadowingKey(this, direct_handle_Object(key, (*this).isolate_));
    }

    pub unsafe fn AddShadowingKey(this: *mut Self, key: DirectHandle_Object) {
        if (*this).mode_ == key_collection_mode::kOwnOnly {
            return;
        }
        if (*this).shadowing_keys_.base.is_null() {
            (*this).shadowing_keys_ = HashTable_ObjectHashSet_ObjectHashSetShape::New_Isolate(
                (*this).isolate_,
                16,
                allocation_type::kYoung,
                USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        (*this).shadowing_keys_ = ObjectHashSet::Add(Self::isolate(this), (*this).shadowing_keys_, key);
    }
}

pub unsafe fn TrySettingEmptyEnumCache(object: Tagged_JSReceiver) {
    let map = HeapObject::map(object.op_arrow() as *const HeapObject);
    if !Map::OnlyHasSimpleProperties(map.op_arrow()) {
        return;
    }
    if Map::NumberOfEnumerableProperties(map.op_arrow()) > 0 {
        return;
    }
    Map::SetEnumLength(map.op_arrow(), 0);
}

pub unsafe fn CheckAndInitializeEmptyEnumCache(object: Tagged_JSReceiver) -> bool {
    if Map::EnumLength(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()) == kInvalidEnumCacheSentinel
    {
        TrySettingEmptyEnumCache(object);
    }
    if Map::EnumLength(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()) != 0 {
        return false;
    }
    !JSObject::HasEnumerableElements(
        Cast_JSObject_JSReceiver_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow(),
    )
}

impl FastKeyAccumulator {
    pub unsafe fn Prepare(this: *mut Self) {
        // Directly go for the fast path for OWN_ONLY keys.
        if (*this).mode_ == key_collection_mode::kOwnOnly {
            return;
        }
        // Fully walk the prototype chain and find the last prototype with keys.
        (*this).has_initialized_and_usable_enum_cache_ = false;
        (*this).has_empty_prototype_ = true;
        (*this).only_own_has_simple_elements_ = !IsCustomElementsReceiverMap(HeapObject::map(
            (*this).receiver_.op_arrow().op_arrow().op_arrow() as *const HeapObject,
        ));
        let mut last_prototype = Tagged_JSReceiver::new();
        (*this).may_have_elements_ = Self::MayHaveElements(this, (*this).receiver_.op_deref());
        {
            let mut iter = rt::room!(PrototypeIterator);
            PrototypeIterator::ctor(
                &raw mut iter,
                (*this).isolate_,
                (*this).receiver_.op_deref(),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            while !PrototypeIterator::IsAtEnd(&raw const iter) {
                'next: {
                    let current = PrototypeIterator::GetCurrent_JSReceiver(&raw const iter);
                    if !(*this).may_have_elements_ || (*this).only_own_has_simple_elements_ {
                        if Self::MayHaveElements(this, current) {
                            (*this).may_have_elements_ = true;
                            (*this).only_own_has_simple_elements_ = false;
                        }
                    }
                    let has_no_properties = CheckAndInitializeEmptyEnumCache(current);
                    if has_no_properties {
                        break 'next;
                    }
                    last_prototype = current;
                    (*this).has_empty_prototype_ = false;
                }
                PrototypeIterator::Advance(&raw mut iter);
            }
        }
        // Check if we should try to create/use prototype info cache.
        (*this).try_prototype_info_cache_ = Self::TryPrototypeInfoCache(this, (*this).receiver_);
        if (*this).has_prototype_info_cache_ {
            return;
        }
        if (*this).has_empty_prototype_ {
            (*this).has_initialized_and_usable_enum_cache_ = Map::EnumLength(
                HeapObject::map((*this).receiver_.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            ) != kInvalidEnumCacheSentinel
                && !(*this).may_have_elements_;
        } else if !last_prototype.base.is_null() {
            (*this).last_non_empty_prototype_ = direct_handle_JSReceiver(last_prototype, (*this).isolate_);
        }
    }
}

pub unsafe fn ReduceFixedArrayTo(
    isolate: *mut Isolate,
    array: Handle_FixedArray,
    length: u32,
    used_same_array: *mut bool,
) -> Handle_FixedArray {
    let array_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*array.op_arrow().op_arrow()).base.base,
    ));
    if array_len == length {
        *used_same_array = true;
        return array;
    }
    Factory::CopyFixedArrayUpTo(
        Isolate::factory(isolate),
        DirectHandle_FixedArray::new_FixedArray(array),
        length,
        allocation_type::kYoung,
    )
}

// Initializes and directly returns the enum cache. Users of this function
// have to make sure to never directly leak the enum cache (check the value
// of the out parameter is_from_enum_cache).
pub unsafe fn GetFastEnumPropertyKeys(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    is_from_enum_cache: *mut bool,
) -> Handle_FixedArray {
    let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
        HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base),
        isolate,
    );
    let keys = Handle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
        EnumCache::keys(
            DescriptorArray::enum_cache(Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow())
                .op_arrow(),
        ),
        isolate,
    );
    // Check if the {map} has a valid enum length, which implies that it
    // must have a valid enum cache as well.
    let mut enum_length = Map::EnumLength(map.op_arrow().op_arrow().op_arrow());
    if enum_length != kInvalidEnumCacheSentinel {
        StatsCounter::Increment(Counters::enum_cache_hits(Isolate::counters(isolate)), 1);
        return ReduceFixedArrayTo(isolate, keys, enum_length as u32, is_from_enum_cache);
    }
    // Determine the actual number of enumerable properties of the {map}.
    enum_length = Map::NumberOfEnumerableProperties(map.op_arrow().op_arrow().op_arrow());
    if enum_length as u32
        <= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*keys.op_arrow().op_arrow()).base.base,
        ))
    {
        if Map::OnlyHasSimpleProperties(map.op_arrow().op_arrow().op_arrow()) {
            Map::SetEnumLength(map.op_arrow().op_arrow().op_arrow(), enum_length);
        }
        StatsCounter::Increment(Counters::enum_cache_hits(Isolate::counters(isolate)), 1);
        return ReduceFixedArrayTo(isolate, keys, enum_length as u32, is_from_enum_cache);
    }
    *is_from_enum_cache = true;
    FastKeyAccumulator::InitializeFastPropertyEnumCache(isolate, map, enum_length, allocation_type::kOld)
}

pub unsafe fn GetOwnKeysWithElements_0(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    convert: GetKeysConversion,
    skip_indices: bool,
    is_from_enum_cache: *mut bool,
) -> MaybeHandle_FixedArray {
    let mut keys = Handle_FixedArray::new();
    // TODO(cbruni): preallocate big enough array to also hold elements.
    keys = KeyAccumulator::GetOwnEnumPropertyKeys(isolate, object, is_from_enum_cache);
    let mut result = MaybeHandle_FixedArray::new();
    if skip_indices {
        result = MaybeHandle_FixedArray::new_FixedArray(keys);
    } else {
        let accessor = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
        result = ElementsAccessor::PrependElementIndices(
            accessor,
            isolate,
            object,
            DirectHandle_FixedArray::new_FixedArray(keys),
            convert,
            ONLY_ENUMERABLE,
        );
        // PrependElementIndices always returns a new array.
        *is_from_enum_cache = false;
    }
    let mut result_array = Handle_FixedArray::new();
    if (*v8_flags.p()).trace_for_in_enumerate.to_bool() && result.ToHandle_FixedArray(&raw mut result_array) {
        PrintF(
            c"| strings=%d symbols=0 elements=%u || prototypes>=1 ||\n".as_ptr(),
            rt::va!(
                *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*keys.op_arrow().op_arrow()).base.base
                )),
                (*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*result_array.op_arrow().op_arrow()).base.base
                )))
                .wrapping_sub(*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*keys.op_arrow().op_arrow()).base.base
                )))
            ),
        );
    }
    result
}

pub unsafe fn GetOwnKeysWithElements_1(
    isolate: *mut Isolate,
    object: DirectHandle_JSObject,
    convert: GetKeysConversion,
    skip_indices: bool,
    is_from_enum_cache: *mut bool,
) -> MaybeHandle_FixedArray {
    let mut keys = Handle_FixedArray::new();
    keys = GetFastEnumPropertyKeys(isolate, object, is_from_enum_cache);
    let mut result = MaybeHandle_FixedArray::new();
    if skip_indices {
        result = MaybeHandle_FixedArray::new_FixedArray(keys);
    } else {
        let accessor = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
        result = ElementsAccessor::PrependElementIndices(
            accessor,
            isolate,
            object,
            DirectHandle_FixedArray::new_FixedArray(keys),
            convert,
            ONLY_ENUMERABLE,
        );
        // PrependElementIndices always returns a new array.
        *is_from_enum_cache = false;
    }
    let mut result_array = Handle_FixedArray::new();
    if (*v8_flags.p()).trace_for_in_enumerate.to_bool() && result.ToHandle_FixedArray(&raw mut result_array) {
        PrintF(
            c"| strings=%d symbols=0 elements=%u || prototypes>=1 ||\n".as_ptr(),
            rt::va!(
                *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*keys.op_arrow().op_arrow()).base.base
                )),
                (*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*result_array.op_arrow().op_arrow()).base.base
                )))
                .wrapping_sub(*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*keys.op_arrow().op_arrow()).base.base
                )))
            ),
        );
    }
    result
}

impl FastKeyAccumulator {
    pub unsafe fn GetKeys(
        this: *mut Self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle_FixedArray {
        // TODO(v8:9401): We should extend the fast path of KeyAccumulator::GetKeys to
        // also use fast path even when filter = SKIP_SYMBOLS. We used to pass wrong
        // filter to use fast path in cases where we tried to verify all properties
        // are enumerable. However these checks weren't correct and passing the wrong
        // filter led to wrong behaviour.
        if (*this).filter_ as i32 == ENUMERABLE_STRINGS as i32 {
            let mut keys = Handle_FixedArray::new();
            if Self::GetKeysFast(this, keys_conversion, is_from_enum_cache).ToHandle_FixedArray(&raw mut keys) {
                return MaybeHandle_FixedArray::new_FixedArray(keys);
            }
            if Isolate::has_exception((*this).isolate_) {
                return MaybeHandle_FixedArray::new();
            }
        } else if (*this).filter_ as i32 == SKIP_STRINGS as i32 && !Self::MayHaveSymbols(this) {
            return MaybeHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory));
        }
        if (*this).try_prototype_info_cache_ {
            return Self::GetKeysWithPrototypeInfoCache(this, keys_conversion, is_from_enum_cache);
        }
        Self::GetKeysSlow(this, keys_conversion)
    }

    pub unsafe fn MayHaveSymbols(this: *mut Self) -> bool {
        let own_only: bool = (*this).has_empty_prototype_ || (*this).mode_ == key_collection_mode::kOwnOnly;
        let map = HeapObject::map((*this).receiver_.op_arrow().op_arrow().op_arrow() as *const HeapObject);
        if !own_only || IsCustomElementsReceiverMap(map) {
            return true;
        }
        if Map::is_dictionary_map(map.op_arrow()) {
            // TODO(olivf): Keep a bit in the dictionary to remember if we have any
            // symbols.
            return true;
        }
        let num = Map::NumberOfOwnDescriptors(map.op_arrow());
        if num == 0 {
            return false;
        }
        let enum_length = Map::EnumLength(
            HeapObject::map((*this).receiver_.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
        );
        if enum_length != kInvalidEnumCacheSentinel {
            return enum_length != num;
        }
        // TODO(olivf): Keep a bit in the descriptor to remember if we have any
        // symbols.
        true
    }

    pub unsafe fn GetKeysFast(
        this: *mut Self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle_FixedArray {
        let own_only: bool = (*this).has_empty_prototype_ || (*this).mode_ == key_collection_mode::kOwnOnly;
        let map = HeapObject::map((*this).receiver_.op_arrow().op_arrow().op_arrow() as *const HeapObject);
        if !own_only || IsCustomElementsReceiverMap(map) {
            return MaybeHandle_FixedArray::new();
        }
        let object = Cast_JSObject_JSReceiver_DirectHandle((*this).receiver_, SourceLocation::CurrentIfDebug());
        // Do not try to use the enum-cache for dict-mode objects.
        if Map::is_dictionary_map(map.op_arrow()) {
            return GetOwnKeysWithElements_0(
                (*this).isolate_,
                object,
                keys_conversion,
                (*this).skip_indices_ || !(*this).may_have_elements_,
                is_from_enum_cache,
            );
        }
        let enum_length = Map::EnumLength(
            HeapObject::map((*this).receiver_.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
        );
        if enum_length == kInvalidEnumCacheSentinel {
            let mut keys = Handle_FixedArray::new();
            // Try initializing the enum cache and return own properties.
            if Self::GetOwnKeysWithUninitializedEnumLength(this, is_from_enum_cache).ToHandle_FixedArray(&raw mut keys)
            {
                if (*v8_flags.p()).trace_for_in_enumerate.to_bool() {
                    PrintF(
                        c"| strings=%d symbols=0 elements=0 || prototypes>=1 ||\n".as_ptr(),
                        rt::va!(*SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                            &raw const (*keys.op_arrow().op_arrow()).base.base
                        ))),
                    );
                }
                (*this).has_initialized_and_usable_enum_cache_ = Map::EnumLength(
                    HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                ) != kInvalidEnumCacheSentinel;
                return MaybeHandle_FixedArray::new_FixedArray(keys);
            }
        }
        // The properties-only case failed because there were probably elements on the
        // receiver.
        GetOwnKeysWithElements_1(
            (*this).isolate_,
            object,
            keys_conversion,
            (*this).skip_indices_ || !(*this).may_have_elements_,
            is_from_enum_cache,
        )
    }

    // static
    pub unsafe fn InitializeFastPropertyEnumCache(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        enum_length: i32,
        allocation: AllocationType,
    ) -> Handle_FixedArray {
        let descriptors =
            DirectHandle_DescriptorArray::new(Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()), isolate);
        StatsCounter::Increment(Counters::enum_cache_misses(Isolate::counters(isolate)), 1);
        // Create the keys array.
        let mut index: u32 = 0;
        let mut fields_only: bool = true;
        let keys = FactoryBase_Factory::NewFixedArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            enum_length as u32,
            allocation,
            AllocationHint::new(),
        );
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().op_arrow().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), i);
                if details.IsDontEnum() {
                    break 'next;
                }
                let key = Tagged_Object::new_TaggedImpl_1_usize(
                    DescriptorArray::GetKey(descriptors.op_arrow().op_arrow().op_arrow(), i).base.base,
                );
                if IsSymbol(key) {
                    break 'next;
                }
                TaggedArrayBase_FixedArray_Object::set(
                    keys.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    index,
                    key,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                if details.location() != property_location::kField {
                    fields_only = false;
                }
                index = index.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Optionally also create the indices array.
        let mut indices = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        if fields_only {
            indices = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                enum_length as u32,
                allocation,
                AllocationHint::new(),
            ));
            index = 0;
            let raw_map: Tagged_Map = map.op_deref();
            let raw_indices: Tagged_FixedArray = indices.op_deref();
            let raw_descriptors: Tagged_DescriptorArray = descriptors.op_deref();
            let mut range_2 = Map::IterateOwnDescriptors(raw_map.op_arrow());
            let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
            let end_2 = InternalIndex_Range::end(&raw mut range_2);
            while begin_2.op_ne(end_2) {
                'next: {
                    let i = InternalIndex::op_deref(&raw mut begin_2);
                    let details = DescriptorArray::GetDetails(raw_descriptors.op_arrow(), i);
                    if details.IsDontEnum() {
                        break 'next;
                    }
                    let key = Tagged_Object::new_TaggedImpl_1_usize(
                        DescriptorArray::GetKey(raw_descriptors.op_arrow(), i).base.base,
                    );
                    if IsSymbol(key) {
                        break 'next;
                    }
                    let field_index = FieldIndex::ForDetails(raw_map, details);
                    TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                        raw_indices.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                        index,
                        Smi::FromInt(field_index.GetLoadByFieldIndex()),
                    );
                    index = index.wrapping_add(1);
                }
                InternalIndex::op_inc(&raw mut begin_2);
            }
        }
        DescriptorArray::InitializeOrChangeEnumCache(
            descriptors,
            isolate,
            DirectHandle_FixedArray::new_FixedArray(keys),
            indices,
            allocation,
        );
        if Map::OnlyHasSimpleProperties(map.op_arrow().op_arrow().op_arrow()) {
            Map::SetEnumLength(map.op_arrow().op_arrow().op_arrow(), enum_length);
        }
        keys
    }

    pub unsafe fn GetOwnKeysWithUninitializedEnumLength(
        this: *mut Self,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle_FixedArray {
        let object = Cast_JSObject_JSReceiver_DirectHandle((*this).receiver_, SourceLocation::CurrentIfDebug());
        // Uninitialized enum length
        let map = HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base);
        if (*this).may_have_elements_
            && JSObject::elements(object.op_arrow().op_arrow().op_arrow())
                .base
                .base
                .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_fixed_array().base.base.base)
            && JSObject::elements(object.op_arrow().op_arrow().op_arrow()).base.base.op_ne_1_usize(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_slow_element_dictionary().base.base.base,
            )
        {
            // Assume that there are elements.
            return MaybeHandle_FixedArray::new();
        }
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        if number_of_own_descriptors == 0 {
            Map::SetEnumLength(map.op_arrow(), 0);
            return MaybeHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory));
        }
        // We have no elements but possibly enumerable property keys, hence we can
        // directly initialize the enum cache.
        MaybeHandle_FixedArray::new_FixedArray(GetFastEnumPropertyKeys((*this).isolate_, object, is_from_enum_cache))
    }

    pub unsafe fn GetKeysSlow(this: *mut Self, keys_conversion: GetKeysConversion) -> MaybeHandle_FixedArray {
        let mut accumulator = KeyAccumulator::new((*this).isolate_, (*this).mode_, (*this).filter_);
        KeyAccumulator::set_is_for_in(&raw mut accumulator, (*this).is_for_in_);
        KeyAccumulator::set_skip_indices(&raw mut accumulator, (*this).skip_indices_);
        KeyAccumulator::set_last_non_empty_prototype(&raw mut accumulator, (*this).last_non_empty_prototype_);
        KeyAccumulator::set_may_have_elements(&raw mut accumulator, (*this).may_have_elements_);
        KeyAccumulator::set_first_prototype_map(&raw mut accumulator, (*this).first_prototype_map_);
        KeyAccumulator::set_try_prototype_info_cache(&raw mut accumulator, (*this).try_prototype_info_cache_);
        if KeyAccumulator::CollectKeys(&raw mut accumulator, (*this).receiver_, (*this).receiver_).IsEmpty() {
            return MaybeHandle_FixedArray::new();
        }
        MaybeHandle_FixedArray::new_FixedArray(KeyAccumulator::GetKeys(&raw mut accumulator, keys_conversion))
    }

    pub unsafe fn GetKeysWithPrototypeInfoCache(
        this: *mut Self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle_FixedArray {
        let mut own_keys = Handle_FixedArray::new();
        let mut own_keys_is_from_enum_cache: bool = false;
        if (*this).may_have_elements_ {
            let mut maybe_own_keys = MaybeHandle_FixedArray::new();
            if Map::is_dictionary_map(
                HeapObject::map((*this).receiver_.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow(),
            ) {
                maybe_own_keys = GetOwnKeysWithElements_0(
                    (*this).isolate_,
                    Cast_JSObject_JSReceiver_DirectHandle((*this).receiver_, SourceLocation::CurrentIfDebug()),
                    keys_conversion,
                    (*this).skip_indices_,
                    &raw mut own_keys_is_from_enum_cache,
                );
            } else {
                maybe_own_keys = GetOwnKeysWithElements_1(
                    (*this).isolate_,
                    Cast_JSObject_JSReceiver_DirectHandle((*this).receiver_, SourceLocation::CurrentIfDebug()),
                    keys_conversion,
                    (*this).skip_indices_,
                    &raw mut own_keys_is_from_enum_cache,
                );
            }
            if !maybe_own_keys.To_FixedArray(&raw mut own_keys) {
                return MaybeHandle_FixedArray::new_NullMaybeType(kNullMaybe);
            }
        } else {
            own_keys = KeyAccumulator::GetOwnEnumPropertyKeys(
                (*this).isolate_,
                Cast_JSObject_JSReceiver_DirectHandle((*this).receiver_, SourceLocation::CurrentIfDebug()),
                &raw mut own_keys_is_from_enum_cache,
            );
        }
        let mut prototype_chain_keys = Handle_FixedArray::new();
        if (*this).has_prototype_info_cache_ {
            prototype_chain_keys = handle_FixedArray(
                Cast_FixedArray_7e3f(
                    PrototypeInfo::prototype_chain_enum_cache(
                        Cast_PrototypeInfo_7e68(
                            Map::prototype_info((*this).first_prototype_map_.op_arrow().op_arrow().op_arrow()),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
        } else {
            let mut accumulator = KeyAccumulator::new((*this).isolate_, (*this).mode_, (*this).filter_);
            KeyAccumulator::set_is_for_in(&raw mut accumulator, (*this).is_for_in_);
            KeyAccumulator::set_skip_indices(&raw mut accumulator, (*this).skip_indices_);
            KeyAccumulator::set_last_non_empty_prototype(&raw mut accumulator, (*this).last_non_empty_prototype_);
            KeyAccumulator::set_may_have_elements(&raw mut accumulator, (*this).may_have_elements_);
            KeyAccumulator::set_receiver(&raw mut accumulator, (*this).receiver_);
            KeyAccumulator::set_first_prototype_map(&raw mut accumulator, (*this).first_prototype_map_);
            KeyAccumulator::set_try_prototype_info_cache(&raw mut accumulator, (*this).try_prototype_info_cache_);
            if KeyAccumulator::CollectKeys(&raw mut accumulator, (*this).first_prototype_, (*this).first_prototype_)
                .IsEmpty()
            {
                return MaybeHandle_FixedArray::new();
            }
            prototype_chain_keys = KeyAccumulator::GetKeys(&raw mut accumulator, keys_conversion);
        }
        let result = CombineKeys(
            (*this).isolate_,
            own_keys,
            prototype_chain_keys,
            (*this).receiver_,
            (*this).may_have_elements_,
        );
        *is_from_enum_cache = own_keys_is_from_enum_cache && own_keys.base.is_identical_to(result.base);
        MaybeHandle_FixedArray::new_FixedArray(result)
    }

    pub unsafe fn MayHaveElements(this: *mut Self, receiver: Tagged_JSReceiver) -> bool {
        if !IsJSObject_Tagged_HeapObject(receiver.base) {
            if IsWasmObject_Tagged_HeapObject(receiver.base) {
                return false;
            }
            return true;
        }
        let object = Cast_JSObject_JSReceiver_Tagged(receiver, SourceLocation::CurrentIfDebug());
        if JSObject::HasEnumerableElements(object.op_arrow()) {
            return true;
        }
        if JSObject::HasIndexedInterceptor(object.op_arrow()) {
            return true;
        }
        false
    }

    pub unsafe fn TryPrototypeInfoCache(this: *mut Self, receiver: DirectHandle_JSReceiver) -> bool {
        if (*this).may_have_elements_ && !(*this).only_own_has_simple_elements_ {
            return false;
        }
        if IsWasmObject_Tagged_HeapObject(receiver.op_deref().base) {
            return false;
        }
        let object = Cast_JSObject_JSReceiver_DirectHandle(receiver, SourceLocation::CurrentIfDebug());
        if !JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            return false;
        }
        if JSObject::HasNamedInterceptor(object.op_arrow().op_arrow().op_arrow()) {
            return false;
        }
        if IsAccessCheckNeeded_Tagged_HeapObject(object.op_deref().base)
            && !Isolate::MayAccess(
                (*this).isolate_,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context((*this).isolate_)),
                object,
            )
        {
            return false;
        }
        let prototype =
            Map::prototype(HeapObject::map(receiver.op_arrow().op_arrow().op_arrow() as *const HeapObject).op_arrow())
                .base;
        if prototype.is_null() {
            return false;
        }
        let maybe_proto_map = HeapObject::map(prototype.op_arrow());
        if !Map::is_prototype_map(maybe_proto_map.op_arrow()) {
            return false;
        }
        let mut prototype_info = Tagged_PrototypeInfo::new();
        if !Map::TryGetPrototypeInfo(maybe_proto_map.op_arrow(), &raw mut prototype_info) {
            return false;
        }
        (*this).first_prototype_ = direct_handle_JSReceiver(
            Cast_JSReceiver_HeapObject_Tagged(prototype, SourceLocation::CurrentIfDebug()),
            (*this).isolate_,
        );
        (*this).first_prototype_map_ = direct_handle_Map(maybe_proto_map, (*this).isolate_);
        (*this).has_prototype_info_cache_ = Map::IsPrototypeValidityCellValid(maybe_proto_map.op_arrow())
            && IsFixedArray(PrototypeInfo::prototype_chain_enum_cache(prototype_info.op_arrow()).base);
        true
    }
}

impl KeyAccumulator {
    pub unsafe fn FilterForEnumerableProperties(
        this: *mut Self,
        args: *mut PropertyCallbackArguments,
        interceptor: DirectHandle_InterceptorInfo,
        result: DirectHandle_JSArray,
        type_: KeyAccumulator_IndexedOrNamed,
    ) -> ExceptionStatus {
        let accessor = JSObject::GetElementsAccessor(result.op_arrow().op_arrow().op_arrow() as *const JSObject);
        let length: usize = ((**(accessor as *const *const ElementsAccessor_vtable)).GetCapacity)(
            accessor,
            rt::same_bytes(Tagged_JSObject::new_JSArray(result.op_deref())),
            rt::same_bytes(JSObject::elements(result.op_arrow().op_arrow().op_arrow() as *const JSObject)),
        );
        let mut range_1 = InternalIndex_Range::new(length);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                if !((**(accessor as *const *const ElementsAccessor_vtable)).HasEntry)(
                    accessor,
                    (*this).isolate_,
                    rt::same_bytes(Tagged_JSObject::new_JSArray(result.op_deref())),
                    rt::same_bytes(entry),
                ) {
                    break 'next;
                }
                // Query callbacks are not expected to have side effects.
                let element =
                    DirectHandle_Object::new_Object(((**(accessor as *const *const ElementsAccessor_vtable)).Get)(
                        accessor,
                        (*this).isolate_,
                        rt::same_bytes(DirectHandle_JSObject::new_JSArray_DirectHandle_JSArray(result)),
                        rt::same_bytes(entry),
                    ));
                let mut attributes = DirectHandle_Object::new();
                if type_ as i32 == Self::kIndexed as i32 {
                    let mut number: u32 = 0;
                    rt::check!(
                        Object::ToUint32(element.op_deref(), &raw mut number),
                        V8_Fatal,
                        c"Object::ToUint32(*element, &number)"
                    );
                    attributes =
                        PropertyCallbackArguments::CallIndexedQuery(args, (*this).isolate_, interceptor, number);
                } else {
                    rt::check!(IsName(element.op_deref()), V8_Fatal, c"IsName(*element)");
                    attributes = PropertyCallbackArguments::CallNamedQuery(
                        args,
                        (*this).isolate_,
                        interceptor,
                        Cast_Name_Object_DirectHandle(element, SourceLocation::CurrentIfDebug()),
                    );
                }
                let isolate__ = (*this).isolate_;
                if Isolate::has_exception(isolate__) {
                    return exception_status::kException;
                }
                if !attributes.is_null() {
                    let mut value: i32 = 0;
                    rt::check!(
                        Object::ToInt32(attributes.op_deref(), &raw mut value),
                        V8_Fatal,
                        c"Object::ToInt32(*attributes, &value)"
                    );
                    if (value & DONT_ENUM as i32) == 0 {
                        let status_enum_result = Self::AddKey_DirectHandle_Object(this, element, DO_NOT_CONVERT);
                        if op_lnot(status_enum_result) {
                            return status_enum_result;
                        }
                    }
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        exception_status::kSuccess
    }

    // Returns |true| on success, |nothing| on exception.
    pub unsafe fn CollectInterceptorKeysInternal(
        this: *mut Self,
        object: DirectHandle_JSObject,
        interceptor: DirectHandle_InterceptorInfo,
        type_: KeyAccumulator_IndexedOrNamed,
    ) -> Maybe_bool {
        rt::large!(args, PropertyCallbackArguments);
        PropertyCallbackArguments::ctor(args, (*this).isolate_, GetHolderForApi(object.op_deref()));
        let _args = rt::guard(args);
        if !InterceptorInfo::has_enumerator(interceptor.op_arrow().op_arrow().op_arrow()) {
            return Just_bool_148(true);
        }
        let mut result = DirectHandle_JSArray::new();
        let mut maybe_result = DirectHandle_JSObjectOrUndefined::new();
        if type_ as i32 == Self::kIndexed as i32 {
            maybe_result = PropertyCallbackArguments::CallIndexedEnumerator(args, (*this).isolate_, interceptor);
        } else {
            maybe_result = PropertyCallbackArguments::CallNamedEnumerator(args, (*this).isolate_, interceptor);
        }
        let isolate__ = (*this).isolate_;
        if Isolate::has_exception(isolate__) {
            return Nothing_bool();
        }
        if IsUndefined_Tagged_HeapObject(maybe_result.op_deref().base) {
            return Just_bool_148(true);
        }
        result = Cast_JSArray_e928(maybe_result, SourceLocation::CurrentIfDebug());
        // Request was successfully intercepted, so accept potential side effects
        // happened up to this point.
        if ((*this).filter_ as i32 & ONLY_ENUMERABLE as i32) != 0
            && InterceptorInfo::has_query(interceptor.op_arrow().op_arrow().op_arrow())
        {
            // Create a new handle for the result object, since we are going to reuse
            // |args| object where |result| handle is currently located.
            result = direct_handle_JSArray(result.op_deref(), (*this).isolate_);
            if op_lnot(Self::FilterForEnumerableProperties(this, args, interceptor, result, type_)) {
                return Nothing_bool();
            }
        } else if op_lnot(Self::AddKeys(
            this,
            result,
            if type_ as i32 == Self::kIndexed as i32 { CONVERT_TO_ARRAY_INDEX } else { DO_NOT_CONVERT },
        )) {
            return Nothing_bool();
        }
        Just_bool_148(true)
    }

    pub unsafe fn CollectInterceptorKeys(
        this: *mut Self,
        object: DirectHandle_JSObject,
        type_: KeyAccumulator_IndexedOrNamed,
    ) -> Maybe_bool {
        if type_ as i32 == Self::kIndexed as i32 {
            if !JSObject::HasIndexedInterceptor(object.op_arrow().op_arrow().op_arrow()) {
                return Just_bool_148(true);
            }
        } else if !JSObject::HasNamedInterceptor(object.op_arrow().op_arrow().op_arrow()) {
            return Just_bool_148(true);
        }
        let interceptor = DirectHandle_InterceptorInfo::new_Tagged_InterceptorInfo(
            if type_ as i32 == Self::kIndexed as i32 {
                JSObject::GetIndexedInterceptor(object.op_arrow().op_arrow().op_arrow())
            } else {
                JSObject::GetNamedInterceptor(object.op_arrow().op_arrow().op_arrow())
            },
            (*this).isolate_,
        );
        Self::CollectInterceptorKeysInternal(this, object, interceptor, type_)
    }

    pub unsafe fn CollectOwnElementIndices(this: *mut Self, object: DirectHandle_JSObject) -> Maybe_bool {
        if ((*this).filter_ as i32 & SKIP_STRINGS as i32) != 0 || (*this).skip_indices_ {
            return Just_bool_148(true);
        }
        let accessor = JSObject::GetElementsAccessor(object.op_arrow().op_arrow().op_arrow());
        if op_lnot(ElementsAccessor::CollectElementIndices(accessor, object, this)) {
            return Nothing_bool();
        }
        Self::CollectInterceptorKeys(this, object, Self::kIndexed)
    }
}

pub unsafe fn CollectOwnPropertyNamesInternal_0(
    object: DirectHandle_JSObject,
    keys: *mut KeyAccumulator,
    descs: DirectHandle_DescriptorArray,
    start_index: i32,
    limit: i32,
) -> optional_i32 {
    let mut allow_gc = AllowGarbageCollection::new();
    let mut first_skipped: i32 = -1;
    let filter = KeyAccumulator::filter(keys);
    let mode = KeyAccumulator::mode(keys);
    let mut range_1 = InternalIndex_Range::new_usize(start_index as usize, limit as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut is_shadowing_key: bool = false;
            let details = DescriptorArray::GetDetails(descs.op_arrow().op_arrow().op_arrow(), i);
            if (details.attributes() as i32 & filter as i32) != 0 {
                if mode == key_collection_mode::kIncludePrototypes {
                    is_shadowing_key = true;
                } else {
                    break 'next;
                }
            }
            let key = DescriptorArray::GetKey(descs.op_arrow().op_arrow().op_arrow(), i);
            if false == IsSymbol_Tagged_HeapObject(key.base) {
                if first_skipped == -1 {
                    first_skipped = i.as_int();
                }
                break 'next;
            }
            if Object::FilterKey(Tagged_Object::new_TaggedImpl_1_usize(key.base.base), KeyAccumulator::filter(keys)) {
                break 'next;
            }
            if is_shadowing_key {
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::AddShadowingKey_Tagged_Object(
                    keys,
                    Tagged_Object::new_TaggedImpl_1_usize(key.base.base),
                    &raw mut allow_gc,
                );
            } else if KeyAccumulator::AddKey(keys, Tagged_Object::new_TaggedImpl_1_usize(key.base.base), DO_NOT_CONVERT)
                != exception_status::kSuccess
            {
                return optional_i32::__Cr_new_c1160();
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(first_skipped)
}

pub unsafe fn CollectOwnPropertyNamesInternal_1(
    object: DirectHandle_JSObject,
    keys: *mut KeyAccumulator,
    descs: DirectHandle_DescriptorArray,
    start_index: i32,
    limit: i32,
) -> optional_i32 {
    let mut allow_gc = AllowGarbageCollection::new();
    let mut first_skipped: i32 = -1;
    let filter = KeyAccumulator::filter(keys);
    let mode = KeyAccumulator::mode(keys);
    let mut range_1 = InternalIndex_Range::new_usize(start_index as usize, limit as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut is_shadowing_key: bool = false;
            let details = DescriptorArray::GetDetails(descs.op_arrow().op_arrow().op_arrow(), i);
            if (details.attributes() as i32 & filter as i32) != 0 {
                if mode == key_collection_mode::kIncludePrototypes {
                    is_shadowing_key = true;
                } else {
                    break 'next;
                }
            }
            let key = DescriptorArray::GetKey(descs.op_arrow().op_arrow().op_arrow(), i);
            if true == IsSymbol_Tagged_HeapObject(key.base) {
                if first_skipped == -1 {
                    first_skipped = i.as_int();
                }
                break 'next;
            }
            if Object::FilterKey(Tagged_Object::new_TaggedImpl_1_usize(key.base.base), KeyAccumulator::filter(keys)) {
                break 'next;
            }
            if is_shadowing_key {
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::AddShadowingKey_Tagged_Object(
                    keys,
                    Tagged_Object::new_TaggedImpl_1_usize(key.base.base),
                    &raw mut allow_gc,
                );
            } else if KeyAccumulator::AddKey(keys, Tagged_Object::new_TaggedImpl_1_usize(key.base.base), DO_NOT_CONVERT)
                != exception_status::kSuccess
            {
                return optional_i32::__Cr_new_c1160();
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    optional_i32::__Cr_new_i32_0_i32_ref_389_cba67(first_skipped)
}

// Logic shared between different specializations of CopyEnumKeysTo.
pub unsafe fn CommonCopyEnumKeysTo_GlobalDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle_GlobalDictionary,
    storage: DirectHandle_FixedArray,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) {
    let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*storage.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let mut properties: u32 = 0;
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut allow_gc = AllowGarbageCollection::new();
    let mut range_1 =
        HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    'outer: while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable_GlobalDictionary_a754::ToKey_ReadOnlyRoots(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            let mut is_shadowing_key: bool = false;
            if IsSymbol(key) {
                break 'next;
            }
            let details = Dictionary_GlobalDictionary_84a6::DetailsAt(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                i,
            );
            if details.IsDontEnum() {
                if mode == key_collection_mode::kIncludePrototypes {
                    is_shadowing_key = true;
                } else {
                    break 'next;
                }
            }
            if is_shadowing_key {
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::AddShadowingKey_Tagged_Object(accumulator, key, &raw mut allow_gc);
                break 'next;
            } else if Dictionary_GlobalDictionary_84a6::kIsOrderedDictionaryType {
                TaggedArrayBase_FixedArray_Object::set(
                    storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    properties,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug()).base.base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            } else {
                // If the dictionary does not store elements in enumeration order,
                // we need to sort it afterwards in CopyEnumKeysTo. To enable this we
                // need to store indices at this point, rather than the values at the
                // given indices.
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    properties,
                    Smi::FromInt(i.as_int()),
                );
            }
            properties = properties.wrapping_add(1);
            if mode == key_collection_mode::kOwnOnly && properties == length {
                break 'outer;
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    let _cmp = CmpEQImpl_u32_u32(length, properties);
    rt::check!(_cmp, V8_Fatal, c"length == properties");
}

pub unsafe fn CommonCopyEnumKeysTo_NameDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle_NameDictionary,
    storage: DirectHandle_FixedArray,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) {
    let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*storage.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let mut properties: u32 = 0;
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut allow_gc = AllowGarbageCollection::new();
    let mut range_1 =
        HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    'outer: while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable_NameDictionary_bcd9::ToKey_ReadOnlyRoots(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            let mut is_shadowing_key: bool = false;
            if IsSymbol(key) {
                break 'next;
            }
            let details = Dictionary_NameDictionary_67b6::DetailsAt(
                &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
                i,
            );
            if details.IsDontEnum() {
                if mode == key_collection_mode::kIncludePrototypes {
                    is_shadowing_key = true;
                } else {
                    break 'next;
                }
            }
            if is_shadowing_key {
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::AddShadowingKey_Tagged_Object(accumulator, key, &raw mut allow_gc);
                break 'next;
            } else if Dictionary_NameDictionary_67b6::kIsOrderedDictionaryType {
                TaggedArrayBase_FixedArray_Object::set(
                    storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    properties,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug()).base.base,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
            } else {
                // If the dictionary does not store elements in enumeration order,
                // we need to sort it afterwards in CopyEnumKeysTo. To enable this we
                // need to store indices at this point, rather than the values at the
                // given indices.
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    storage.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    properties,
                    Smi::FromInt(i.as_int()),
                );
            }
            properties = properties.wrapping_add(1);
            if mode == key_collection_mode::kOwnOnly && properties == length {
                break 'outer;
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    let _cmp = CmpEQImpl_u32_u32(length, properties);
    rt::check!(_cmp, V8_Fatal, c"length == properties");
}

// Copies enumerable keys to preallocated fixed array.
// Does not throw for uninitialized exports in module namespace objects, so
// this has to be checked separately.
pub unsafe fn CopyEnumKeysTo_GlobalDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle_GlobalDictionary,
    storage: DirectHandle_FixedArray,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) {
    CommonCopyEnumKeysTo_GlobalDictionary(isolate, dictionary, storage, mode, accumulator);
    let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*storage.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let raw_dictionary: Tagged_GlobalDictionary = dictionary.op_deref();
    let raw_storage: Tagged_FixedArray = storage.op_deref();
    let cmp = EnumIndexComparator_GlobalDictionary::new(raw_dictionary);
    // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
    // store operations that are safe for concurrent marking.
    let start = AtomicSlot::new_CompressedObjectSlot(TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
        storage.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
    ));
    sort_AtomicSlot_9ce9(start, start.base.op_add(length), cmp);
    for i in 0..length {
        let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            raw_storage.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        )) as usize);
        TaggedArrayBase_FixedArray_Object::set(
            raw_storage.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            Tagged_Object::new_TaggedImpl_1_usize(GlobalDictionary::NameAt(raw_dictionary.op_arrow(), index).base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

pub unsafe fn CopyEnumKeysTo_NameDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle_NameDictionary,
    storage: DirectHandle_FixedArray,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) {
    CommonCopyEnumKeysTo_NameDictionary(isolate, dictionary, storage, mode, accumulator);
    let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
        &raw const (*storage.op_arrow().op_arrow().op_arrow()).base.base,
    ));
    let raw_dictionary: Tagged_NameDictionary = dictionary.op_deref();
    let raw_storage: Tagged_FixedArray = storage.op_deref();
    let cmp = EnumIndexComparator_NameDictionary::new(raw_dictionary);
    // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
    // store operations that are safe for concurrent marking.
    let start = AtomicSlot::new_CompressedObjectSlot(TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
        storage.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
    ));
    sort_AtomicSlot_bd54(start, start.base.op_add(length), cmp);
    for i in 0..length {
        let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            raw_storage.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        )) as usize);
        TaggedArrayBase_FixedArray_Object::set(
            raw_storage.op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            i,
            Tagged_Object::new_TaggedImpl_1_usize(NameDictionary::NameAt(raw_dictionary.op_arrow(), index).base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

pub unsafe fn GetOwnEnumPropertyDictionaryKeys_GlobalDictionary(
    isolate: *mut Isolate,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
    object: DirectHandle_JSObject,
    raw_dictionary: Tagged_GlobalDictionary,
) -> Handle_FixedArray {
    let dictionary = DirectHandle_GlobalDictionary::new_Tagged_GlobalDictionary(raw_dictionary, isolate);
    if HashTableBase::NumberOfElements(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base)
        == 0
    {
        return FactoryBase_Factory::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase_Factory);
    }
    let length = Dictionary_GlobalDictionary_84a6::NumberOfEnumerableProperties(
        &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
    );
    let storage = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    CopyEnumKeysTo_GlobalDictionary(
        isolate,
        dictionary,
        DirectHandle_FixedArray::new_FixedArray(storage),
        mode,
        accumulator,
    );
    storage
}

pub unsafe fn GetOwnEnumPropertyDictionaryKeys_NameDictionary(
    isolate: *mut Isolate,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
    object: DirectHandle_JSObject,
    raw_dictionary: Tagged_NameDictionary,
) -> Handle_FixedArray {
    let dictionary = DirectHandle_NameDictionary::new_Tagged_NameDictionary(raw_dictionary, isolate);
    if HashTableBase::NumberOfElements(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base)
        == 0
    {
        return FactoryBase_Factory::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase_Factory);
    }
    let length = Dictionary_NameDictionary_67b6::NumberOfEnumerableProperties(
        &raw mut (*dictionary.op_arrow().op_arrow().op_arrow()).base.base,
    );
    let storage = FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        length as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    CopyEnumKeysTo_NameDictionary(
        isolate,
        dictionary,
        DirectHandle_FixedArray::new_FixedArray(storage),
        mode,
        accumulator,
    );
    storage
}

// Collect the keys from |dictionary| into |keys|, in ascending chronological
// order of property creation.
pub unsafe fn CollectKeysFromDictionary_GlobalDictionary(
    dictionary: DirectHandle_GlobalDictionary,
    keys: *mut KeyAccumulator,
) -> ExceptionStatus {
    let isolate = KeyAccumulator::isolate(keys);
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    // TODO(jkummerow): Consider using a std::unique_ptr<InternalIndex[]> instead.
    let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        HashTableBase::NumberOfElements(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base),
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let mut array_size: i32 = 0;
    let filter = KeyAccumulator::filter(keys);
    let mut range_1 =
        HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            let raw_dictionary: Tagged_GlobalDictionary = dictionary.op_deref();
            if !HashTable_GlobalDictionary_a754::ToKey_ReadOnlyRoots(
                &raw mut (*raw_dictionary.op_arrow()).base.base.base,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if Object::FilterKey(key, filter) {
                break 'next;
            }
            let details =
                Dictionary_GlobalDictionary_84a6::DetailsAt(&raw mut (*raw_dictionary.op_arrow()).base.base, i);
            if (details.attributes() as i32 & filter as i32) != 0 {
                let mut gc = AllowGarbageCollection::new();
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::AddShadowingKey_Tagged_Object(keys, key, &raw mut gc);
                break 'next;
            }
            // TODO(emrich): consider storing keys instead of indices into the array
            // in case of ordered dictionary type.
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                array_size as u32,
                Smi::FromInt(i.as_int()),
            );
            array_size = array_size.wrapping_add(1);
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    if !Dictionary_GlobalDictionary_84a6::kIsOrderedDictionaryType {
        let cmp = EnumIndexComparator_GlobalDictionary::new(dictionary.op_deref());
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start = AtomicSlot::new_CompressedObjectSlot(TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
            array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
        ));
        sort_AtomicSlot_9ce9(start, start.base.op_add(array_size as u32), cmp);
    }
    let mut has_seen_symbol: bool = false;
    for i in 0..array_size {
        let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i as u32,
        )) as usize);
        let mut key = Tagged_Object::new_TaggedImpl_1_usize(
            GlobalDictionary::NameAt(dictionary.op_arrow().op_arrow().op_arrow(), index).base.base,
        );
        if IsSymbol(key) {
            has_seen_symbol = true;
            continue;
        }
        let status = KeyAccumulator::AddKey(keys, key, DO_NOT_CONVERT);
        if op_lnot(status) {
            return status;
        }
    }
    if has_seen_symbol {
        for i in 0..array_size {
            let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i as u32,
            )) as usize);
            let mut key = Tagged_Object::new_TaggedImpl_1_usize(
                GlobalDictionary::NameAt(dictionary.op_arrow().op_arrow().op_arrow(), index).base.base,
            );
            if !IsSymbol(key) {
                continue;
            }
            let status = KeyAccumulator::AddKey(keys, key, DO_NOT_CONVERT);
            if op_lnot(status) {
                return status;
            }
        }
    }
    exception_status::kSuccess
}

pub unsafe fn CollectKeysFromDictionary_NameDictionary(
    dictionary: DirectHandle_NameDictionary,
    keys: *mut KeyAccumulator,
) -> ExceptionStatus {
    let isolate = KeyAccumulator::isolate(keys);
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    // TODO(jkummerow): Consider using a std::unique_ptr<InternalIndex[]> instead.
    let array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        HashTableBase::NumberOfElements(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base),
        allocation_type::kYoung,
        AllocationHint::new(),
    ));
    let mut array_size: i32 = 0;
    let filter = KeyAccumulator::filter(keys);
    let mut range_1 =
        HashTableBase::IterateEntries(&raw const (*dictionary.op_arrow().op_arrow().op_arrow()).base.base.base.base);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            let raw_dictionary: Tagged_NameDictionary = dictionary.op_deref();
            if !HashTable_NameDictionary_bcd9::ToKey_ReadOnlyRoots(
                &raw mut (*raw_dictionary.op_arrow()).base.base.base,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if Object::FilterKey(key, filter) {
                break 'next;
            }
            let details = Dictionary_NameDictionary_67b6::DetailsAt(&raw mut (*raw_dictionary.op_arrow()).base.base, i);
            if (details.attributes() as i32 & filter as i32) != 0 {
                let mut gc = AllowGarbageCollection::new();
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::AddShadowingKey_Tagged_Object(keys, key, &raw mut gc);
                break 'next;
            }
            // TODO(emrich): consider storing keys instead of indices into the array
            // in case of ordered dictionary type.
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                array.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                array_size as u32,
                Smi::FromInt(i.as_int()),
            );
            array_size = array_size.wrapping_add(1);
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    if !Dictionary_NameDictionary_67b6::kIsOrderedDictionaryType {
        let cmp = EnumIndexComparator_NameDictionary::new(dictionary.op_deref());
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start = AtomicSlot::new_CompressedObjectSlot(TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
            array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
        ));
        sort_AtomicSlot_bd54(start, start.base.op_add(array_size as u32), cmp);
    }
    let mut has_seen_symbol: bool = false;
    for i in 0..array_size {
        let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i as u32,
        )) as usize);
        let mut key = Tagged_Object::new_TaggedImpl_1_usize(
            NameDictionary::NameAt(dictionary.op_arrow().op_arrow().op_arrow(), index).base.base,
        );
        if IsSymbol(key) {
            has_seen_symbol = true;
            continue;
        }
        let status = KeyAccumulator::AddKey(keys, key, DO_NOT_CONVERT);
        if op_lnot(status) {
            return status;
        }
    }
    if has_seen_symbol {
        for i in 0..array_size {
            let index = InternalIndex::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
                array.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i as u32,
            )) as usize);
            let mut key = Tagged_Object::new_TaggedImpl_1_usize(
                NameDictionary::NameAt(dictionary.op_arrow().op_arrow().op_arrow(), index).base.base,
            );
            if !IsSymbol(key) {
                continue;
            }
            let status = KeyAccumulator::AddKey(keys, key, DO_NOT_CONVERT);
            if op_lnot(status) {
                return status;
            }
        }
    }
    exception_status::kSuccess
}

impl KeyAccumulator {
    pub unsafe fn CollectOwnPropertyNames(this: *mut Self, object: DirectHandle_JSObject) -> Maybe_bool {
        if (*this).filter_ as i32 == ENUMERABLE_STRINGS as i32 {
            let mut enum_keys = DirectHandle_FixedArray::new();
            let mut is_from_enum_cache: bool = false;
            if JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
                enum_keys = DirectHandle_FixedArray::new_FixedArray(Self::GetOwnEnumPropertyKeys(
                    (*this).isolate_,
                    object,
                    &raw mut is_from_enum_cache,
                ));
                // If the number of properties equals the length of enumerable properties
                // we do not have to filter out non-enumerable ones
                let map = HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base);
                let nof_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
                if *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*enum_keys.op_arrow().op_arrow().op_arrow()).base.base,
                )) != nof_descriptors as u32
                {
                    if Map::prototype(map.op_arrow())
                        .base
                        .base
                        .op_ne_1_usize(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).null_value().base.base.base)
                    {
                        let mut allow_gc = AllowGarbageCollection::new();
                        let descs = DirectHandle_DescriptorArray::new(
                            Map::instance_descriptors(map.op_arrow()),
                            (*this).isolate_,
                        );
                        let mut range_1 = InternalIndex_Range::new(nof_descriptors as usize);
                        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                        let end_1 = InternalIndex_Range::end(&raw mut range_1);
                        while begin_1.op_ne(end_1) {
                            'next: {
                                let i = InternalIndex::op_deref(&raw mut begin_1);
                                let details = DescriptorArray::GetDetails(descs.op_arrow().op_arrow().op_arrow(), i);
                                if !details.IsDontEnum() {
                                    break 'next;
                                }
                                Self::AddShadowingKey_Tagged_Object(
                                    this,
                                    Tagged_Object::new_TaggedImpl_1_usize(
                                        DescriptorArray::GetKey(descs.op_arrow().op_arrow().op_arrow(), i).base.base,
                                    ),
                                    &raw mut allow_gc,
                                );
                            }
                            InternalIndex::op_inc(&raw mut begin_1);
                        }
                    }
                }
            } else if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
                enum_keys = DirectHandle_FixedArray::new_FixedArray(GetOwnEnumPropertyDictionaryKeys_GlobalDictionary(
                    (*this).isolate_,
                    (*this).mode_,
                    this,
                    object,
                    JSGlobalObject::global_dictionary(
                        Cast_JSGlobalObject_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug())
                            .op_arrow(),
                        kAcquireLoad,
                    ),
                ));
            } else {
                enum_keys = DirectHandle_FixedArray::new_FixedArray(GetOwnEnumPropertyDictionaryKeys_NameDictionary(
                    (*this).isolate_,
                    (*this).mode_,
                    this,
                    object,
                    JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                ));
            }
            if IsJSModuleNamespace_Tagged_HeapObject(object.op_deref().base) {
                // Simulate [[GetOwnProperty]] for establishing enumerability, which
                // throws for uninitialized exports.
                let enum_keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*enum_keys.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                for i in 0..enum_keys_len {
                    let key = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                        Cast_String__Object_Tagged(
                            TaggedArrayBase_FixedArray_Object::get(
                                enum_keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    );
                    if JSModuleNamespace::GetExport(
                        Cast_d94a(object, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
                        Self::isolate(this),
                        key,
                    )
                    .is_null()
                    {
                        return Nothing_bool();
                    }
                }
            }
            if op_lnot(Self::AddKeys_DirectHandle_FixedArray(this, enum_keys, DO_NOT_CONVERT)) {
                return Nothing_bool();
            }
        } else if JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            let limit = Map::NumberOfOwnDescriptors(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            );
            let descs = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(
                    HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                ),
                (*this).isolate_,
            );
            // First collect the strings,
            let mut first_symbol = CollectOwnPropertyNamesInternal_1(object, this, descs, 0, limit);
            if !first_symbol.__Cr_to_bool_const_7d003() {
                return Nothing_bool();
            }
            if *optional_i32::value(&raw mut first_symbol) != -1 {
                if !CollectOwnPropertyNamesInternal_0(
                    object,
                    this,
                    descs,
                    *optional_i32::value(&raw mut first_symbol),
                    limit,
                )
                .__Cr_to_bool_const_7d003()
                {
                    return Nothing_bool();
                }
            }
        } else if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
            if op_lnot(CollectKeysFromDictionary_GlobalDictionary(
                direct_handle_GlobalDictionary(
                    JSGlobalObject::global_dictionary(
                        Cast_JSGlobalObject_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug())
                            .op_arrow(),
                        kAcquireLoad,
                    ),
                    (*this).isolate_,
                ),
                this,
            )) {
                return Nothing_bool();
            }
        } else if op_lnot(CollectKeysFromDictionary_NameDictionary(
            direct_handle_NameDictionary(
                JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                (*this).isolate_,
            ),
            this,
        )) {
            return Nothing_bool();
        }
        // Add the property keys from the interceptor.
        Self::CollectInterceptorKeys(this, object, Self::kNamed)
    }

    pub unsafe fn CollectPrivateNames(this: *mut Self, object: DirectHandle_JSObject) -> ExceptionStatus {
        if JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            let limit = Map::NumberOfOwnDescriptors(
                HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            );
            let descs = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(
                    HeapObject::map(&raw const (*object.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
                ),
                (*this).isolate_,
            );
            CollectOwnPropertyNamesInternal_0(object, this, descs, 0, limit);
        } else if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
            let status_enum_result = CollectKeysFromDictionary_GlobalDictionary(
                direct_handle_GlobalDictionary(
                    JSGlobalObject::global_dictionary(
                        Cast_JSGlobalObject_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug())
                            .op_arrow(),
                        kAcquireLoad,
                    ),
                    (*this).isolate_,
                ),
                this,
            );
            if op_lnot(status_enum_result) {
                return status_enum_result;
            }
        } else {
            let status_enum_result = CollectKeysFromDictionary_NameDictionary(
                direct_handle_NameDictionary(
                    JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                    (*this).isolate_,
                ),
                this,
            );
            if op_lnot(status_enum_result) {
                return status_enum_result;
            }
        }
        exception_status::kSuccess
    }

    pub unsafe fn CollectAccessCheckInterceptorKeys(
        this: *mut Self,
        access_check_info: DirectHandle_AccessCheckInfo,
        object: DirectHandle_JSObject,
    ) -> Maybe_bool {
        if !(*this).skip_indices_ {
            if Self::CollectInterceptorKeysInternal(
                this,
                object,
                direct_handle_InterceptorInfo(
                    Cast_InterceptorInfo_39bd(
                        AccessCheckInfo::indexed_interceptor(access_check_info.op_arrow().op_arrow().op_arrow()),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                ),
                Self::kIndexed,
            )
            .IsEmpty()
            {
                return Nothing_bool();
            }
        }
        if Self::CollectInterceptorKeysInternal(
            this,
            object,
            direct_handle_InterceptorInfo(
                Cast_InterceptorInfo_39bd(
                    AccessCheckInfo::named_interceptor(access_check_info.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            ),
            Self::kNamed,
        )
        .IsEmpty()
        {
            return Nothing_bool();
        }
        Just_bool_148(true)
    }

    // Returns |true| on success, |false| if prototype walking should be stopped,
    // |nothing| if an exception was thrown.
    pub unsafe fn CollectOwnKeys(this: *mut Self, object: DirectHandle_JSObject) -> Maybe_bool {
        // Check access rights if required.
        if IsAccessCheckNeeded_Tagged_HeapObject(object.op_deref().base)
            && !Isolate::MayAccess(
                (*this).isolate_,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context((*this).isolate_)),
                object,
            )
        {
            // The cross-origin spec says that [[Enumerate]] shall return an empty
            // iterator when it doesn't have access...
            if (*this).mode_ == key_collection_mode::kIncludePrototypes {
                return Just_bool_148(false);
            }
            let mut access_check_info = DirectHandle_AccessCheckInfo::new();
            let maybe_info = AccessCheckInfo::Get((*this).isolate_, object);
            if !maybe_info.base.is_null() {
                access_check_info = direct_handle_AccessCheckInfo_Tagged_AccessCheckInfo(maybe_info, (*this).isolate_);
            }
            // We always have both kinds of interceptors or none.
            if !access_check_info.is_null()
                && AccessCheckInfo::named_interceptor(access_check_info.op_arrow().op_arrow().op_arrow())
                    .base
                    .base
                    .op_ne_1_usize(Tagged_Object::new().base)
            {
                if Self::CollectAccessCheckInterceptorKeys(this, access_check_info, object).IsEmpty() {
                    return Nothing_bool();
                }
            }
            return Just_bool_148(false);
        }
        if ((*this).filter_ as i32 & PRIVATE_NAMES_ONLY as i32) != 0 {
            if op_lnot(Self::CollectPrivateNames(this, object)) {
                return Nothing_bool();
            }
            return Just_bool_148(true);
        }
        if IsJSDeferredModuleNamespace_Tagged_HeapObject(object.op_deref().base) {
            let ns = Cast_21d6(object, SourceLocation::CurrentIfDebug());
            if Module::status(
                JSModuleNamespace::module(ns.op_arrow().op_arrow().op_arrow() as *const JSModuleNamespace).op_arrow(),
            ) != Module::kEvaluated
            {
                JSDeferredModuleNamespace::EvaluateModuleSync((*this).isolate_, ns);
                let isolate__ = (*this).isolate_;
                if Isolate::has_exception(isolate__) {
                    return Maybe_bool::new_NullMaybeType(kNullMaybe);
                }
            }
        }
        if (*this).may_have_elements_ {
            if Self::CollectOwnElementIndices(this, object).IsEmpty() {
                return Nothing_bool();
            }
        }
        if Self::CollectOwnPropertyNames(this, object).IsEmpty() {
            return Nothing_bool();
        }
        Just_bool_148(true)
    }

    // static
    pub unsafe fn GetOwnEnumPropertyKeys(
        isolate: *mut Isolate,
        object: DirectHandle_JSObject,
        is_from_enum_cache: *mut bool,
    ) -> Handle_FixedArray {
        if JSReceiver::HasFastProperties(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver) {
            GetFastEnumPropertyKeys(isolate, object, is_from_enum_cache)
        } else if IsJSGlobalObject_Tagged_HeapObject(object.op_deref().base) {
            GetOwnEnumPropertyDictionaryKeys_GlobalDictionary(
                isolate,
                key_collection_mode::kOwnOnly,
                std::ptr::null_mut::<Self>(),
                object,
                JSGlobalObject::global_dictionary(
                    Cast_JSGlobalObject_JSObject_Tagged(object.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
                    kAcquireLoad,
                ),
            )
        } else {
            GetOwnEnumPropertyDictionaryKeys_NameDictionary(
                isolate,
                key_collection_mode::kOwnOnly,
                std::ptr::null_mut::<Self>(),
                object,
                JSReceiver::property_dictionary(object.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameComparator {
    pub isolate_: *mut Isolate,
}

impl NameComparator {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate_: isolate } }

    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: DirectHandle_Name, key2: DirectHandle_Name) -> bool {
        Name::Equals_Isolate_ptr(self.isolate_, key1, key2)
    }
}

impl KeyAccumulator {
    // https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-ownpropertykeys
    // Returns |true| on success, |nothing| in case of exception.
    pub unsafe fn CollectOwnJSProxyKeys(
        this: *mut Self,
        receiver: DirectHandle_JSReceiver,
        proxy: DirectHandle_JSProxy,
    ) -> Maybe_bool {
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return Nothing_bool();
        }
        if (*this).filter_ as i32 == PRIVATE_NAMES_ONLY as i32 {
            if op_lnot(CollectKeysFromDictionary_NameDictionary(
                direct_handle_NameDictionary(
                    JSReceiver::property_dictionary(proxy.op_arrow().op_arrow().op_arrow() as *const JSReceiver),
                    (*this).isolate_,
                ),
                this,
            )) {
                return Nothing_bool();
            }
            return Just_bool_148(true);
        }
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(JSProxy::handler(proxy.op_arrow().op_arrow().op_arrow()).base.base),
            (*this).isolate_,
        );
        // 2. If handler is null, throw a TypeError exception.
        // 3. Assert: Type(handler) is Object.
        if JSProxy::IsRevoked(proxy.op_arrow().op_arrow().op_arrow()) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_Handle_InternalizedString(
                        Isolate::factory((*this).isolate_),
                        message_template::kProxyRevoked,
                        FactoryBase_Factory::ownKeys_string(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory
                        ),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Nothing_bool();
        }
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = DirectHandle_JSReceiver::new_Tagged_JSReceiver(
            Cast_JSReceiver_JSPrototype_Tagged(
                JSProxy::target(proxy.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        // 5. Let trap be ? GetMethod(handler, "ownKeys").
        let mut trap = DirectHandle_Object::new();
        if !Object::GetMethod(
            (*this).isolate_,
            Cast_JSReceiver_Object_DirectHandle(handler, SourceLocation::CurrentIfDebug()),
            DirectHandle_Name::new_InternalizedString(FactoryBase_Factory::ownKeys_string(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory)),
        )
        .To_Object(&raw mut trap)
        {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        // 6. If trap is undefined, then
        if IsUndefined(trap.op_deref()) {
            // 6a. Return target.[[OwnPropertyKeys]]().
            return Self::CollectOwnJSProxyTargetKeys(this, proxy, target);
        }
        // 7. Let trapResultArray be Call(trap, handler, «target»).
        let mut trap_result_array = DirectHandle_Object::new();
        let mut args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(target)];
        if !Execution::Call(
            (*this).isolate_,
            trap,
            handler,
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_7ce69(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut trap_result_array)
        {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        // 8. Let trapResult be ? CreateListFromArrayLike(trapResultArray,
        //    «String, Symbol»).
        let mut trap_result = DirectHandle_FixedArray::new();
        if !Object::CreateListFromArrayLike((*this).isolate_, trap_result_array, element_types::kStringAndSymbol)
            .To_FixedArray(&raw mut trap_result)
        {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        // 9. If trapResult contains any duplicate entries, throw a TypeError
        // exception. Combine with step 18
        // 18. Let uncheckedResultKeys be a new List which is a copy of trapResult.
        let mut set_zone = rt::room!(Zone);
        Zone::ctor(&raw mut set_zone, Isolate::allocator((*this).isolate_), c"CollectOwnJSProxyKeys".as_ptr());
        let _set_zone = rt::guard(&raw mut set_zone);
        let kPresent: i32 = 1;
        let kGone: i32 = 0;
        let mut unchecked_result_keys = rt::room!(TemplateHashMapImpl_Handle_Name_i32_54ca);
        TemplateHashMapImpl_Handle_Name_i32_54ca::ctor(
            &raw mut unchecked_result_keys,
            TemplateHashMapImpl_Handle_Name_i32_54ca::kDefaultHashMapCapacity,
            NameComparator::new((*this).isolate_),
            ZoneAllocationPolicy::new_Zone_ptr(&raw mut set_zone),
        );
        let mut unchecked_result_keys_size: i32 = 0;
        let trap_result_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*trap_result.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..trap_result_len {
            let key = Handle_Name::new_Tagged_Name_Isolate_ptr(
                Cast_Name_Object_Tagged(
                    TaggedArrayBase_FixedArray_Object::get(
                        trap_result.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            let entry = TemplateHashMapImpl_Handle_Name_i32_54ca::LookupOrInsert(
                &raw mut unchecked_result_keys,
                &raw const key,
                Name::EnsureHash(key.op_arrow().op_arrow()),
            );
            if (*entry).value != kPresent {
                (*entry).value = kPresent;
                unchecked_result_keys_size = unchecked_result_keys_size.wrapping_add(1);
            } else {
                // found dupes, throw exception
                Isolate::Throw(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError(
                            Isolate::factory((*this).isolate_),
                            message_template::kProxyOwnKeysDuplicateEntries,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
        }
        // 10. Let extensibleTarget be ? IsExtensible(target).
        let maybe_extensible = JSReceiver::IsExtensible((*this).isolate_, target);
        if maybe_extensible.IsEmpty() {
            return Nothing_bool();
        }
        let extensible_target = Maybe_bool::FromJust_const(&raw const maybe_extensible);
        // 11. Let targetKeys be ? target.[[OwnPropertyKeys]]().
        let mut target_keys = DirectHandle_FixedArray::new();
        if !JSReceiver::OwnPropertyKeys((*this).isolate_, target).To_FixedArray(&raw mut target_keys) {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        // 12, 13. (Assert)
        // 14. Let targetConfigurableKeys be an empty List.
        // To save memory, we're reusing target_keys and will modify it in-place.
        let target_configurable_keys = target_keys;
        // 15. Let targetNonconfigurableKeys be an empty List.
        let target_keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*target_keys.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let target_nonconfigurable_keys = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArray(
            Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            target_keys_len,
            allocation_type::kYoung,
            AllocationHint::new(),
        ));
        let mut nonconfigurable_keys_length: u32 = 0;
        // 16. Repeat, for each element key of targetKeys:
        for i in 0..target_keys_len {
            // 16a. Let desc be ? target.[[GetOwnProperty]](key).
            let mut desc = PropertyDescriptor::new();
            let found = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
                (*this).isolate_,
                target,
                direct_handle_Object(
                    TaggedArrayBase_FixedArray_Object::get(
                        target_keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    (*this).isolate_,
                ),
                &raw mut desc,
            );
            if found.IsEmpty() {
                return Nothing_bool();
            }
            // 16b. If desc is not undefined and desc.[[Configurable]] is false, then
            if Maybe_bool::FromJust_const(&raw const found) && !PropertyDescriptor::configurable(&raw const desc) {
                // 16b i. Append key as an element of targetNonconfigurableKeys.
                TaggedArrayBase_FixedArray_Object::set(
                    target_nonconfigurable_keys.op_arrow().op_arrow().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    nonconfigurable_keys_length,
                    TaggedArrayBase_FixedArray_Object::get(
                        target_keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                        i,
                    ),
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                nonconfigurable_keys_length = nonconfigurable_keys_length.wrapping_add(1);
                // The key was moved, null it out in the original list.
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    target_keys.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                    i,
                    Smi::zero(),
                );
            }
        }
        // 17. If extensibleTarget is true and targetNonconfigurableKeys is empty,
        //     then:
        if extensible_target && nonconfigurable_keys_length == 0 {
            // 17a. Return trapResult.
            return Self::AddKeysFromJSProxy(this, proxy, trap_result);
        }
        // 18. (Done in step 9)
        // 19. Repeat, for each key that is an element of targetNonconfigurableKeys:
        for i in 0..nonconfigurable_keys_length {
            let raw_key = TaggedArrayBase_FixedArray_Object::get(
                target_nonconfigurable_keys.op_arrow().op_arrow().op_arrow()
                    as *const TaggedArrayBase_FixedArray_Object,
                i,
            );
            let key = Handle_Name::new_Tagged_Name_Isolate_ptr(
                Cast_Name_Object_Tagged(raw_key, SourceLocation::CurrentIfDebug()),
                (*this).isolate_,
            );
            // 19a. If key is not an element of uncheckedResultKeys, throw a
            //      TypeError exception.
            let found = TemplateHashMapImpl_Handle_Name_i32_54ca::Lookup(
                &raw const unchecked_result_keys,
                &raw const key,
                Name::hash(key.op_arrow().op_arrow()),
            );
            if found.is_null() || (*found).value == kGone {
                Isolate::Throw(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_Name(
                            Isolate::factory((*this).isolate_),
                            message_template::kProxyOwnKeysMissing,
                            key,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
            // 19b. Remove key from uncheckedResultKeys.
            (*found).value = kGone;
            unchecked_result_keys_size = unchecked_result_keys_size.wrapping_sub(1);
        }
        // 20. If extensibleTarget is true, return trapResult.
        if extensible_target {
            return Self::AddKeysFromJSProxy(this, proxy, trap_result);
        }
        // 21. Repeat, for each key that is an element of targetConfigurableKeys:
        let target_configurable_keys_len = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*target_configurable_keys.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        for i in 0..target_configurable_keys_len {
            let raw_key = TaggedArrayBase_FixedArray_Object::get(
                target_configurable_keys.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                i,
            );
            if IsSmi_Tagged_Object(raw_key) {
                continue;
            }
            let key = Handle_Name::new_Tagged_Name_Isolate_ptr(
                Cast_Name_Object_Tagged(raw_key, SourceLocation::CurrentIfDebug()),
                (*this).isolate_,
            );
            // 21a. If key is not an element of uncheckedResultKeys, throw a
            //      TypeError exception.
            let found = TemplateHashMapImpl_Handle_Name_i32_54ca::Lookup(
                &raw const unchecked_result_keys,
                &raw const key,
                Name::hash(key.op_arrow().op_arrow()),
            );
            if found.is_null() || (*found).value == kGone {
                Isolate::Throw(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewTypeError_Handle_Name(
                            Isolate::factory((*this).isolate_),
                            message_template::kProxyOwnKeysMissing,
                            key,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Nothing_bool();
            }
            // 21b. Remove key from uncheckedResultKeys.
            (*found).value = kGone;
            unchecked_result_keys_size = unchecked_result_keys_size.wrapping_sub(1);
        }
        // 22. If uncheckedResultKeys is not empty, throw a TypeError exception.
        if unchecked_result_keys_size != 0 {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError(
                        Isolate::factory((*this).isolate_),
                        message_template::kProxyOwnKeysNonExtensible,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Nothing_bool();
        }
        // 23. Return trapResult.
        Self::AddKeysFromJSProxy(this, proxy, trap_result)
    }

    pub unsafe fn CollectOwnJSProxyTargetKeys(
        this: *mut Self,
        proxy: DirectHandle_JSProxy,
        target: DirectHandle_JSReceiver,
    ) -> Maybe_bool {
        // TODO(cbruni): avoid creating another KeyAccumulator
        let mut keys = DirectHandle_FixedArray::new();
        if !Self::GetKeys_Isolate_ptr(
            (*this).isolate_,
            target,
            key_collection_mode::kOwnOnly,
            ALL_PROPERTIES,
            get_keys_conversion::kConvertToString,
            (*this).is_for_in_,
            (*this).skip_indices_,
        )
        .To_FixedArray_DirectHandle_FixedArray_ptr(&raw mut keys)
        {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        let result = Self::AddKeysFromJSProxy(this, proxy, keys);
        result
    }
}

pub type AddKeyConversion = u32;
pub const DO_NOT_CONVERT: AddKeyConversion = 0;
pub const CONVERT_TO_ARRAY_INDEX: AddKeyConversion = 1;

pub type GetKeysConversion = i32;
pub mod get_keys_conversion {
    pub const kKeepNumbers: i32 = 1;
    pub const kConvertToString: i32 = 0;
    pub const kNoNumbers: i32 = 2;
}

pub type KeyCollectionMode = i32;
pub mod key_collection_mode {
    pub const kOwnOnly: i32 = 0;
    pub const kIncludePrototypes: i32 = 1;
}

// This is a helper class for JSReceiver::GetKeys which collects and sorts keys.
// GetKeys needs to sort keys per prototype level, first showing the integer
// indices from elements then the strings from the properties. However, this
// does not apply to proxies which are in full control of how the keys are
// sorted.
//
// For performance reasons the KeyAccumulator internally separates integer keys
// in |elements_| into sorted lists per prototype level. String keys are
// collected in |string_properties_|, a single OrderedHashSet (similar for
// Symbols in |symbol_properties_|. To separate the keys per level later when
// assembling the final list, |levelLengths_| keeps track of the number of
// String and Symbol keys per level.
//
// Only unique keys are kept by the KeyAccumulator, strings are stored in a
// HashSet for inexpensive lookups. Integer keys are kept in sorted lists which
// are more compact and allow for reasonably fast includes check.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyAccumulator {
    pub isolate_: *mut Isolate,
    pub keys_: Handle_OrderedHashSet,
    pub first_prototype_map_: DirectHandle_Map,
    pub receiver_: DirectHandle_JSReceiver,
    pub last_non_empty_prototype_: DirectHandle_JSReceiver,
    pub shadowing_keys_: Handle_ObjectHashSet,
    pub mode_: KeyCollectionMode,
    pub filter_: PropertyFilter,
    pub is_for_in_: bool,
    pub skip_indices_: bool,
    // For all the keys on the first receiver adding a shadowing key we can skip
    // the shadow check.
    pub skip_shadow_check_: bool,
    pub may_have_elements_: bool,
    pub try_prototype_info_cache_: bool,
}

impl KeyAccumulator {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mode: KeyCollectionMode, filter: PropertyFilter) -> Self {
        Self {
            isolate_: isolate,
            keys_: Handle_OrderedHashSet::new(),
            first_prototype_map_: DirectHandle_Map::new(),
            receiver_: DirectHandle_JSReceiver::new(),
            last_non_empty_prototype_: DirectHandle_JSReceiver::new(),
            shadowing_keys_: Handle_ObjectHashSet::new(),
            mode_: mode,
            filter_: filter,
            is_for_in_: false,
            skip_indices_: false,
            skip_shadow_check_: true,
            may_have_elements_: true,
            try_prototype_info_cache_: false,
        }
    }

    // Jump to the next level, pushing the current |levelLength_| to
    // |levelLengths_| and adding a new list to |elements_|.
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    // Filter keys based on their property descriptors.
    #[inline]
    pub unsafe fn filter(this: *mut Self) -> PropertyFilter { (*this).filter_ }

    // The collection mode defines whether we collect the keys from the prototype
    // chain or only look at the receiver.
    #[inline]
    pub unsafe fn mode(this: *mut Self) -> KeyCollectionMode { (*this).mode_ }

    #[inline]
    pub unsafe fn set_skip_indices(this: *mut Self, value: bool) { (*this).skip_indices_ = value; }
}

pub type KeyAccumulator_IndexedOrNamed = u32;
impl KeyAccumulator {
    pub const kIndexed: KeyAccumulator_IndexedOrNamed = 0;
    pub const kNamed: KeyAccumulator_IndexedOrNamed = 1;

    // In case of for-in loops we have to treat JSProxy keys differently and
    // deduplicate them. Additionally we convert JSProxy keys back to array
    // indices.
    #[inline]
    pub unsafe fn set_is_for_in(this: *mut Self, value: bool) { (*this).is_for_in_ = value; }

    #[inline]
    pub unsafe fn set_first_prototype_map(this: *mut Self, value: DirectHandle_Map) {
        (*this).first_prototype_map_ = value;
    }

    #[inline]
    pub unsafe fn set_try_prototype_info_cache(this: *mut Self, value: bool) {
        (*this).try_prototype_info_cache_ = value;
    }

    #[inline]
    pub unsafe fn set_receiver(this: *mut Self, object: DirectHandle_JSReceiver) { (*this).receiver_ = object; }

    // The last_non_empty_prototype is used to limit the prototypes for which
    // we have to keep track of non-enumerable keys that can shadow keys
    // repeated on the prototype chain.
    #[inline]
    pub unsafe fn set_last_non_empty_prototype(this: *mut Self, object: DirectHandle_JSReceiver) {
        (*this).last_non_empty_prototype_ = object;
    }

    #[inline]
    pub unsafe fn set_may_have_elements(this: *mut Self, value: bool) { (*this).may_have_elements_ = value; }
}

// The FastKeyAccumulator handles the cases where there are no elements on the
// prototype chain and forwards the complex/slow cases to the normal
// KeyAccumulator. This significantly speeds up the cases where the OWN_ONLY
// case where we do not have to walk the prototype chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastKeyAccumulator {
    pub isolate_: *mut Isolate,
    pub receiver_: DirectHandle_JSReceiver,
    pub first_prototype_map_: DirectHandle_Map,
    pub first_prototype_: DirectHandle_JSReceiver,
    pub last_non_empty_prototype_: DirectHandle_JSReceiver,
    pub mode_: KeyCollectionMode,
    pub filter_: PropertyFilter,
    pub is_for_in_: bool,
    pub skip_indices_: bool,
    pub has_initialized_and_usable_enum_cache_: bool,
    pub has_empty_prototype_: bool,
    pub may_have_elements_: bool,
    pub has_prototype_info_cache_: bool,
    pub try_prototype_info_cache_: bool,
    pub only_own_has_simple_elements_: bool,
}

impl FastKeyAccumulator {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        mode: KeyCollectionMode,
        filter: PropertyFilter,
        is_for_in: bool,
        skip_indices: bool,
    ) {
        (*this).isolate_ = isolate;
        (*this).receiver_ = receiver;
        (*this).first_prototype_map_ = DirectHandle_Map::new();
        (*this).first_prototype_ = DirectHandle_JSReceiver::new();
        (*this).last_non_empty_prototype_ = DirectHandle_JSReceiver::new();
        (*this).mode_ = mode;
        (*this).filter_ = filter;
        (*this).is_for_in_ = is_for_in;
        (*this).skip_indices_ = skip_indices;
        (*this).has_initialized_and_usable_enum_cache_ = false;
        (*this).has_empty_prototype_ = false;
        (*this).may_have_elements_ = true;
        (*this).has_prototype_info_cache_ = false;
        (*this).try_prototype_info_cache_ = false;
        (*this).only_own_has_simple_elements_ = false;
        Self::Prepare(this);
    }

    #[inline]
    pub unsafe fn has_initialized_and_usable_enum_cache(this: *mut Self) -> bool {
        (*this).has_initialized_and_usable_enum_cache_
    }

    #[inline]
    pub unsafe fn has_empty_prototype(this: *mut Self) -> bool { (*this).has_empty_prototype_ }

    #[inline]
    pub unsafe fn may_have_elements(this: *mut Self) -> bool { (*this).may_have_elements_ }
}
