// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/keys.cc, src/objects/keys.h

use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_148_b0ff5, v8_Nothing_135_9b137};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::{sort_AtomicSlot_9ce9, sort_AtomicSlot_bd54};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::hashmap::{TemplateHashMapImpl_Handle_Name_i32_54ca, kDefaultHashMapCapacity};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_VectorOf_T_256_260ef;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, AllocationType, ExceptionStatus, USE_DEFAULT_MINIMUM_CAPACITY, allocation_type, exception_status,
    kAcquireLoad, kStartAtPrototype, kStartAtReceiver, op_lnot,
};
use crate::src::common::message_template::message_template;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, StackLimitCheck};
use crate::src::execution::messages::MessageLocation;
use crate::src::execution::stack_guard::stack_guard_interrupt_level;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSObjectOrUndefined, Handle, direct_handle_Object,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::api_callbacks::{AccessCheckInfo, GetHolderForApi, InterceptorInfo};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_7b03b,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_T_SourceLocation_520_d4b93, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    Dictionary, EnumIndexComparator, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
    kIsOrderedDictionaryType,
};
use crate::src::objects::elements::{ElementsAccessor, ElementsAccessor_vtable};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    HashTable, HashTableBase, ObjectHashSet, ObjectHashSetShape, internal_kMaxCapacity_f9eeb,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, IsFixedArray, IsJSDeferredModuleNamespace_Tagged_HeapObject, IsJSGlobalObject_Tagged_HeapObject,
    IsJSModuleNamespace_Tagged_HeapObject, IsJSObject_Tagged_HeapObject, IsJSProxy_Tagged_HeapObject, IsName, IsString,
    IsSymbol, IsSymbol_Tagged_HeapObject, IsWasmObject_Tagged_HeapObject,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    IsAccessCheckNeeded_Tagged_HeapObject, IsCustomElementsReceiverMap, Object, UPDATE_WRITE_BARRIER, element_types,
};
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject};
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ALL_PROPERTIES, DONT_ENUM, ENUMERABLE_STRINGS, ONLY_ENUMERABLE, PRIVATE_NAMES_ONLY, PropertyFilter, SKIP_STRINGS,
    kInvalidEnumCacheSentinel, property_location,
};
use crate::src::objects::prototype::{PrototypeIterator, PrototypeIterator_WhereToEnd};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::union::{
    Union_Smi_4234, Union_Smi_FixedArray_Undefined, Union_Smi_InterceptorInfo_Undefined, internal_Union_e13b5,
};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

pub unsafe fn AddKey(
    key: Tagged_Object,
    combined_keys: DirectHandle<FixedArray>,
    descs: DirectHandle<DescriptorArray>,
    nof_descriptors: i32,
    target: i32,
) -> i32 {
    let mut range_1 = InternalIndex_Range::new(nof_descriptors as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        let i = InternalIndex::op_deref(&raw mut begin_1);
        if DescriptorArray::GetKey(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i)
            .base
            .base
            .op_eq::<1>(key.base)
        {
            return 0;
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
        combined_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        target as u32,
        key,
        kDefaultMode,
    );
    1
}

pub unsafe fn CombineKeys(
    isolate: *mut Isolate,
    own_keys: Handle<FixedArray>,
    prototype_chain_keys: Handle<FixedArray>,
    receiver: DirectHandle<JSReceiver>,
    may_have_elements: bool,
) -> Handle<FixedArray> {
    let prototype_chain_keys_length =
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            prototype_chain_keys.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
    if prototype_chain_keys_length == 0 {
        return own_keys;
    }
    let map = HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
    let nof_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
    if nof_descriptors == 0 && !may_have_elements {
        return prototype_chain_keys;
    }
    let descs = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
        Map::instance_descriptors(map.op_arrow()),
        isolate,
    );
    let own_keys_length: u32 = if own_keys.base.is_null() {
        0
    } else {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            own_keys.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ))
    };
    let combined_keys = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        own_keys_length.wrapping_add(prototype_chain_keys_length),
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    if own_keys_length != 0 {
        <TaggedArrayBase<FixedArray, Object>>::CopyElements_Tagged_FixedArray(
            isolate,
            combined_keys.internal_op_deref_const_a21ff(),
            0,
            own_keys.internal_op_deref_const_a21ff(),
            0,
            own_keys_length,
            kDefaultMode,
        );
    }
    let mut target_keys_length = own_keys_length;
    for i in 0..prototype_chain_keys_length {
        target_keys_length = target_keys_length.wrapping_add(AddKey(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                prototype_chain_keys.internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(combined_keys),
            descs,
            nof_descriptors,
            target_keys_length as i32,
        ) as u32);
    }
    FixedArray::RightTrimOrEmpty_Handle(isolate, combined_keys, target_keys_length)
}

impl KeyAccumulator {
    pub unsafe fn GetKeys_Isolate_ptr(
        isolate: *mut Isolate,
        object: DirectHandle<JSReceiver>,
        mode: KeyCollectionMode,
        filter: PropertyFilter,
        keys_conversion: GetKeysConversion,
        is_for_in: bool,
        skip_indices: bool,
    ) -> MaybeHandle<FixedArray> {
        rt::local!(accumulator, FastKeyAccumulator);
        FastKeyAccumulator::ctor(accumulator, isolate, object, mode, filter, is_for_in, skip_indices);
        let mut is_from_enum_cache = false;
        let maybe_keys = FastKeyAccumulator::GetKeys(accumulator, keys_conversion, &raw mut is_from_enum_cache);
        let mut keys = Handle::<FixedArray>::new();
        if !maybe_keys.internal_To_T_const_80_722a3(&raw mut keys) {
            return MaybeHandle::<FixedArray>::new_NullMaybeType(kNullMaybe);
        }
        if is_from_enum_cache {
            keys = Factory::CopyFixedArray(Isolate::factory(isolate), keys);
        }
        MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(keys)
    }

    pub unsafe fn GetKeys(this: *mut Self, convert: GetKeysConversion) -> Handle<FixedArray> {
        if (*this).keys_.base.is_null() {
            return FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
            );
        }
        let result = OrderedHashSet::ConvertToKeysArray(Self::isolate(this), Self::keys(this), convert);
        if (*this).try_prototype_info_cache_ && !(*this).first_prototype_map_.is_null() {
            let mut prototype_info = DirectHandle::<PrototypeInfo>::new();
            Map::GetOrCreatePrototypeChainValidityCell(
                (*this).first_prototype_map_,
                (*this).isolate_,
                &raw mut prototype_info,
            );
            PrototypeInfo::set_prototype_chain_enum_cache(
                prototype_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                internal_Tagged_351e1::<Union_Smi_FixedArray_Undefined, Tagged_Object>::internal_new_T_674_97d97::<
                    FixedArray,
                >(result.internal_op_deref_const_a21ff()),
                UPDATE_WRITE_BARRIER,
            );
        }
        result
    }

    pub unsafe fn keys(this: *mut Self) -> Handle<OrderedHashSet> {
        internal_Cast_T_SourceLocation_520_d4b93::<OrderedHashSet, OrderedHashSet>(
            (*this).keys_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn AddKey(this: *mut Self, key: Tagged_Object, convert: AddKeyConversion) -> ExceptionStatus {
        Self::AddKey_DirectHandle_Object(this, direct_handle_Object(key, (*this).isolate_), convert)
    }

    pub unsafe fn AddKey_DirectHandle_Object(
        this: *mut Self,
        mut key: DirectHandle<Object>,
        convert: AddKeyConversion,
    ) -> ExceptionStatus {
        if (*this).filter_ == PRIVATE_NAMES_ONLY {
            if !IsSymbol(key.internal_op_deref_const_1a7e3()) {
                return exception_status::kSuccess;
            }
            if !Symbol::is_any_private_name(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Symbol>(
                    key.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                return exception_status::kSuccess;
            }
        } else if IsSymbol(key.internal_op_deref_const_1a7e3()) {
            if ((*this).filter_ & crate::src::objects::property_details::SKIP_SYMBOLS) as i32 != 0 {
                return exception_status::kSuccess;
            }
            if Symbol::is_any_private(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Symbol>(
                    key.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ) {
                return exception_status::kSuccess;
            }
        } else if ((*this).filter_ & SKIP_STRINGS) as i32 != 0 {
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
        if convert == CONVERT_TO_ARRAY_INDEX
            && IsString(key.internal_op_deref_const_1a7e3())
            && String_::AsArrayIndex(
                internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(key, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                &raw mut index,
            )
        {
            key = DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
                FactoryBase::<Factory>::NewNumberFromUint::<0>(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                    index,
                ),
            );
        }
        let new_set_candidate = OrderedHashSet::Add_Handle(Self::isolate(this), Self::keys(this), key);
        let mut new_set = Handle::<OrderedHashSet>::new();
        if !new_set_candidate.internal_ToHandle_T_const_64_1503d(&raw mut new_set) {
            // Replace generic RangeError exception with a more descriptive one.
            Isolate::clear_exception((*this).isolate_);
            let isolate = (*this).isolate_;
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError(Isolate::factory(isolate), message_template::kTooManyProperties)
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return exception_status::kException;
        }
        if new_set
            .internal_op_deref_const_a21ff()
            .base
            .base
            .op_ne::<1>((*this).keys_.internal_op_deref_const_a21ff().base.base)
        {
            // The keys_ Set is converted directly to a FixedArray in GetKeys which can
            // be left-trimmer. Hence the previous Set should not keep a pointer to the
            // new one.
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                (*this).keys_.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                OrderedHashTable::<OrderedHashSet, 1>::NextTableIndex::<{ OrderedHashSet::kPrefixSize }>() as u32,
                Smi::zero(),
            );
            (*this).keys_ = new_set;
        }
        exception_status::kSuccess
    }

    pub unsafe fn AddKeys_DirectHandle_FixedArray(
        this: *mut Self,
        array: DirectHandle<FixedArray>,
        convert: AddKeyConversion,
    ) -> ExceptionStatus {
        let add_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..add_length {
            let current = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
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

    pub unsafe fn AddKeys(this: *mut Self, array: DirectHandle<JSArray>, convert: AddKeyConversion) -> ExceptionStatus {
        let accessor = JSObject::GetElementsAccessor(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
        );
        ((**(accessor as *const *const ElementsAccessor_vtable)).AddElementsToKeyAccumulator)(
            accessor,
            rt::same_bytes(DirectHandle::<JSObject>::new_T_669::<JSArray>(array)),
            this,
            convert,
        )
    }
}

pub unsafe fn FilterProxyKeys(
    accumulator: *mut KeyAccumulator,
    owner: DirectHandle<JSProxy>,
    keys: DirectHandle<FixedArray>,
    filter: PropertyFilter,
    skip_indices: bool,
) -> MaybeDirectHandle<FixedArray> {
    if filter == ALL_PROPERTIES {
        // Nothing to do.
        return MaybeDirectHandle::<FixedArray>::new_T_259::<FixedArray>(keys);
    }
    let isolate = KeyAccumulator::isolate(accumulator);
    let mut store_position: u32 = 0;
    let keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    for i in 0..keys_len {
        let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if Object::FilterKey(
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            filter,
        ) {
            // Skip this key.
            continue;
        }
        if skip_indices {
            let mut index: u32 = 0;
            if Name::AsArrayIndex(key.op_arrow().internal_op_arrow_const_e867b().op_arrow(), &raw mut index) {
                // Skip this key.
                continue;
            }
        }
        if (filter & ONLY_ENUMERABLE) as i32 != 0 {
            let mut desc = PropertyDescriptor::new();
            let found = JSProxy::GetOwnPropertyDescriptor(isolate, owner, key, &raw mut desc);
            if found.v8_IsEmpty_const_ccf13() {
                return MaybeDirectHandle::<FixedArray>::new();
            }
            if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
                continue;
            }
            if !PropertyDescriptor::enumerable(&raw const desc) {
                KeyAccumulator::AddShadowingKey(accumulator, DirectHandle::<Object>::new_T_669::<Name>(key));
                continue;
            }
        }
        // Keep this key.
        if store_position != i {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                store_position,
                Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
                kDefaultMode,
            );
        }
        store_position = store_position.wrapping_add(1);
    }
    MaybeDirectHandle::<FixedArray>::new_T_259::<FixedArray>(FixedArray::RightTrimOrEmpty_DirectHandle(
        isolate,
        keys,
        store_position,
    ))
}

impl KeyAccumulator {
    /// Returns "nothing" in case of exception, "true" on success.
    pub unsafe fn AddKeysFromJSProxy(
        this: *mut Self,
        proxy: DirectHandle<JSProxy>,
        mut keys: DirectHandle<FixedArray>,
    ) -> Maybe<bool> {
        // Postpone the enumerable check for for-in to the ForInFilter step.
        if !(*this).is_for_in_ {
            if !FilterProxyKeys(this, proxy, keys, (*this).filter_, (*this).skip_indices_)
                .internal_To_T_const_289_0bbc7(&raw mut keys)
            {
                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
            }
        }
        // https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-ownpropertykeys
        // As of 10.5.11.9 says, the keys collected from Proxy should not contain
        // any duplicates. And the order of the keys is preserved by the
        // OrderedHashTable.
        if op_lnot(Self::AddKeys_DirectHandle_FixedArray(this, keys, CONVERT_TO_ARRAY_INDEX)) {
            return v8_Nothing_135_9b137();
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn CollectKeys(
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        object: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // Proxies have no hidden prototype and we should not trigger the
        // [[GetPrototypeOf]] trap on the last iteration when using
        // AdvanceFollowingProxies.
        if (*this).mode_ == key_collection_mode::kOwnOnly
            && IsJSProxy_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
        {
            if Self::CollectOwnJSProxyKeys(
                this,
                receiver,
                internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSProxy>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
            .v8_IsEmpty_const_ccf13()
            {
                return v8_Nothing_135_9b137();
            }
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let end: PrototypeIterator_WhereToEnd = if (*this).mode_ == key_collection_mode::kOwnOnly {
            PrototypeIterator::END_AT_NON_HIDDEN
        } else {
            PrototypeIterator::END_AT_NULL
        };
        {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor_DirectHandle_JSReceiver(iter, (*this).isolate_, object, kStartAtReceiver, end);
            while !PrototypeIterator::IsAtEnd(iter) {
                // Start the shadow checks only after the first prototype has added
                // shadowing keys.
                if Self::HasShadowingKeys(this) {
                    (*this).skip_shadow_check_ = false;
                }
                let current = PrototypeIterator::GetCurrent_PrototypeIterator_ref::<JSReceiver>(iter);
                let mut result = v8_Just_T_148_b0ff5::<bool>(false); // Dummy initialization.
                if IsJSProxy_Tagged_HeapObject(current.internal_op_deref_const_6bcd5().base) {
                    result = Self::CollectOwnJSProxyKeys(
                        this,
                        receiver,
                        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSProxy>(
                            current,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                } else if IsWasmObject_Tagged_HeapObject(current.internal_op_deref_const_6bcd5().base) {
                    if (*this).mode_ == key_collection_mode::kIncludePrototypes {
                        // No keys to report, also no reason to stop iterating.
                        result = v8_Just_T_148_b0ff5::<bool>(true);
                    }
                } else {
                    result = Self::CollectOwnKeys(
                        this,
                        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                            current,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    );
                }
                if result.v8_IsEmpty_const_ccf13() {
                    return v8_Nothing_135_9b137();
                }
                if !Maybe::<bool>::v8_FromJust_const_fc48b(&raw const result) {
                    // |false| means "stop iterating".
                    break;
                }
                // Iterate through proxies but ignore access checks case on API objects for
                // OWN_ONLY keys handled in CollectOwnKeys.
                if !PrototypeIterator::AdvanceFollowingProxiesIgnoringAccessChecks(iter) {
                    return v8_Nothing_135_9b137();
                }
                if !(*this).last_non_empty_prototype_.is_null()
                    && (*this)
                        .last_non_empty_prototype_
                        .internal_op_deref_const_6bcd5()
                        .base
                        .base
                        .op_eq::<1>(current.internal_op_deref_const_6bcd5().base.base)
                {
                    break;
                }
            }
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn HasShadowingKeys(this: *mut Self) -> bool { !(*this).shadowing_keys_.base.is_null() }

    pub unsafe fn IsShadowed(this: *mut Self, key: DirectHandle<Object>) -> bool {
        if !Self::HasShadowingKeys(this) || (*this).skip_shadow_check_ {
            return false;
        }
        ObjectHashSet::Has((*this).shadowing_keys_.internal_op_arrow_const_e867b().op_arrow(), (*this).isolate_, key)
    }

    /// Shadowing keys are used to filter keys. This happens when non-enumerable
    /// keys appear again on the prototype chain.
    pub unsafe fn AddShadowingKey_Tagged_Object(
        this: *mut Self,
        key: Tagged_Object,
        allow_gc: *mut internal_PerThreadAssertScopeEmpty_a2f5d<true>,
    ) {
        if (*this).mode_ == key_collection_mode::kOwnOnly {
            return;
        }
        Self::AddShadowingKey(this, direct_handle_Object(key, (*this).isolate_));
    }

    pub unsafe fn AddShadowingKey(this: *mut Self, key: DirectHandle<Object>) {
        if (*this).mode_ == key_collection_mode::kOwnOnly {
            return;
        }
        if (*this).shadowing_keys_.base.is_null() {
            (*this).shadowing_keys_ =
                HashTable::<ObjectHashSet, ObjectHashSetShape>::New::<
                    { internal_kMaxCapacity_f9eeb },
                    { HashTable::<ObjectHashSet, ObjectHashSetShape>::internal_kEntrySize_12a2c },
                    { HashTable::<ObjectHashSet, ObjectHashSetShape>::internal_kElementsStartIndex_d7850 },
                >((*this).isolate_, 16, allocation_type::kYoung, USE_DEFAULT_MINIMUM_CAPACITY);
        }
        (*this).shadowing_keys_ = ObjectHashSet::Add(Self::isolate(this), (*this).shadowing_keys_, key);
    }
}

pub unsafe fn TrySettingEmptyEnumCache(object: internal_Tagged_c3d49<JSReceiver>) {
    let map = HeapObject::map(object.op_arrow() as *const HeapObject);
    if !Map::OnlyHasSimpleProperties(map.op_arrow()) {
        return;
    }
    if Map::NumberOfEnumerableProperties(map.op_arrow()) > 0 {
        return;
    }
    Map::SetEnumLength(map.op_arrow(), 0);
}

pub unsafe fn CheckAndInitializeEmptyEnumCache(object: internal_Tagged_c3d49<JSReceiver>) -> bool {
    if Map::EnumLength(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()) == kInvalidEnumCacheSentinel
    {
        TrySettingEmptyEnumCache(object);
    }
    if Map::EnumLength(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()) != 0 {
        return false;
    }
    !JSObject::HasEnumerableElements(
        internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(object, SourceLocation::CurrentIfDebug())
            .op_arrow(),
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
            (*this).receiver_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
        ));
        let mut last_prototype = <internal_Tagged_c3d49<JSReceiver>>::new();
        (*this).may_have_elements_ = Self::MayHaveElements(this, (*this).receiver_.internal_op_deref_const_6bcd5());
        {
            rt::local!(iter, PrototypeIterator);
            PrototypeIterator::ctor(
                iter,
                (*this).isolate_,
                (*this).receiver_.internal_op_deref_const_6bcd5(),
                kStartAtPrototype,
                PrototypeIterator::END_AT_NULL,
            );
            while !PrototypeIterator::IsAtEnd(iter) {
                'next: {
                    let current = PrototypeIterator::GetCurrent::<JSReceiver>(iter);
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
                PrototypeIterator::Advance(iter);
            }
        }
        // Check if we should try to create/use prototype info cache.
        (*this).try_prototype_info_cache_ = Self::TryPrototypeInfoCache(this, (*this).receiver_);
        if (*this).has_prototype_info_cache_ {
            return;
        }
        if (*this).has_empty_prototype_ {
            (*this).has_initialized_and_usable_enum_cache_ = Map::EnumLength(
                HeapObject::map(
                    (*this).receiver_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                )
                .op_arrow(),
            ) != kInvalidEnumCacheSentinel
                && !(*this).may_have_elements_;
        } else if !last_prototype.base.is_null() {
            (*this).last_non_empty_prototype_ =
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(last_prototype, (*this).isolate_);
        }
    }
}

pub unsafe fn ReduceFixedArrayTo(
    isolate: *mut Isolate,
    array: Handle<FixedArray>,
    length: u32,
    used_same_array: *mut bool,
) -> Handle<FixedArray> {
    let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        array.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    if array_len == length {
        *used_same_array = true;
        return array;
    }
    Factory::CopyFixedArrayUpTo(
        Isolate::factory(isolate),
        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(array),
        length,
        allocation_type::kYoung,
    )
}

/// Initializes and directly returns the enum cache. Users of this function
/// have to make sure to never directly leak the enum cache (check the value
/// of the out parameter is_from_enum_cache).
pub unsafe fn GetFastEnumPropertyKeys(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    is_from_enum_cache: *mut bool,
) -> Handle<FixedArray> {
    let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
        HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        isolate,
    );
    let keys = Handle::<FixedArray>::internal_new_T_Isolate_ptr_8d6f3(
        EnumCache::keys(
            DescriptorArray::enum_cache(
                Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            )
            .op_arrow(),
        ),
        isolate,
    );
    // Check if the {map} has a valid enum length, which implies that it
    // must have a valid enum cache as well.
    let mut enum_length = Map::EnumLength(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    if enum_length != kInvalidEnumCacheSentinel {
        StatsCounter::Increment(Counters::enum_cache_hits(Isolate::counters(isolate)), 1);
        return ReduceFixedArrayTo(isolate, keys, enum_length as u32, is_from_enum_cache);
    }
    // Determine the actual number of enumerable properties of the {map}.
    enum_length = Map::NumberOfEnumerableProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    // Check if there's already a shared enum cache on the {map}s
    // DescriptorArray with sufficient number of entries.
    if enum_length as u32
        <= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            keys.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ))
    {
        if Map::OnlyHasSimpleProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Map::SetEnumLength(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), enum_length);
        }
        StatsCounter::Increment(Counters::enum_cache_hits(Isolate::counters(isolate)), 1);
        return ReduceFixedArrayTo(isolate, keys, enum_length as u32, is_from_enum_cache);
    }
    *is_from_enum_cache = true;
    FastKeyAccumulator::InitializeFastPropertyEnumCache(isolate, map, enum_length, allocation_type::kOld)
}

pub unsafe fn GetOwnKeysWithElements_0(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    convert: GetKeysConversion,
    skip_indices: bool,
    is_from_enum_cache: *mut bool,
) -> MaybeHandle<FixedArray> {
    // TODO(cbruni): preallocate big enough array to also hold elements.
    let keys = KeyAccumulator::GetOwnEnumPropertyKeys(isolate, object, is_from_enum_cache);
    let result: MaybeHandle<FixedArray>;
    if skip_indices {
        result = MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(keys);
    } else {
        let accessor = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        result = ElementsAccessor::PrependElementIndices(
            accessor,
            isolate,
            object,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(keys),
            convert,
            ONLY_ENUMERABLE,
        );
        // PrependElementIndices always returns a new array.
        *is_from_enum_cache = false;
    }
    let mut result_array = Handle::<FixedArray>::new();
    if (*v8_flags.p()).trace_for_in_enumerate.to_bool()
        && result.internal_ToHandle_T_const_64_1503d(&raw mut result_array)
    {
        PrintF(
            c"| strings=%d symbols=0 elements=%u || prototypes>=1 ||\n".as_ptr(),
            rt::va!(
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    keys.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase
                )),
                (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    result_array.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase
                )))
                .wrapping_sub(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut FixedArrayBase::ulength(
                        keys.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase
                    )
                ))
            ),
        );
    }
    result
}

pub unsafe fn GetOwnKeysWithElements_1(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    convert: GetKeysConversion,
    skip_indices: bool,
    is_from_enum_cache: *mut bool,
) -> MaybeHandle<FixedArray> {
    let keys = GetFastEnumPropertyKeys(isolate, object, is_from_enum_cache);
    let result: MaybeHandle<FixedArray>;
    if skip_indices {
        result = MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(keys);
    } else {
        let accessor = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        result = ElementsAccessor::PrependElementIndices(
            accessor,
            isolate,
            object,
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(keys),
            convert,
            ONLY_ENUMERABLE,
        );
        // PrependElementIndices always returns a new array.
        *is_from_enum_cache = false;
    }
    let mut result_array = Handle::<FixedArray>::new();
    if (*v8_flags.p()).trace_for_in_enumerate.to_bool()
        && result.internal_ToHandle_T_const_64_1503d(&raw mut result_array)
    {
        PrintF(
            c"| strings=%d symbols=0 elements=%u || prototypes>=1 ||\n".as_ptr(),
            rt::va!(
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    keys.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase
                )),
                (*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    result_array.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase
                )))
                .wrapping_sub(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut FixedArrayBase::ulength(
                        keys.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase
                    )
                ))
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
    ) -> MaybeHandle<FixedArray> {
        // TODO(v8:9401): We should extend the fast path of KeyAccumulator::GetKeys to
        // also use fast path even when filter = SKIP_SYMBOLS. We used to pass wrong
        // filter to use fast path in cases where we tried to verify all properties
        // are enumerable. However these checks weren't correct and passing the wrong
        // filter led to wrong behaviour.
        if (*this).filter_ == ENUMERABLE_STRINGS {
            let mut keys = Handle::<FixedArray>::new();
            if Self::GetKeysFast(this, keys_conversion, is_from_enum_cache)
                .internal_ToHandle_T_const_64_1503d(&raw mut keys)
            {
                return MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(keys);
            }
            if Isolate::has_exception((*this).isolate_) {
                return MaybeHandle::<FixedArray>::new();
            }
        } else if (*this).filter_ == SKIP_STRINGS && !Self::MayHaveSymbols(this) {
            return MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        if (*this).try_prototype_info_cache_ {
            return Self::GetKeysWithPrototypeInfoCache(this, keys_conversion, is_from_enum_cache);
        }
        Self::GetKeysSlow(this, keys_conversion)
    }

    pub unsafe fn MayHaveSymbols(this: *mut Self) -> bool {
        let own_only = (*this).has_empty_prototype_ || (*this).mode_ == key_collection_mode::kOwnOnly;
        let map = HeapObject::map(
            (*this).receiver_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
        );
        if !own_only || IsCustomElementsReceiverMap(map) {
            return true;
        }
        // From this point on we are certain to only collect own keys.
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
            HeapObject::map(
                (*this).receiver_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .op_arrow(),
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
    ) -> MaybeHandle<FixedArray> {
        let own_only = (*this).has_empty_prototype_ || (*this).mode_ == key_collection_mode::kOwnOnly;
        let map = HeapObject::map(
            (*this).receiver_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
        );
        if !own_only || IsCustomElementsReceiverMap(map) {
            return MaybeHandle::<FixedArray>::new();
        }
        // From this point on we are certain to only collect own keys.
        let object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
            (*this).receiver_,
            SourceLocation::CurrentIfDebug(),
        );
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
            HeapObject::map(
                (*this).receiver_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )
            .op_arrow(),
        );
        if enum_length == kInvalidEnumCacheSentinel {
            let mut keys = Handle::<FixedArray>::new();
            // Try initializing the enum cache and return own properties.
            if Self::GetOwnKeysWithUninitializedEnumLength(this, is_from_enum_cache)
                .internal_ToHandle_T_const_64_1503d(&raw mut keys)
            {
                if (*v8_flags.p()).trace_for_in_enumerate.to_bool() {
                    PrintF(
                        c"| strings=%d symbols=0 elements=0 || prototypes>=1 ||\n".as_ptr(),
                        rt::va!(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                            &mut FixedArrayBase::ulength(
                                keys.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase
                            )
                        )),
                    );
                }
                (*this).has_initialized_and_usable_enum_cache_ = Map::EnumLength(
                    HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ) != kInvalidEnumCacheSentinel;
                return MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(keys);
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

    /// Initialize the enum cache for a map with all of the following:
    ///   - uninitialized enum length
    ///   - fast properties (i.e. !is_dictionary_map())
    ///   - has >0 enumerable own properties
    ///
    /// The number of enumerable properties is passed in as an optimization, for
    /// when the caller has already computed it.
    ///
    /// Returns the keys.
    pub unsafe fn InitializeFastPropertyEnumCache(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        enum_length: i32,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
            Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        // The enum cache should have been a hit if the number of enumerable
        // properties is fewer than what's already in the cache.
        StatsCounter::Increment(Counters::enum_cache_misses(Isolate::counters(isolate)), 1);
        // Create the keys array.
        let mut index: u32 = 0;
        let mut fields_only = true;
        let keys = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            enum_length as u32,
            allocation,
            AllocationHint::new(),
        );
        let mut range_1 = Map::IterateOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let details =
                    DescriptorArray::GetDetails(descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
                if details.IsDontEnum() {
                    break 'next;
                }
                let key = Tagged_Object::new_TaggedImpl_1_usize(
                    DescriptorArray::GetKey(descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i)
                        .base
                        .base,
                );
                if IsSymbol(key) {
                    break 'next;
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    keys.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index,
                    key,
                    kDefaultMode,
                );
                if details.location() != property_location::kField {
                    fields_only = false;
                }
                index = index.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Optionally also create the indices array.
        let mut indices = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        if fields_only {
            indices = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    enum_length as u32,
                    allocation,
                    AllocationHint::new(),
                ),
            );
            index = 0;
            let raw_map = map.internal_op_deref_const_6bcd5();
            let raw_indices = indices.internal_op_deref_const_6bcd5();
            let raw_descriptors = descriptors.internal_op_deref_const_6bcd5();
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
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                        raw_indices.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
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
            DirectHandle::<FixedArray>::internal_new_T_674_f08ef(keys),
            indices,
            allocation,
        );
        if Map::OnlyHasSimpleProperties(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Map::SetEnumLength(map.op_arrow().internal_op_arrow_const_e867b().op_arrow(), enum_length);
        }
        keys
    }

    pub unsafe fn GetOwnKeysWithUninitializedEnumLength(
        this: *mut Self,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
            (*this).receiver_,
            SourceLocation::CurrentIfDebug(),
        );
        // Uninitialized enum length
        let map = HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
        if (*this).may_have_elements_
            && JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .base
                .base
                .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_fixed_array().base.base.base)
            && JSObject::elements(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base.op_ne::<1>(
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).empty_slow_element_dictionary().base.base.base,
            )
        {
            // Assume that there are elements.
            return MaybeHandle::<FixedArray>::new();
        }
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        if number_of_own_descriptors == 0 {
            Map::SetEnumLength(map.op_arrow(), 0);
            return MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        // We have no elements but possibly enumerable property keys, hence we can
        // directly initialize the enum cache.
        MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(GetFastEnumPropertyKeys(
            (*this).isolate_,
            object,
            is_from_enum_cache,
        ))
    }

    pub unsafe fn GetKeysSlow(this: *mut Self, keys_conversion: GetKeysConversion) -> MaybeHandle<FixedArray> {
        let mut accumulator = KeyAccumulator::new((*this).isolate_, (*this).mode_, (*this).filter_);
        KeyAccumulator::set_is_for_in(&raw mut accumulator, (*this).is_for_in_);
        KeyAccumulator::set_skip_indices(&raw mut accumulator, (*this).skip_indices_);
        KeyAccumulator::set_last_non_empty_prototype(&raw mut accumulator, (*this).last_non_empty_prototype_);
        KeyAccumulator::set_may_have_elements(&raw mut accumulator, (*this).may_have_elements_);
        KeyAccumulator::set_first_prototype_map(&raw mut accumulator, (*this).first_prototype_map_);
        KeyAccumulator::set_try_prototype_info_cache(&raw mut accumulator, (*this).try_prototype_info_cache_);
        if KeyAccumulator::CollectKeys(&raw mut accumulator, (*this).receiver_, (*this).receiver_)
            .v8_IsEmpty_const_ccf13()
        {
            return MaybeHandle::<FixedArray>::new();
        }
        MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(KeyAccumulator::GetKeys(
            &raw mut accumulator,
            keys_conversion,
        ))
    }

    pub unsafe fn GetKeysWithPrototypeInfoCache(
        this: *mut Self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let mut own_keys = Handle::<FixedArray>::new();
        let mut own_keys_is_from_enum_cache = false;
        if (*this).may_have_elements_ {
            let maybe_own_keys: MaybeHandle<FixedArray> = if Map::is_dictionary_map(
                HeapObject::map(
                    (*this).receiver_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
                )
                .op_arrow(),
            ) {
                GetOwnKeysWithElements_0(
                    (*this).isolate_,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                        (*this).receiver_,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    keys_conversion,
                    (*this).skip_indices_,
                    &raw mut own_keys_is_from_enum_cache,
                )
            } else {
                GetOwnKeysWithElements_1(
                    (*this).isolate_,
                    internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                        (*this).receiver_,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    keys_conversion,
                    (*this).skip_indices_,
                    &raw mut own_keys_is_from_enum_cache,
                )
            };
            if !maybe_own_keys.internal_To_T_const_80_722a3(&raw mut own_keys) {
                return MaybeHandle::<FixedArray>::new_NullMaybeType(kNullMaybe);
            }
        } else {
            own_keys = KeyAccumulator::GetOwnEnumPropertyKeys(
                (*this).isolate_,
                internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
                    (*this).receiver_,
                    SourceLocation::CurrentIfDebug(),
                ),
                &raw mut own_keys_is_from_enum_cache,
            );
        }
        let prototype_chain_keys: Handle<FixedArray> = if (*this).has_prototype_info_cache_ {
            internal_handle_T_Isolate_ptr_72_3c72b::<FixedArray>(
                internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_FixedArray_Undefined, FixedArray>(
                    PrototypeInfo::prototype_chain_enum_cache(
                        internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_4234, PrototypeInfo>(
                            Map::prototype_info(
                                (*this).first_prototype_map_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            ),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            )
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
                .v8_IsEmpty_const_ccf13()
            {
                return MaybeHandle::<FixedArray>::new();
            }
            KeyAccumulator::GetKeys(&raw mut accumulator, keys_conversion)
        };
        let result = CombineKeys(
            (*this).isolate_,
            own_keys,
            prototype_chain_keys,
            (*this).receiver_,
            (*this).may_have_elements_,
        );
        *is_from_enum_cache = own_keys_is_from_enum_cache && own_keys.base.is_identical_to(result.base);
        MaybeHandle::<FixedArray>::new_T_39::<FixedArray>(result)
    }

    pub unsafe fn MayHaveElements(this: *mut Self, receiver: internal_Tagged_c3d49<JSReceiver>) -> bool {
        if !IsJSObject_Tagged_HeapObject(receiver.base) {
            if IsWasmObject_Tagged_HeapObject(receiver.base) {
                return false;
            }
            return true;
        }
        let object = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSObject>(
            receiver,
            SourceLocation::CurrentIfDebug(),
        );
        if JSObject::HasEnumerableElements(object.op_arrow()) {
            return true;
        }
        if JSObject::HasIndexedInterceptor(object.op_arrow()) {
            return true;
        }
        false
    }

    pub unsafe fn TryPrototypeInfoCache(this: *mut Self, receiver: DirectHandle<JSReceiver>) -> bool {
        if (*this).may_have_elements_ && !(*this).only_own_has_simple_elements_ {
            return false;
        }
        if IsWasmObject_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
            return false;
        }
        let object = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSObject>(
            receiver,
            SourceLocation::CurrentIfDebug(),
        );
        if !JSReceiver::HasFastProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ) {
            return false;
        }
        if JSObject::HasNamedInterceptor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        if IsAccessCheckNeeded_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
            && !Isolate::MayAccess(
                (*this).isolate_,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context((*this).isolate_)),
                object,
            )
        {
            return false;
        }
        let prototype = Map::prototype(
            HeapObject::map(receiver.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                .op_arrow(),
        )
        .base;
        if prototype.is_null() {
            return false;
        }
        let maybe_proto_map = HeapObject::map(prototype.op_arrow());
        if !Map::is_prototype_map(maybe_proto_map.op_arrow()) {
            return false;
        }
        let mut prototype_info = <internal_Tagged_c3d49<PrototypeInfo>>::new();
        if !Map::TryGetPrototypeInfo(maybe_proto_map.op_arrow(), &raw mut prototype_info) {
            return false;
        }
        (*this).first_prototype_ = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSReceiver>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSReceiver>(
                prototype,
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        (*this).first_prototype_map_ =
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(maybe_proto_map, (*this).isolate_);
        (*this).has_prototype_info_cache_ = Map::IsPrototypeValidityCellValid(maybe_proto_map.op_arrow())
            && IsFixedArray(PrototypeInfo::prototype_chain_enum_cache(prototype_info.op_arrow()).base);
        true
    }
}

impl KeyAccumulator {
    pub unsafe fn FilterForEnumerableProperties(
        this: *mut Self,
        args: *mut PropertyCallbackArguments,
        interceptor: DirectHandle<InterceptorInfo>,
        result: DirectHandle<JSArray>,
        type_: KeyAccumulator_IndexedOrNamed,
    ) -> ExceptionStatus {
        let accessor = JSObject::GetElementsAccessor(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
        );
        let length: usize = ((**(accessor as *const *const ElementsAccessor_vtable)).GetCapacity)(
            accessor,
            rt::same_bytes(<internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<JSArray>(
                result.internal_op_deref_const_6bcd5(),
            )),
            rt::same_bytes(JSObject::elements(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSObject
            )),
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
                    rt::same_bytes(<internal_Tagged_c3d49<JSObject>>::internal_new_T_768_2b277::<JSArray>(
                        result.internal_op_deref_const_6bcd5(),
                    )),
                    rt::same_bytes(entry),
                ) {
                    break 'next;
                }
                // Query callbacks are not expected to have side effects.
                let element = DirectHandle::<Object>::internal_new_T_674_f08ef(((**(accessor
                    as *const *const ElementsAccessor_vtable))
                    .Get)(
                    accessor,
                    (*this).isolate_,
                    rt::same_bytes(DirectHandle::<JSObject>::new_T_669::<JSArray>(result)),
                    rt::same_bytes(entry),
                ));
                let attributes: DirectHandle<Object> = if type_ == Self::kIndexed {
                    let mut number: u32 = 0;
                    rt::check!(
                        Object::ToUint32(element.internal_op_deref_const_1a7e3(), &raw mut number),
                        V8_Fatal,
                        c"Object::ToUint32(*element, &number)"
                    );
                    PropertyCallbackArguments::CallIndexedQuery(args, (*this).isolate_, interceptor, number)
                } else {
                    rt::check!(IsName(element.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsName(*element)");
                    PropertyCallbackArguments::CallNamedQuery(
                        args,
                        (*this).isolate_,
                        interceptor,
                        internal_Cast_T_SourceLocation_520_cef79::<Object, Name>(
                            element,
                            SourceLocation::CurrentIfDebug(),
                        ),
                    )
                };
                // An exception was thrown in the interceptor. Propagate.
                let isolate = (*this).isolate_;
                if Isolate::has_exception(isolate) {
                    return exception_status::kException;
                }
                if !attributes.is_null() {
                    let mut value: i32 = 0;
                    rt::check!(
                        Object::ToInt32(attributes.internal_op_deref_const_1a7e3(), &raw mut value),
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

    /// Returns |true| on success, |nothing| on exception.
    pub unsafe fn CollectInterceptorKeysInternal(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        interceptor: DirectHandle<InterceptorInfo>,
        type_: KeyAccumulator_IndexedOrNamed,
    ) -> Maybe<bool> {
        rt::local!(args, PropertyCallbackArguments);
        PropertyCallbackArguments::ctor(
            args,
            (*this).isolate_,
            GetHolderForApi(object.internal_op_deref_const_6bcd5()),
        );
        let _args = rt::guard(args);
        if !InterceptorInfo::has_enumerator(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let maybe_result: DirectHandle_JSObjectOrUndefined = if type_ == Self::kIndexed {
            PropertyCallbackArguments::CallIndexedEnumerator(args, (*this).isolate_, interceptor)
        } else {
            PropertyCallbackArguments::CallNamedEnumerator(args, (*this).isolate_, interceptor)
        };
        // An exception was thrown in the interceptor. Propagate.
        let isolate = (*this).isolate_;
        if Isolate::has_exception(isolate) {
            return v8_Nothing_135_9b137();
        }
        if IsUndefined_Tagged_HeapObject(maybe_result.internal_op_deref_const_5a375().base) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let mut result = internal_Cast_T_SourceLocation_520_cef79::<internal_Union_e13b5<JSObject, Undefined>, JSArray>(
            maybe_result,
            SourceLocation::CurrentIfDebug(),
        );
        // Request was successfully intercepted, so accept potential side effects
        // happened up to this point.
        if ((*this).filter_ & ONLY_ENUMERABLE) as i32 != 0
            && InterceptorInfo::has_query(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow())
        {
            // Create a new handle for the result object, since we are going to reuse
            // |args| object where |result| handle is currently located.
            result = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<JSArray>(
                result.internal_op_deref_const_6bcd5(),
                (*this).isolate_,
            );
            if op_lnot(Self::FilterForEnumerableProperties(this, args, interceptor, result, type_)) {
                return v8_Nothing_135_9b137();
            }
        } else if op_lnot(Self::AddKeys(
            this,
            result,
            if type_ == Self::kIndexed { CONVERT_TO_ARRAY_INDEX } else { DO_NOT_CONVERT },
        )) {
            return v8_Nothing_135_9b137();
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    pub unsafe fn CollectInterceptorKeys(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        type_: KeyAccumulator_IndexedOrNamed,
    ) -> Maybe<bool> {
        if type_ == Self::kIndexed {
            if !JSObject::HasIndexedInterceptor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                return v8_Just_T_148_b0ff5::<bool>(true);
            }
        } else if !JSObject::HasNamedInterceptor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let interceptor = DirectHandle::<InterceptorInfo>::internal_new_T_Isolate_ptr_439a9(
            if type_ == Self::kIndexed {
                JSObject::GetIndexedInterceptor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            } else {
                JSObject::GetNamedInterceptor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            },
            (*this).isolate_,
        );
        Self::CollectInterceptorKeysInternal(this, object, interceptor, type_)
    }

    pub unsafe fn CollectOwnElementIndices(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        if ((*this).filter_ & SKIP_STRINGS) as i32 != 0 || (*this).skip_indices_ {
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        let accessor = JSObject::GetElementsAccessor(object.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if op_lnot(ElementsAccessor::CollectElementIndices(accessor, object, this)) {
            return v8_Nothing_135_9b137();
        }
        Self::CollectInterceptorKeys(this, object, Self::kIndexed)
    }
}

pub unsafe fn CollectOwnPropertyNamesInternal<const SKIP_SYMBOLS: bool>(
    object: DirectHandle<JSObject>,
    keys: *mut KeyAccumulator,
    descs: DirectHandle<DescriptorArray>,
    start_index: i32,
    limit: i32,
) -> __Cr_optional_15d95<i32> {
    let mut allow_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<true>::new();
    let mut first_skipped: i32 = -1;
    let filter = KeyAccumulator::filter(keys);
    let mode = KeyAccumulator::mode(keys);
    let mut range_1 = InternalIndex_Range::new_usize(start_index as usize, limit as usize);
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut is_shadowing_key = false;
            let details = DescriptorArray::GetDetails(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
            if (details.attributes() & filter) != 0 {
                if mode == key_collection_mode::kIncludePrototypes {
                    is_shadowing_key = true;
                } else {
                    break 'next;
                }
            }
            let key = DescriptorArray::GetKey(descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
            if SKIP_SYMBOLS == IsSymbol_Tagged_HeapObject(key.base) {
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
                return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
            }
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(first_skipped)
}

/// Logic shared between different specializations of CopyEnumKeysTo.
pub unsafe fn CommonCopyEnumKeysTo_GlobalDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle<GlobalDictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) {
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        storage.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    let mut properties: u32 = 0;
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut allow_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<true>::new();
    let mut range_1 = HashTableBase::IterateEntries(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    );
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    'outer: while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_636b0(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>, roots, i, &raw mut key) {
                break 'next;
            }
            let mut is_shadowing_key = false;
            if IsSymbol(key) {
                break 'next;
            }
            let details = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_DetailsAt_InternalIndex_8087a(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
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
            } else if kIsOrderedDictionaryType {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    properties,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                            key,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .base
                        .base,
                    ),
                    kDefaultMode,
                );
            } else {
                // If the dictionary does not store elements in enumeration order,
                // we need to sort it afterwards in CopyEnumKeysTo. To enable this we
                // need to store indices at this point, rather than the values at the
                // given indices.
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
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
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(length, properties);
    rt::check!(_cmp, V8_Fatal, c"length == properties");
}

pub unsafe fn CommonCopyEnumKeysTo_NameDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle<NameDictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) {
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        storage.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    let mut properties: u32 = 0;
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    let mut allow_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<true>::new();
    let mut range_1 = HashTableBase::IterateEntries(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    );
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    'outer: while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            if !HashTable::<NameDictionary, NameDictionaryShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b::<DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>, roots, i, &raw mut key) {
                break 'next;
            }
            let mut is_shadowing_key = false;
            if IsSymbol(key) {
                break 'next;
            }
            let details = Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                DirectHandle<Name>,
                { NameDictionary::kEntryDetailsIndex },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut Dictionary<NameDictionary, NameDictionaryShape>,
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
            } else if kIsOrderedDictionaryType {
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    properties,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                            key,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .base
                        .base,
                    ),
                    kDefaultMode,
                );
            } else {
                // If the dictionary does not store elements in enumeration order,
                // we need to sort it afterwards in CopyEnumKeysTo. To enable this we
                // need to store indices at this point, rather than the values at the
                // given indices.
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    storage.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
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
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(length, properties);
    rt::check!(_cmp, V8_Fatal, c"length == properties");
}

/// Copies enumerable keys to preallocated fixed array.
/// Does not throw for uninitialized exports in module namespace objects, so
/// this has to be checked separately.
pub unsafe fn CopyEnumKeysTo_GlobalDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle<GlobalDictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) {
    CommonCopyEnumKeysTo_GlobalDictionary(isolate, dictionary, storage, mode, accumulator);
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        storage.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    let raw_dictionary = dictionary.internal_op_deref_const_6bcd5();
    let raw_storage = storage.internal_op_deref_const_6bcd5();
    let cmp = EnumIndexComparator::<GlobalDictionary>::new(raw_dictionary);
    // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
    // store operations that are safe for concurrent marking.
    let start = AtomicSlot::new_CompressedObjectSlot(
        <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
            storage.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
        ),
    );
    sort_AtomicSlot_9ce9(start, start.base.internal_op_add_u32_const_32ef9(length), cmp);
    for i in 0..length {
        let index = InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            raw_storage.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i,
        )) as usize);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_storage.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            Tagged_Object::new_TaggedImpl_1_usize(GlobalDictionary::NameAt(raw_dictionary.op_arrow(), index).base.base),
            kDefaultMode,
        );
    }
}

pub unsafe fn CopyEnumKeysTo_NameDictionary(
    isolate: *mut Isolate,
    dictionary: DirectHandle<NameDictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) {
    CommonCopyEnumKeysTo_NameDictionary(isolate, dictionary, storage, mode, accumulator);
    let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
        storage.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
    ));
    let raw_dictionary = dictionary.internal_op_deref_const_6bcd5();
    let raw_storage = storage.internal_op_deref_const_6bcd5();
    let cmp = EnumIndexComparator::<NameDictionary>::new(raw_dictionary);
    // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
    // store operations that are safe for concurrent marking.
    let start = AtomicSlot::new_CompressedObjectSlot(
        <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
            storage.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
        ),
    );
    sort_AtomicSlot_bd54(start, start.base.internal_op_add_u32_const_32ef9(length), cmp);
    for i in 0..length {
        let index = InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            raw_storage.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i,
        )) as usize);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_storage.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            Tagged_Object::new_TaggedImpl_1_usize(NameDictionary::NameAt(raw_dictionary.op_arrow(), index).base.base),
            kDefaultMode,
        );
    }
}

pub unsafe fn GetOwnEnumPropertyDictionaryKeys_GlobalDictionary(
    isolate: *mut Isolate,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
    object: DirectHandle<JSObject>,
    raw_dictionary: internal_Tagged_c3d49<GlobalDictionary>,
) -> Handle<FixedArray> {
    let dictionary = DirectHandle::<GlobalDictionary>::internal_new_T_Isolate_ptr_439a9(raw_dictionary, isolate);
    if HashTableBase::NumberOfElements(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    ) == 0
    {
        return FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        );
    }
    let length = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_NumberOfEnumerableProperties_3a246(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
    );
    let storage = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    CopyEnumKeysTo_GlobalDictionary(
        isolate,
        dictionary,
        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(storage),
        mode,
        accumulator,
    );
    storage
}

pub unsafe fn GetOwnEnumPropertyDictionaryKeys_NameDictionary(
    isolate: *mut Isolate,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
    object: DirectHandle<JSObject>,
    raw_dictionary: internal_Tagged_c3d49<NameDictionary>,
) -> Handle<FixedArray> {
    let dictionary = DirectHandle::<NameDictionary>::internal_new_T_Isolate_ptr_439a9(raw_dictionary, isolate);
    if HashTableBase::NumberOfElements(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    ) == 0
    {
        return FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        );
    }
    let length = Dictionary::<NameDictionary, NameDictionaryShape>::internal_NumberOfEnumerableProperties_38561::<
        DirectHandle<Name>,
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        { NameDictionary::kEntryDetailsIndex },
    >(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow()
        as *mut Dictionary<NameDictionary, NameDictionaryShape>);
    let storage = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length as u32,
        allocation_type::kYoung,
        AllocationHint::new(),
    );
    CopyEnumKeysTo_NameDictionary(
        isolate,
        dictionary,
        DirectHandle::<FixedArray>::internal_new_T_674_f08ef(storage),
        mode,
        accumulator,
    );
    storage
}

/// Collect the keys from |dictionary| into |keys|, in ascending chronological
/// order of property creation.
pub unsafe fn CollectKeysFromDictionary_GlobalDictionary(
    dictionary: DirectHandle<GlobalDictionary>,
    keys: *mut KeyAccumulator,
) -> ExceptionStatus {
    let isolate = KeyAccumulator::isolate(keys);
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    // TODO(jkummerow): Consider using a std::unique_ptr<InternalIndex[]> instead.
    let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            HashTableBase::NumberOfElements(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
            ),
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let mut array_size: i32 = 0;
    let filter = KeyAccumulator::filter(keys);
    // Handle enumerable strings in CopyEnumKeysTo.
    let mut range_1 = HashTableBase::IterateEntries(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    );
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            let raw_dictionary = dictionary.internal_op_deref_const_6bcd5();
            if !HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_636b0(raw_dictionary.op_arrow() as *mut HashTable<GlobalDictionary, GlobalDictionaryShape>, roots, i, &raw mut key) {
                break 'next;
            }
            if Object::FilterKey(key, filter) {
                break 'next;
            }
            let details = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_DetailsAt_InternalIndex_8087a(
                raw_dictionary.op_arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
                i,
            );
            if (details.attributes() & filter) != 0 {
                let mut gc = internal_PerThreadAssertScopeEmpty_a2f5d::<true>::new();
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::AddShadowingKey_Tagged_Object(keys, key, &raw mut gc);
                break 'next;
            }
            // TODO(emrich): consider storing keys instead of indices into the array
            // in case of ordered dictionary type.
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                array_size as u32,
                Smi::FromInt(i.as_int()),
            );
            array_size = array_size.wrapping_add(1);
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    if !kIsOrderedDictionaryType {
        // Sorting only needed if it's an unordered dictionary,
        // otherwise we traversed elements in insertion order

        let cmp = EnumIndexComparator::<GlobalDictionary>::new(dictionary.internal_op_deref_const_6bcd5());
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start = AtomicSlot::new_CompressedObjectSlot(
            <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
            ),
        );
        sort_AtomicSlot_9ce9(start, start.base.internal_op_add_u32_const_32ef9(array_size as u32), cmp);
    }
    let mut has_seen_symbol = false;
    for i in 0..array_size {
        let index = InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i as u32,
        )) as usize);
        let mut key = Tagged_Object::new_TaggedImpl_1_usize(
            GlobalDictionary::NameAt(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index).base.base,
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
            let index =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                )) as usize);
            let mut key = Tagged_Object::new_TaggedImpl_1_usize(
                GlobalDictionary::NameAt(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index)
                    .base
                    .base,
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
    dictionary: DirectHandle<NameDictionary>,
    keys: *mut KeyAccumulator,
) -> ExceptionStatus {
    let isolate = KeyAccumulator::isolate(keys);
    let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
    // TODO(jkummerow): Consider using a std::unique_ptr<InternalIndex[]> instead.
    let array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            HashTableBase::NumberOfElements(
                dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
            ),
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let mut array_size: i32 = 0;
    let filter = KeyAccumulator::filter(keys);
    // Handle enumerable strings in CopyEnumKeysTo.
    let mut range_1 = HashTableBase::IterateEntries(
        dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HashTableBase
    );
    let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
    let end_1 = InternalIndex_Range::end(&raw mut range_1);
    while begin_1.op_ne(end_1) {
        'next: {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let mut key = Tagged_Object::new();
            let raw_dictionary = dictionary.internal_op_deref_const_6bcd5();
            if !HashTable::<NameDictionary, NameDictionaryShape>::internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b::<DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 }, { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd }>(raw_dictionary.op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>, roots, i, &raw mut key) {
                break 'next;
            }
            if Object::FilterKey(key, filter) {
                break 'next;
            }
            let details =
                Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                    DirectHandle<Name>,
                    { NameDictionary::kEntryDetailsIndex },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                    { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                >(raw_dictionary.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, i);
            if (details.attributes() & filter) != 0 {
                let mut gc = internal_PerThreadAssertScopeEmpty_a2f5d::<true>::new();
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::AddShadowingKey_Tagged_Object(keys, key, &raw mut gc);
                break 'next;
            }
            // TODO(emrich): consider storing keys instead of indices into the array
            // in case of ordered dictionary type.
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                array_size as u32,
                Smi::FromInt(i.as_int()),
            );
            array_size = array_size.wrapping_add(1);
        }
        InternalIndex::op_inc(&raw mut begin_1);
    }
    if !kIsOrderedDictionaryType {
        // Sorting only needed if it's an unordered dictionary,
        // otherwise we traversed elements in insertion order

        let cmp = EnumIndexComparator::<NameDictionary>::new(dictionary.internal_op_deref_const_6bcd5());
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start = AtomicSlot::new_CompressedObjectSlot(
            <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
                array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
            ),
        );
        sort_AtomicSlot_bd54(start, start.base.internal_op_add_u32_const_32ef9(array_size as u32), cmp);
    }
    let mut has_seen_symbol = false;
    for i in 0..array_size {
        let index = InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            array.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i as u32,
        )) as usize);
        let mut key = Tagged_Object::new_TaggedImpl_1_usize(
            NameDictionary::NameAt(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index).base.base,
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
            let index =
                InternalIndex::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    array.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                )) as usize);
            let mut key = Tagged_Object::new_TaggedImpl_1_usize(
                NameDictionary::NameAt(dictionary.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index)
                    .base
                    .base,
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
    pub unsafe fn CollectOwnPropertyNames(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        if (*this).filter_ == ENUMERABLE_STRINGS {
            let mut is_from_enum_cache = false;
            let enum_keys: DirectHandle<FixedArray>;
            if JSReceiver::HasFastProperties(
                object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            ) {
                enum_keys = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(Self::GetOwnEnumPropertyKeys(
                    (*this).isolate_,
                    object,
                    &raw mut is_from_enum_cache,
                ));
                // If the number of properties equals the length of enumerable properties
                // we do not have to filter out non-enumerable ones
                let map =
                    HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject);
                let nof_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
                if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    enum_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                )) != nof_descriptors as u32
                {
                    if Map::prototype(map.op_arrow())
                        .base
                        .base
                        .op_ne::<1>(ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).null_value().base.base.base)
                    {
                        let mut allow_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<true>::new();
                        let descs = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                            Map::instance_descriptors(map.op_arrow()),
                            (*this).isolate_,
                        );
                        let mut range_1 = InternalIndex_Range::new(nof_descriptors as usize);
                        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
                        let end_1 = InternalIndex_Range::end(&raw mut range_1);
                        while begin_1.op_ne(end_1) {
                            'next: {
                                let i = InternalIndex::op_deref(&raw mut begin_1);
                                let details = DescriptorArray::GetDetails(
                                    descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                    i,
                                );
                                if !details.IsDontEnum() {
                                    break 'next;
                                }
                                Self::AddShadowingKey_Tagged_Object(
                                    this,
                                    Tagged_Object::new_TaggedImpl_1_usize(
                                        DescriptorArray::GetKey(
                                            descs.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                            i,
                                        )
                                        .base
                                        .base,
                                    ),
                                    &raw mut allow_gc,
                                );
                            }
                            InternalIndex::op_inc(&raw mut begin_1);
                        }
                    }
                }
            } else if IsJSGlobalObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
                enum_keys = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                    GetOwnEnumPropertyDictionaryKeys_GlobalDictionary(
                        (*this).isolate_,
                        (*this).mode_,
                        this,
                        object,
                        JSGlobalObject::global_dictionary(
                            internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                                object.internal_op_deref_const_6bcd5(),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            kAcquireLoad,
                        ),
                    ),
                );
            } else {
                enum_keys = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                    GetOwnEnumPropertyDictionaryKeys_NameDictionary(
                        (*this).isolate_,
                        (*this).mode_,
                        this,
                        object,
                        JSReceiver::property_dictionary(
                            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                        ),
                    ),
                );
            }
            if IsJSModuleNamespace_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
                // Simulate [[GetOwnProperty]] for establishing enumerability, which
                // throws for uninitialized exports.
                let enum_keys_len =
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                        enum_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                    ));
                for i in 0..enum_keys_len {
                    let key = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                                enum_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        (*this).isolate_,
                    );
                    if JSModuleNamespace::GetExport(
                        internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSModuleNamespace>(
                            object,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                        Self::isolate(this),
                        key,
                    )
                    .is_null()
                    {
                        return v8_Nothing_135_9b137();
                    }
                }
            }
            // This won't leak the enum cache FixedArray even if is_from_enum_cache is
            // true.
            if op_lnot(Self::AddKeys_DirectHandle_FixedArray(this, enum_keys, DO_NOT_CONVERT)) {
                return v8_Nothing_135_9b137();
            }
        } else if JSReceiver::HasFastProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ) {
            let limit = Map::NumberOfOwnDescriptors(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            );
            let descs = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                Map::instance_descriptors(
                    HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
                (*this).isolate_,
            );
            // First collect the strings,
            let mut first_symbol = CollectOwnPropertyNamesInternal::<true>(object, this, descs, 0, limit);
            // then the symbols.
            if !first_symbol.__Cr_to_bool_const_b2e93() {
                return v8_Nothing_135_9b137();
            }
            if *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut first_symbol) != -1 {
                if !CollectOwnPropertyNamesInternal::<false>(
                    object,
                    this,
                    descs,
                    *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut first_symbol),
                    limit,
                )
                .__Cr_to_bool_const_b2e93()
                {
                    return v8_Nothing_135_9b137();
                }
            }
        } else if IsJSGlobalObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            if op_lnot(CollectKeysFromDictionary_GlobalDictionary(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<GlobalDictionary>(
                    JSGlobalObject::global_dictionary(
                        internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                            object.internal_op_deref_const_6bcd5(),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                        kAcquireLoad,
                    ),
                    (*this).isolate_,
                ),
                this,
            )) {
                return v8_Nothing_135_9b137();
            }
        } else if op_lnot(CollectKeysFromDictionary_NameDictionary(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NameDictionary>(
                JSReceiver::property_dictionary(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
                (*this).isolate_,
            ),
            this,
        )) {
            return v8_Nothing_135_9b137();
        }
        // Add the property keys from the interceptor.
        Self::CollectInterceptorKeys(this, object, Self::kNamed)
    }

    pub unsafe fn CollectPrivateNames(this: *mut Self, object: DirectHandle<JSObject>) -> ExceptionStatus {
        if JSReceiver::HasFastProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ) {
            let limit = Map::NumberOfOwnDescriptors(
                HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            );
            let descs = DirectHandle::<DescriptorArray>::internal_new_T_Isolate_ptr_439a9(
                Map::instance_descriptors(
                    HeapObject::map(object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow(),
                ),
                (*this).isolate_,
            );
            CollectOwnPropertyNamesInternal::<false>(object, this, descs, 0, limit);
        } else if IsJSGlobalObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            let status_enum_result = CollectKeysFromDictionary_GlobalDictionary(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<GlobalDictionary>(
                    JSGlobalObject::global_dictionary(
                        internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                            object.internal_op_deref_const_6bcd5(),
                            SourceLocation::CurrentIfDebug(),
                        )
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
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NameDictionary>(
                    JSReceiver::property_dictionary(
                        object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                    ),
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
        access_check_info: DirectHandle<AccessCheckInfo>,
        object: DirectHandle<JSObject>,
    ) -> Maybe<bool> {
        if !(*this).skip_indices_ {
            if Self::CollectInterceptorKeysInternal(
                this,
                object,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InterceptorInfo>(
                    internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_InterceptorInfo_Undefined, InterceptorInfo>(
                        AccessCheckInfo::indexed_interceptor(
                            access_check_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                ),
                Self::kIndexed,
            )
            .v8_IsEmpty_const_ccf13()
            {
                return v8_Nothing_135_9b137();
            }
        }
        if Self::CollectInterceptorKeysInternal(
            this,
            object,
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<InterceptorInfo>(
                internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_InterceptorInfo_Undefined, InterceptorInfo>(
                    AccessCheckInfo::named_interceptor(
                        access_check_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            ),
            Self::kNamed,
        )
        .v8_IsEmpty_const_ccf13()
        {
            return v8_Nothing_135_9b137();
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// Returns |true| on success, |false| if prototype walking should be stopped,
    /// |nothing| if an exception was thrown.
    pub unsafe fn CollectOwnKeys(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        // Check access rights if required.
        if IsAccessCheckNeeded_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base)
            && !Isolate::MayAccess(
                (*this).isolate_,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context((*this).isolate_)),
                object,
            )
        {
            // The cross-origin spec says that [[Enumerate]] shall return an empty
            // iterator when it doesn't have access...
            if (*this).mode_ == key_collection_mode::kIncludePrototypes {
                return v8_Just_T_148_b0ff5::<bool>(false);
            }
            // ...whereas [[OwnPropertyKeys]] shall return allowlisted properties.
            let mut access_check_info = DirectHandle::<AccessCheckInfo>::new();
            let maybe_info = AccessCheckInfo::Get((*this).isolate_, object);
            if !maybe_info.base.is_null() {
                access_check_info =
                    internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AccessCheckInfo>(maybe_info, (*this).isolate_);
            }
            // We always have both kinds of interceptors or none.
            if !access_check_info.is_null()
                && AccessCheckInfo::named_interceptor(
                    access_check_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                )
                .base
                .base
                .op_ne::<1>(Tagged_Object::new().base)
            {
                if Self::CollectAccessCheckInterceptorKeys(this, access_check_info, object).v8_IsEmpty_const_ccf13() {
                    return v8_Nothing_135_9b137();
                }
            }
            return v8_Just_T_148_b0ff5::<bool>(false);
        }
        if ((*this).filter_ & PRIVATE_NAMES_ONLY) as i32 != 0 {
            if op_lnot(Self::CollectPrivateNames(this, object)) {
                return v8_Nothing_135_9b137();
            }
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        if IsJSDeferredModuleNamespace_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            let ns = internal_Cast_T_SourceLocation_520_cef79::<JSObject, JSDeferredModuleNamespace>(
                object,
                SourceLocation::CurrentIfDebug(),
            );
            if Module::status(
                JSModuleNamespace::module(
                    ns.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSModuleNamespace
                )
                .op_arrow(),
            ) != Module::kEvaluated
            {
                JSDeferredModuleNamespace::EvaluateModuleSync((*this).isolate_, ns);
                let isolate = (*this).isolate_;
                if Isolate::has_exception(isolate) {
                    return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
                }
            }
        }
        if (*this).may_have_elements_ {
            if Self::CollectOwnElementIndices(this, object).v8_IsEmpty_const_ccf13() {
                return v8_Nothing_135_9b137();
            }
        }
        if Self::CollectOwnPropertyNames(this, object).v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        v8_Just_T_148_b0ff5::<bool>(true)
    }

    /// Might return directly the object's enum_cache, copy the result before using
    /// as an elements backing store for a JSObject.
    /// Does not throw for uninitialized exports in module namespace objects, so
    /// this has to be checked separately.
    pub unsafe fn GetOwnEnumPropertyKeys(
        isolate: *mut Isolate,
        object: DirectHandle<JSObject>,
        is_from_enum_cache: *mut bool,
    ) -> Handle<FixedArray> {
        if JSReceiver::HasFastProperties(
            object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
        ) {
            GetFastEnumPropertyKeys(isolate, object, is_from_enum_cache)
        } else if IsJSGlobalObject_Tagged_HeapObject(object.internal_op_deref_const_6bcd5().base) {
            GetOwnEnumPropertyDictionaryKeys_GlobalDictionary(
                isolate,
                key_collection_mode::kOwnOnly,
                std::ptr::null_mut::<Self>(),
                object,
                JSGlobalObject::global_dictionary(
                    internal_Cast_T_SourceLocation_520_d1ea1::<JSObject, JSGlobalObject>(
                        object.internal_op_deref_const_6bcd5(),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow(),
                    kAcquireLoad,
                ),
            )
        } else {
            GetOwnEnumPropertyDictionaryKeys_NameDictionary(
                isolate,
                key_collection_mode::kOwnOnly,
                std::ptr::null_mut::<Self>(),
                object,
                JSReceiver::property_dictionary(
                    object.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                ),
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
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: DirectHandle<Name>, key2: DirectHandle<Name>) -> bool {
        Name::Equals_Isolate_ptr(self.isolate_, key1, key2)
    }
}

impl KeyAccumulator {
    /// https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-ownpropertykeys
    /// Returns |true| on success, |nothing| in case of exception.
    pub unsafe fn CollectOwnJSProxyKeys(
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        proxy: DirectHandle<JSProxy>,
    ) -> Maybe<bool> {
        let mut stack_check = StackLimitCheck::new((*this).isolate_);
        if StackLimitCheck::InterruptRequested(&raw mut stack_check, stack_guard_interrupt_level::kAnyEffect)
            && StackLimitCheck::HandleStackOverflowAndTerminationRequest(&raw mut stack_check)
        {
            return v8_Nothing_135_9b137();
        }
        if (*this).filter_ == PRIVATE_NAMES_ONLY {
            if op_lnot(CollectKeysFromDictionary_NameDictionary(
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<NameDictionary>(
                    JSReceiver::property_dictionary(
                        proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
                    ),
                    (*this).isolate_,
                ),
                this,
            )) {
                return v8_Nothing_135_9b137();
            }
            return v8_Just_T_148_b0ff5::<bool>(true);
        }
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(
                JSProxy::handler(proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
            ),
            (*this).isolate_,
        );
        // 2. If handler is null, throw a TypeError exception.
        // 3. Assert: Type(handler) is Object.
        if JSProxy::IsRevoked(proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<InternalizedString>(
                        Isolate::factory((*this).isolate_),
                        message_template::kProxyRevoked,
                        FactoryBase::<Factory>::internal_ownKeys_string_8202b(
                            Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return v8_Nothing_135_9b137();
        }
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = DirectHandle::<JSReceiver>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSReceiver>(
                JSProxy::target(proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        // 5. Let trap be ? GetMethod(handler, "ownKeys").
        let mut trap = DirectHandle::<Object>::new();
        if !Object::GetMethod(
            (*this).isolate_,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(handler, SourceLocation::CurrentIfDebug()),
            DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_ownKeys_string_8202b(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            ),
        )
        .internal_To_T_const_289_0bbc7(&raw mut trap)
        {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        // 6. If trap is undefined, then
        if IsUndefined(trap.internal_op_deref_const_1a7e3()) {
            // 6a. Return target.[[OwnPropertyKeys]]().
            return Self::CollectOwnJSProxyTargetKeys(this, proxy, target);
        }
        // 7. Let trapResultArray be Call(trap, handler, «target»).
        let mut trap_result_array = DirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new_T_669::<JSReceiver>(target)];
        if !Execution::Call(
            (*this).isolate_,
            trap,
            handler,
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 1>(&raw mut args)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        )
        .internal_To_T_const_85_50569(&raw mut trap_result_array)
        {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        // 8. Let trapResult be ? CreateListFromArrayLike(trapResultArray,
        //    «String, Symbol»).
        let mut trap_result = DirectHandle::<FixedArray>::new();
        if !Object::CreateListFromArrayLike((*this).isolate_, trap_result_array, element_types::kStringAndSymbol)
            .internal_To_T_const_289_0bbc7(&raw mut trap_result)
        {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        // 9. If trapResult contains any duplicate entries, throw a TypeError
        // exception. Combine with step 18
        // 18. Let uncheckedResultKeys be a new List which is a copy of trapResult.
        rt::local!(set_zone, Zone);
        Zone::ctor(set_zone, Isolate::allocator((*this).isolate_), c"CollectOwnJSProxyKeys".as_ptr());
        let _set_zone = rt::guard(set_zone);
        let kPresent: i32 = 1;
        let kGone: i32 = 0;
        rt::local!(unchecked_result_keys, TemplateHashMapImpl_Handle_Name_i32_54ca);
        TemplateHashMapImpl_Handle_Name_i32_54ca::ctor_u32_NameComparator_ZoneAllocationPolicy(
            unchecked_result_keys,
            kDefaultHashMapCapacity,
            NameComparator::new((*this).isolate_),
            ZoneAllocationPolicy::new_Zone_ptr(set_zone),
        );
        let mut unchecked_result_keys_size: i32 = 0;
        let trap_result_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            trap_result.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        for i in 0..trap_result_len {
            let key = Handle::<Name>::internal_new_T_Isolate_ptr_8d6f3(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        trap_result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            let entry = TemplateHashMapImpl_Handle_Name_i32_54ca::LookupOrInsert_Handle_Name_ref(
                unchecked_result_keys,
                &raw const key,
                Name::EnsureHash(key.internal_op_arrow_const_e867b().op_arrow()),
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
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
            }
        }
        // 10. Let extensibleTarget be ? IsExtensible(target).
        let maybe_extensible = JSReceiver::IsExtensible((*this).isolate_, target);
        if maybe_extensible.v8_IsEmpty_const_ccf13() {
            return v8_Nothing_135_9b137();
        }
        let extensible_target = Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_extensible);
        // 11. Let targetKeys be ? target.[[OwnPropertyKeys]]().
        let mut target_keys = DirectHandle::<FixedArray>::new();
        if !JSReceiver::OwnPropertyKeys((*this).isolate_, target).internal_To_T_const_289_0bbc7(&raw mut target_keys) {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        // 12, 13. (Assert)
        // 14. Let targetConfigurableKeys be an empty List.
        // To save memory, we're reusing target_keys and will modify it in-place.
        let target_configurable_keys = target_keys;
        // 15. Let targetNonconfigurableKeys be an empty List.
        let target_keys_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            target_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let target_nonconfigurable_keys = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                target_keys_len,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let mut nonconfigurable_keys_length: u32 = 0;
        // 16. Repeat, for each element key of targetKeys:
        for i in 0..target_keys_len {
            // 16a. Let desc be ? target.[[GetOwnProperty]](key).
            let mut desc = PropertyDescriptor::new();
            let found = JSReceiver::GetOwnPropertyDescriptor_Isolate_ptr(
                (*this).isolate_,
                target,
                direct_handle_Object(
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        target_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    (*this).isolate_,
                ),
                &raw mut desc,
            );
            if found.v8_IsEmpty_const_ccf13() {
                return v8_Nothing_135_9b137();
            }
            // 16b. If desc is not undefined and desc.[[Configurable]] is false, then
            if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found)
                && !PropertyDescriptor::configurable(&raw const desc)
            {
                // 16b i. Append key as an element of targetNonconfigurableKeys.
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    target_nonconfigurable_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    nonconfigurable_keys_length,
                    <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        target_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    kDefaultMode,
                );
                nonconfigurable_keys_length = nonconfigurable_keys_length.wrapping_add(1);
                // The key was moved, null it out in the original list.
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    target_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    i,
                    Smi::zero(),
                );
            } else {
                // 16c. Else,
                // 16c i. Append key as an element of targetConfigurableKeys.
                // (No-op, just keep it in |target_keys|.)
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
            let raw_key = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                target_nonconfigurable_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            );
            let key = Handle::<Name>::internal_new_T_Isolate_ptr_8d6f3(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(raw_key, SourceLocation::CurrentIfDebug()),
                (*this).isolate_,
            );
            // 19a. If key is not an element of uncheckedResultKeys, throw a
            //      TypeError exception.
            let found = TemplateHashMapImpl_Handle_Name_i32_54ca::Lookup_Handle_Name_ref(
                unchecked_result_keys,
                &raw const key,
                Name::hash(key.internal_op_arrow_const_e867b().op_arrow()),
            );
            if found.is_null() || (*found).value == kGone {
                Isolate::Throw(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<Name>(
                            Isolate::factory((*this).isolate_),
                            message_template::kProxyOwnKeysMissing,
                            key,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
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
        let target_configurable_keys_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                target_configurable_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            ));
        for i in 0..target_configurable_keys_len {
            let raw_key = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                target_configurable_keys.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                i,
            );
            if IsSmi_Tagged_Object(raw_key) {
                // Zapped entry, was nonconfigurable.
                continue;
            }
            let key = Handle::<Name>::internal_new_T_Isolate_ptr_8d6f3(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(raw_key, SourceLocation::CurrentIfDebug()),
                (*this).isolate_,
            );
            // 21a. If key is not an element of uncheckedResultKeys, throw a
            //      TypeError exception.
            let found = TemplateHashMapImpl_Handle_Name_i32_54ca::Lookup_Handle_Name_ref(
                unchecked_result_keys,
                &raw const key,
                Name::hash(key.internal_op_arrow_const_e867b().op_arrow()),
            );
            if found.is_null() || (*found).value == kGone {
                Isolate::Throw(
                    (*this).isolate_,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<Name>(
                            Isolate::factory((*this).isolate_),
                            message_template::kProxyOwnKeysMissing,
                            key,
                        )
                        .internal_op_deref_const_a21ff()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return v8_Nothing_135_9b137();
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
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return v8_Nothing_135_9b137();
        }
        // 23. Return trapResult.
        Self::AddKeysFromJSProxy(this, proxy, trap_result)
    }

    pub unsafe fn CollectOwnJSProxyTargetKeys(
        this: *mut Self,
        proxy: DirectHandle<JSProxy>,
        target: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // TODO(cbruni): avoid creating another KeyAccumulator
        let mut keys = DirectHandle::<FixedArray>::new();
        if !Self::GetKeys_Isolate_ptr(
            (*this).isolate_,
            target,
            key_collection_mode::kOwnOnly,
            ALL_PROPERTIES,
            get_keys_conversion::kConvertToString,
            (*this).is_for_in_,
            (*this).skip_indices_,
        )
        .internal_To_T_const_85_50569(&raw mut keys)
        {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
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

/// This is a helper class for JSReceiver::GetKeys which collects and sorts keys.
/// GetKeys needs to sort keys per prototype level, first showing the integer
/// indices from elements then the strings from the properties. However, this
/// does not apply to proxies which are in full control of how the keys are
/// sorted.
///
/// For performance reasons the KeyAccumulator internally separates integer keys
/// in |elements_| into sorted lists per prototype level. String keys are
/// collected in |string_properties_|, a single OrderedHashSet (similar for
/// Symbols in |symbol_properties_|. To separate the keys per level later when
/// assembling the final list, |levelLengths_| keeps track of the number of
/// String and Symbol keys per level.
///
/// Only unique keys are kept by the KeyAccumulator, strings are stored in a
/// HashSet for inexpensive lookups. Integer keys are kept in sorted lists which
/// are more compact and allow for reasonably fast includes check.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyAccumulator {
    pub isolate_: *mut Isolate,
    pub keys_: Handle<OrderedHashSet>,
    pub first_prototype_map_: DirectHandle<Map>,
    pub receiver_: DirectHandle<JSReceiver>,
    pub last_non_empty_prototype_: DirectHandle<JSReceiver>,
    pub shadowing_keys_: Handle<ObjectHashSet>,
    pub mode_: KeyCollectionMode,
    pub filter_: PropertyFilter,
    pub is_for_in_: bool,
    pub skip_indices_: bool,
    /// For all the keys on the first receiver adding a shadowing key we can skip
    /// the shadow check.
    pub skip_shadow_check_: bool,
    pub may_have_elements_: bool,
    pub try_prototype_info_cache_: bool,
}

impl KeyAccumulator {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mode: KeyCollectionMode, filter: PropertyFilter) -> Self {
        Self {
            isolate_: isolate,
            keys_: Handle::<OrderedHashSet>::new(),
            first_prototype_map_: DirectHandle::<Map>::new(),
            receiver_: DirectHandle::<JSReceiver>::new(),
            last_non_empty_prototype_: DirectHandle::<JSReceiver>::new(),
            shadowing_keys_: Handle::<ObjectHashSet>::new(),
            mode_: mode,
            filter_: filter,
            is_for_in_: false,
            skip_indices_: false,
            skip_shadow_check_: true,
            may_have_elements_: true,
            try_prototype_info_cache_: false,
        }
    }

    /// Jump to the next level, pushing the current |levelLength_| to
    /// |levelLengths_| and adding a new list to |elements_|.
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    /// Filter keys based on their property descriptors.
    #[inline]
    pub unsafe fn filter(this: *mut Self) -> PropertyFilter { (*this).filter_ }

    /// The collection mode defines whether we collect the keys from the prototype
    /// chain or only look at the receiver.
    #[inline]
    pub unsafe fn mode(this: *mut Self) -> KeyCollectionMode { (*this).mode_ }

    #[inline]
    pub unsafe fn set_skip_indices(this: *mut Self, value: bool) { (*this).skip_indices_ = value; }
}

pub type KeyAccumulator_IndexedOrNamed = u32;
impl KeyAccumulator {
    pub const kIndexed: KeyAccumulator_IndexedOrNamed = 0;
    pub const kNamed: KeyAccumulator_IndexedOrNamed = 1;

    /// In case of for-in loops we have to treat JSProxy keys differently and
    /// deduplicate them. Additionally we convert JSProxy keys back to array
    /// indices.
    #[inline]
    pub unsafe fn set_is_for_in(this: *mut Self, value: bool) { (*this).is_for_in_ = value; }

    #[inline]
    pub unsafe fn set_first_prototype_map(this: *mut Self, value: DirectHandle<Map>) {
        (*this).first_prototype_map_ = value;
    }

    #[inline]
    pub unsafe fn set_try_prototype_info_cache(this: *mut Self, value: bool) {
        (*this).try_prototype_info_cache_ = value;
    }

    #[inline]
    pub unsafe fn set_receiver(this: *mut Self, object: DirectHandle<JSReceiver>) { (*this).receiver_ = object; }

    /// The last_non_empty_prototype is used to limit the prototypes for which
    /// we have to keep track of non-enumerable keys that can shadow keys
    /// repeated on the prototype chain.
    #[inline]
    pub unsafe fn set_last_non_empty_prototype(this: *mut Self, object: DirectHandle<JSReceiver>) {
        (*this).last_non_empty_prototype_ = object;
    }

    #[inline]
    pub unsafe fn set_may_have_elements(this: *mut Self, value: bool) { (*this).may_have_elements_ = value; }
}

/// The FastKeyAccumulator handles the cases where there are no elements on the
/// prototype chain and forwards the complex/slow cases to the normal
/// KeyAccumulator. This significantly speeds up the cases where the OWN_ONLY
/// case where we do not have to walk the prototype chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastKeyAccumulator {
    pub isolate_: *mut Isolate,
    pub receiver_: DirectHandle<JSReceiver>,
    pub first_prototype_map_: DirectHandle<Map>,
    pub first_prototype_: DirectHandle<JSReceiver>,
    pub last_non_empty_prototype_: DirectHandle<JSReceiver>,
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
        receiver: DirectHandle<JSReceiver>,
        mode: KeyCollectionMode,
        filter: PropertyFilter,
        is_for_in: bool,
        skip_indices: bool,
    ) {
        (*this).isolate_ = isolate;
        (*this).receiver_ = receiver;
        (*this).first_prototype_map_ = DirectHandle::<Map>::new();
        (*this).first_prototype_ = DirectHandle::<JSReceiver>::new();
        (*this).last_non_empty_prototype_ = DirectHandle::<JSReceiver>::new();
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
