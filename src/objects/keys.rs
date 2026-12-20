// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/keys.cc, src/objects/keys.h

use std::ptr;
use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just};
use crate::lib::algorithm::{UnwrapIterImplFalse, sort_with_comp};
use crate::lib::optional::optional;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::hashmap::{DEFAULT_HASH_MAP_CAPACITY, TemplateHashMapImplNameComparator};
use crate::src::base::logging::{check, check_eq_2};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::vector_of_array_ref;
use crate::src::common::assert_scope::AllowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, ExceptionStatus, MinimumCapacity, WhereToStart, not,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::include::v8_maybe::nothing_bool;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_4, maybe_return, stack_check};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::{dictionary, property_details};
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo, get_holder_for_api};
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    DetailsAt, Dictionary, EnumIndexComparator, GlobalDictionary, GlobalDictionaryShape, IS_ORDERED_DICTIONARY_TYPE,
    NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements::ElementsAccessor;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{BaseShape, HashTable, HashTableBase, ObjectHashSet, ObjectHashSetShape, Unwrap};
use crate::src::objects::heap_object::{
    HeapObject, is_fixed_array, is_js_deferred_module_namespace_heap_object, is_js_global_object_heap_object,
    is_js_module_namespace_heap_object, is_js_object_heap_object, is_js_proxy_heap_object, is_name, is_string,
    is_symbol, is_symbol_heap_object, is_wasm_object_heap_object,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::map::Map;
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, Module, ModuleStatus};
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    ElementTypes, Object, WriteBarrierMode, is_access_check_needed_heap_object, is_custom_elements_receiver_map,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::ordered_hash_table::{OrderedHashSet, OrderedHashTable};
use crate::src::objects::property_descriptor::PropertyDescriptor;
use crate::src::objects::property_details::{
    ALL_PROPERTIES, DONT_ENUM, ENUMERABLE_STRINGS, INVALID_ENUM_CACHE_SENTINEL, ONLY_ENUMERABLE, PRIVATE_NAMES_ONLY,
    PropertyFilter, PropertyLocation, SKIP_STRINGS,
};
use crate::src::objects::prototype::{PrototypeIterator, WhereToEnd};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::slots::SLOT_DATA_SIZE_U32;
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnionFixedArray};
use crate::src::objects::union::{JSObjectOrUndefined, JSPrototype, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
#[cfg(feature = "dchecks")]
use crate::{src::objects::instance_type::is_js_object_map, src::objects::property_details::PropertyKind};

impl AddKeyConversion {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::CONVERT_TO_ARRAY_INDEX as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AddKeyConversion {
    DO_NOT_CONVERT,
    CONVERT_TO_ARRAY_INDEX,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GetKeysConversion {
    KeepNumbers = 1,
    ConvertToString = 0,
    NoNumbers = 2,
}

impl GetKeysConversion {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ConvertToString as i32 || number > Self::NoNumbers as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyCollectionMode {
    OwnOnly,
    IncludePrototypes,
}

impl KeyCollectionMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::OwnOnly as i32 || number > Self::IncludePrototypes as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// This is a helper class for JSReceiver::get_keys which collects and sorts keys.
/// get_keys needs to sort keys per prototype level, first showing the integer
/// indices from elements then the strings from the properties. However, this
/// does not apply to proxies which are in full control of how the keys are
/// sorted.
///
/// For performance reasons the KeyAccumulator internally separates integer keys
/// in |elements| into sorted lists per prototype level. String keys are
/// collected in |string_properties|, a single OrderedHashSet (similar for
/// Symbols in |symbol_properties|. To separate the keys per level later when
/// assembling the final list, |levelLengths_| keeps track of the number of
/// String and Symbol keys per level.
///
/// Only unique keys are kept by the KeyAccumulator, strings are stored in a
/// HashSet for inexpensive lookups. Integer keys are kept in sorted lists which
/// are more compact and allow for reasonably fast includes check.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyAccumulator {
    pub isolate: *mut Isolate,
    pub keys: Handle<OrderedHashSet>,
    pub first_prototype_map: DirectHandle<Map>,
    pub receiver: DirectHandle<JSReceiver>,
    pub last_non_empty_prototype: DirectHandle<JSReceiver>,
    pub shadowing_keys: Handle<ObjectHashSet>,
    pub mode: KeyCollectionMode,
    pub filter: PropertyFilter,
    pub is_for_in: bool,
    pub skip_indices: bool,
    /// For all the keys on the first receiver adding a shadowing key we can skip
    /// the shadow check.
    pub skip_shadow_check: bool,
    pub may_have_elements: bool,
    pub try_prototype_info_cache: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IndexedOrNamed {
    Indexed,
    Named,
}

impl KeyAccumulator {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, mode: KeyCollectionMode, filter: PropertyFilter) -> Self {
        Self {
            isolate,
            keys: Handle::new(),
            first_prototype_map: DirectHandle::new(),
            receiver: DirectHandle::new(),
            last_non_empty_prototype: DirectHandle::new(),
            shadowing_keys: Handle::new(),
            mode,
            filter,
            is_for_in: false,
            skip_indices: false,
            skip_shadow_check: true,
            may_have_elements: true,
            try_prototype_info_cache: false,
        }
    }

    /// Jump to the next level, pushing the current |levelLength_| to
    /// |levelLengths_| and adding a new list to |elements|.
    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    /// Filter keys based on their property descriptors.
    #[inline]
    pub unsafe fn filter(this: *mut Self) -> PropertyFilter { (*this).filter }

    /// The collection mode defines whether we collect the keys from the prototype
    /// chain or only look at the receiver.
    #[inline]
    pub unsafe fn mode(this: *mut Self) -> KeyCollectionMode { (*this).mode }

    #[inline]
    pub unsafe fn set_skip_indices(this: *mut Self, value: bool) { (*this).skip_indices = value; }

    /// In case of for-in loops we have to treat JSProxy keys differently and
    /// deduplicate them. Additionally we convert JSProxy keys back to array
    /// indices.
    #[inline]
    pub unsafe fn set_is_for_in(this: *mut Self, value: bool) { (*this).is_for_in = value; }

    #[inline]
    pub unsafe fn set_first_prototype_map(this: *mut Self, value: DirectHandle<Map>) {
        (*this).first_prototype_map = value;
    }

    #[inline]
    pub unsafe fn set_try_prototype_info_cache(this: *mut Self, value: bool) {
        (*this).try_prototype_info_cache = value;
    }

    #[inline]
    pub unsafe fn set_receiver(this: *mut Self, object: DirectHandle<JSReceiver>) { (*this).receiver = object; }

    /// The last_non_empty_prototype is used to limit the prototypes for which
    /// we have to keep track of non-enumerable keys that can shadow keys
    /// repeated on the prototype chain.
    #[inline]
    pub unsafe fn set_last_non_empty_prototype(this: *mut Self, object: DirectHandle<JSReceiver>) {
        (*this).last_non_empty_prototype = object;
    }

    #[inline]
    pub unsafe fn set_may_have_elements(this: *mut Self, value: bool) { (*this).may_have_elements = value; }
}

/// The FastKeyAccumulator handles the cases where there are no elements on the
/// prototype chain and forwards the complex/slow cases to the normal
/// KeyAccumulator. This significantly speeds up the cases where the OWN_ONLY
/// case where we do not have to walk the prototype chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastKeyAccumulator {
    pub isolate: *mut Isolate,
    pub receiver: DirectHandle<JSReceiver>,
    pub first_prototype_map: DirectHandle<Map>,
    pub first_prototype: DirectHandle<JSReceiver>,
    pub last_non_empty_prototype: DirectHandle<JSReceiver>,
    pub mode: KeyCollectionMode,
    pub filter: PropertyFilter,
    pub is_for_in: bool,
    pub skip_indices: bool,
    pub has_initialized_and_usable_enum_cache: bool,
    pub has_empty_prototype: bool,
    pub may_have_elements: bool,
    pub has_prototype_info_cache: bool,
    pub try_prototype_info_cache: bool,
    pub only_own_has_simple_elements: bool,
}

impl FastKeyAccumulator {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        mode: KeyCollectionMode,
        filter: PropertyFilter,
        is_for_in: bool,
        skip_indices: bool,
    ) {
        (*this).isolate = isolate;
        (*this).receiver = receiver;
        (*this).first_prototype_map = DirectHandle::new();
        (*this).first_prototype = DirectHandle::new();
        (*this).last_non_empty_prototype = DirectHandle::new();
        (*this).mode = mode;
        (*this).filter = filter;
        (*this).is_for_in = is_for_in;
        (*this).skip_indices = skip_indices;
        (*this).has_initialized_and_usable_enum_cache = false;
        (*this).has_empty_prototype = false;
        (*this).may_have_elements = true;
        (*this).has_prototype_info_cache = false;
        (*this).try_prototype_info_cache = false;
        (*this).only_own_has_simple_elements = false;
        Self::prepare(this);
    }

    #[inline]
    pub unsafe fn has_initialized_and_usable_enum_cache(this: *mut Self) -> bool {
        (*this).has_initialized_and_usable_enum_cache
    }

    #[inline]
    pub unsafe fn has_empty_prototype(this: *mut Self) -> bool { (*this).has_empty_prototype }

    #[inline]
    pub unsafe fn may_have_elements(this: *mut Self) -> bool { (*this).may_have_elements }
}

macro_rules! return_nothing_if_not_successful {
    ($call:expr) => {
        if crate::src::common::globals::not($call) {
            return crate::src::copies::include::v8_maybe::nothing_bool();
        }
    };
}
pub(crate) use return_nothing_if_not_successful;

pub unsafe fn add_key(
    key: TaggedObject,
    combined_keys: DirectHandle<FixedArray>,
    descs: DirectHandle<DescriptorArray>,
    nof_descriptors: i32,
    target: i32,
) -> i32 {
    let mut range = InternalIndexRange::new(nof_descriptors as usize);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        let i = InternalIndex::deref(&raw mut begin);
        if DescriptorArray::get_key(descs.arrow().arrow().arrow(), i).base.base.eq(key.base) {
            return 0;
        }
        InternalIndex::inc(&raw mut begin);
    }
    <TaggedArrayBase<FixedArray, Object>>::set_value(
        combined_keys.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
        target as u32,
        key,
        DEFAULT_MODE,
    );
    1
}

pub unsafe fn combine_keys(
    isolate: *mut Isolate,
    own_keys: Handle<FixedArray>,
    prototype_chain_keys: Handle<FixedArray>,
    receiver: DirectHandle<JSReceiver>,
    may_have_elements: bool,
) -> Handle<FixedArray> {
    let prototype_chain_keys_length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        prototype_chain_keys.arrow().arrow() as *const FixedArrayBase,
    ));
    if prototype_chain_keys_length == 0 {
        return own_keys;
    }
    let map = HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject);
    let nof_descriptors = Map::number_of_own_descriptors(map.arrow());
    if nof_descriptors == 0 && !may_have_elements {
        return prototype_chain_keys;
    }
    let descs = DirectHandle::with_object(Map::instance_descriptors(map.arrow()), isolate);
    let own_keys_length: u32 = if own_keys.base.is_null() {
        0
    } else {
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(own_keys.arrow().arrow() as *const FixedArrayBase))
    };
    let combined_keys = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        own_keys_length.wrapping_add(prototype_chain_keys_length),
        AllocationType::Young,
        AllocationHint::new(),
    );
    if own_keys_length != 0 {
        <TaggedArrayBase<FixedArray, Object>>::copy_elements::<CompressedObjectSlot>(
            isolate,
            combined_keys.deref(),
            0,
            own_keys.deref(),
            0,
            own_keys_length,
            DEFAULT_MODE,
        );
    }
    let mut target_keys_length = own_keys_length;
    for i in 0..prototype_chain_keys_length {
        target_keys_length = target_keys_length.wrapping_add(add_key(
            <TaggedArrayBase<FixedArray, Object>>::get(
                prototype_chain_keys.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            ),
            DirectHandle::from_handle(combined_keys),
            descs,
            nof_descriptors,
            target_keys_length as i32,
        ) as u32);
    }
    FixedArray::right_trim_or_empty_handle(isolate, combined_keys, target_keys_length)
}

impl KeyAccumulator {
    pub unsafe fn get_keys_isolate(
        isolate: *mut Isolate,
        object: DirectHandle<JSReceiver>,
        mode: KeyCollectionMode,
        filter: PropertyFilter,
        keys_conversion: GetKeysConversion,
        is_for_in: bool,
        skip_indices: bool,
    ) -> MaybeHandle<FixedArray> {
        rt::local!(accumulator = FastKeyAccumulator::construct(isolate, object, mode, filter, is_for_in, skip_indices));
        let mut is_from_enum_cache = false;
        let maybe_keys = FastKeyAccumulator::get_keys(accumulator, keys_conversion, &raw mut is_from_enum_cache);
        let mut keys = Handle::<FixedArray>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_4!(&raw mut keys, maybe_keys);
        if is_from_enum_cache {
            keys = Factory::copy_fixed_array(Isolate::factory(isolate), keys);
        }
        MaybeHandle::from_handle(keys)
    }

    pub unsafe fn get_keys(this: *mut Self, convert: GetKeysConversion) -> Handle<FixedArray> {
        if (*this).keys.base.is_null() {
            return FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            );
        }
        let result = OrderedHashSet::convert_to_keys_array(Self::isolate(this), Self::keys(this), convert);
        // DCHECK(ContainsOnlyValidKeys(result));
        if (*this).try_prototype_info_cache && !(*this).first_prototype_map.is_null() {
            let mut prototype_info = DirectHandle::<PrototypeInfo>::new();
            Map::get_or_create_prototype_chain_validity_cell(
                (*this).first_prototype_map,
                (*this).isolate,
                &raw mut prototype_info,
            );
            PrototypeInfo::set_prototype_chain_enum_cache(
                prototype_info.arrow().arrow().arrow(),
                TaggedUnionFixedArray::from_tagged(result.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // DCHECK(first_prototype_map->is_prototype_validity_cell_valid());
        }
        result
    }

    pub unsafe fn keys(this: *mut Self) -> Handle<OrderedHashSet> {
        cast::<OrderedHashSet, OrderedHashSet, _, _>((*this).keys)
    }

    pub unsafe fn add_key(this: *mut Self, key: TaggedObject, convert: AddKeyConversion) -> ExceptionStatus {
        Self::add_key_direct_handle(this, direct_handle_tagged::<Object, TaggedObject>(key, (*this).isolate), convert)
    }

    pub unsafe fn add_key_direct_handle(
        this: *mut Self,
        mut key: DirectHandle<Object>,
        convert: AddKeyConversion,
    ) -> ExceptionStatus {
        if (*this).filter == PRIVATE_NAMES_ONLY {
            if !is_symbol(key.deref_object()) {
                return ExceptionStatus::Success;
            }
            if !Symbol::is_any_private_name(cast::<Symbol, Object, _, Tagged<Symbol>>(key.deref_object()).arrow()) {
                return ExceptionStatus::Success;
            }
        } else if is_symbol(key.deref_object()) {
            if ((*this).filter & property_details::SKIP_SYMBOLS) as i32 != 0 {
                return ExceptionStatus::Success;
            }
            if Symbol::is_any_private(cast::<Symbol, Object, _, Tagged<Symbol>>(key.deref_object()).arrow()) {
                return ExceptionStatus::Success;
            }
        } else if ((*this).filter & SKIP_STRINGS) as i32 != 0 {
            return ExceptionStatus::Success;
        }
        if Self::is_shadowed(this, key) {
            return ExceptionStatus::Success;
        }
        if (*this).keys.base.is_null() {
            (*this).keys = OrderedHashSet::allocate((*this).isolate, 16, AllocationType::Young).to_handle_checked();
        }
        let mut index: u32 = 0;
        if matches!(convert, AddKeyConversion::CONVERT_TO_ARRAY_INDEX)
            && is_string(key.deref_object())
            && String::as_array_index(
                cast::<String, Object, _, DirectHandle<String>>(key).arrow().arrow().arrow(),
                &raw mut index,
            )
        {
            key = DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
                { AllocationType::Young as u8 },
                Isolate,
            >(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                index,
            ));
        }
        let new_set_candidate =
            OrderedHashSet::add::<_, MaybeHandle<OrderedHashSet>>(Self::isolate(this), Self::keys(this), key);
        let mut new_set = Handle::<OrderedHashSet>::new();
        if !new_set_candidate.to_handle(&raw mut new_set) {
            // Replace generic range_error exception with a more descriptive one.
            rt::dcheck!(Isolate::has_exception((*this).isolate));
            Isolate::clear_exception((*this).isolate);
            let isolate = (*this).isolate;
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::TooManyProperties)
                        .deref()
                        .base
                        .base,
                ),
                ptr::null_mut(),
                false,
            );
            return ExceptionStatus::Exception;
        }
        if new_set.deref().base.base.ne((*this).keys.deref().base.base) {
            // The keys Set is converted directly to a FixedArray in get_keys which can
            // be left-trimmer. Hence the previous Set should not keep a pointer to the
            // new one.
            <TaggedArrayBase<FixedArray, Object>>::set(
                (*this).keys.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                OrderedHashTable::<OrderedHashSet, 1>::next_table_index::<{ OrderedHashSet::PREFIX_SIZE }>() as u32,
                Smi::zero(),
            );
            (*this).keys = new_set;
        }
        ExceptionStatus::Success
    }

    pub unsafe fn add_keys(
        this: *mut Self,
        array: DirectHandle<FixedArray>,
        convert: AddKeyConversion,
    ) -> ExceptionStatus {
        let add_length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            array.arrow().arrow().arrow() as *const FixedArrayBase
        ));
        for i in 0..add_length {
            let current = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                ),
                (*this).isolate,
            );
            let status_enum_result = Self::add_key_direct_handle(this, current, convert);
            if not(status_enum_result) {
                return status_enum_result;
            }
        }
        ExceptionStatus::Success
    }

    pub unsafe fn add_keys_js_array(
        this: *mut Self,
        array: DirectHandle<JSArray>,
        convert: AddKeyConversion,
    ) -> ExceptionStatus {
        let accessor = JSObject::get_elements_accessor(array.arrow().arrow().arrow() as *const JSObject);
        ElementsAccessor::add_elements_to_key_accumulator(
            accessor,
            DirectHandle::from_direct_handle_js_array(array),
            this,
            convert,
        )
    }
}

pub unsafe fn filter_proxy_keys(
    accumulator: *mut KeyAccumulator,
    owner: DirectHandle<JSProxy>,
    keys: DirectHandle<FixedArray>,
    filter: PropertyFilter,
    skip_indices: bool,
) -> MaybeDirectHandle<FixedArray> {
    if filter == ALL_PROPERTIES {
        // Nothing to do.
        return MaybeDirectHandle::from_direct_handle(keys);
    }
    let isolate = KeyAccumulator::isolate(accumulator);
    let mut store_position: u32 = 0;
    let keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        keys.arrow().arrow().arrow() as *const FixedArrayBase
    ));
    for i in 0..keys_len {
        let key = DirectHandle::with_object(
            cast::<Name, Object, _, Tagged<Name>>(<TaggedArrayBase<FixedArray, Object>>::get(
                keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            )),
            isolate,
        );
        if Object::filter_key(TaggedObject::from_tagged_impl(key.deref().base.base), filter) {
            // Skip this key.
            continue;
        }
        if skip_indices {
            let mut index: u32 = 0;
            if Name::as_array_index(key.arrow().arrow().arrow(), &raw mut index) {
                // Skip this key.
                continue;
            }
        }
        if (filter & ONLY_ENUMERABLE) as i32 != 0 {
            let mut desc = PropertyDescriptor::new();
            let found = JSProxy::get_own_property_descriptor(isolate, owner, key, &raw mut desc);
            maybe_return!(found, MaybeDirectHandle::<FixedArray>::new());
            if !Maybe::from_just(&raw const found) {
                continue;
            }
            if !PropertyDescriptor::enumerable(&raw const desc) {
                KeyAccumulator::add_shadowing_key(accumulator, DirectHandle::from_direct_handle_name(key));
                continue;
            }
        }
        // Keep this key.
        if store_position != i {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                keys.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                store_position,
                TaggedObject::from_tagged_impl(key.deref().base.base),
                DEFAULT_MODE,
            );
        }
        store_position = store_position.wrapping_add(1);
    }
    MaybeDirectHandle::from_direct_handle(FixedArray::right_trim_or_empty_direct_handle(isolate, keys, store_position))
}

impl KeyAccumulator {
    /// Returns "nothing" in case of exception, "true" on success.
    pub unsafe fn add_keys_from_js_proxy(
        this: *mut Self,
        proxy: DirectHandle<JSProxy>,
        mut keys: DirectHandle<FixedArray>,
    ) -> Maybe<bool> {
        // Postpone the enumerable check for for-in to the ForInFilter step.
        if !(*this).is_for_in {
            if !filter_proxy_keys(this, proxy, keys, (*this).filter, (*this).skip_indices).to(&raw mut keys) {
                rt::dcheck!(Isolate::has_exception((*this).isolate));
                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
            }
        }
        // https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-ownpropertykeys
        // As of 10.5.11.9 says, the keys collected from Proxy should not contain
        // any duplicates. And the order of the keys is preserved by the
        // OrderedHashTable.
        return_nothing_if_not_successful!(Self::add_keys(this, keys, AddKeyConversion::CONVERT_TO_ARRAY_INDEX));
        just(true)
    }

    pub unsafe fn collect_keys(
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        object: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // Proxies have no hidden prototype and we should not trigger the
        // [[GetPrototypeOf]] trap on the last iteration when using
        // advance_following_proxies.
        if matches!((*this).mode, KeyCollectionMode::OwnOnly) && is_js_proxy_heap_object(object.deref().base) {
            maybe_return!(
                Self::collect_own_js_proxy_keys(this, receiver, cast::<JSProxy, JSReceiver, _, _>(object)),
                nothing_bool()
            );
            return just(true);
        }
        let end: WhereToEnd = if matches!((*this).mode, KeyCollectionMode::OwnOnly) {
            WhereToEnd::END_AT_NON_HIDDEN
        } else {
            WhereToEnd::END_AT_NULL
        };
        {
            rt::local!(
                iter = PrototypeIterator::construct((*this).isolate, object, WhereToStart::StartAtReceiver, end)
            );
            while !PrototypeIterator::is_at_end(iter) {
                // Start the shadow checks only after the first prototype has added
                // shadowing keys.
                if Self::has_shadowing_keys(this) {
                    (*this).skip_shadow_check = false;
                }
                let current = PrototypeIterator::get_current_with_iterator::<JSReceiver>(iter);
                let mut result = just(false); // Dummy initialization.
                if is_js_proxy_heap_object(current.deref().base) {
                    result =
                        Self::collect_own_js_proxy_keys(this, receiver, cast::<JSProxy, JSReceiver, _, _>(current));
                } else if is_wasm_object_heap_object(current.deref().base) {
                    if matches!((*this).mode, KeyCollectionMode::IncludePrototypes) {
                        // No keys to report, also no reason to stop iterating.
                        result = just(true);
                        // DCHECK_EQ(KeyCollectionMode::OwnOnly, mode);
                        // DCHECK_EQ(result, just(false));  // Stop iterating.
                    }
                } else {
                    // DCHECK(is_js_object(*current));
                    result = Self::collect_own_keys(this, cast::<JSObject, JSReceiver, _, _>(current));
                }
                maybe_return!(result, nothing_bool());
                if !Maybe::from_just(&raw const result) {
                    // |false| means "stop iterating".
                    break;
                }
                // Iterate through proxies but ignore access checks case on API objects for
                // OWN_ONLY keys handled in collect_own_keys.
                if !PrototypeIterator::advance_following_proxies_ignoring_access_checks(iter) {
                    return nothing_bool();
                }
                if !(*this).last_non_empty_prototype.is_null()
                    && (*this).last_non_empty_prototype.deref().base.base.eq(current.deref().base.base)
                {
                    break;
                }
            }
        }
        just(true)
    }

    pub unsafe fn has_shadowing_keys(this: *mut Self) -> bool { !(*this).shadowing_keys.base.is_null() }

    pub unsafe fn is_shadowed(this: *mut Self, key: DirectHandle<Object>) -> bool {
        if !Self::has_shadowing_keys(this) || (*this).skip_shadow_check {
            return false;
        }
        ObjectHashSet::has((*this).shadowing_keys.arrow().arrow(), (*this).isolate, key)
    }

    /// Shadowing keys are used to filter keys. This happens when non-enumerable
    /// keys appear again on the prototype chain.
    pub unsafe fn add_shadowing_key_tagged(this: *mut Self, key: TaggedObject, allow_gc: *mut AllowGarbageCollection) {
        if matches!((*this).mode, KeyCollectionMode::OwnOnly) {
            return;
        }
        Self::add_shadowing_key(this, direct_handle_tagged::<Object, TaggedObject>(key, (*this).isolate));
    }

    pub unsafe fn add_shadowing_key(this: *mut Self, key: DirectHandle<Object>) {
        if matches!((*this).mode, KeyCollectionMode::OwnOnly) {
            return;
        }
        if (*this).shadowing_keys.base.is_null() {
            (*this).shadowing_keys = HashTable::<ObjectHashSet, ObjectHashSetShape>::make(
                (*this).isolate,
                16,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        (*this).shadowing_keys = ObjectHashSet::add(Self::isolate(this), (*this).shadowing_keys, key);
    }
}

pub unsafe fn try_setting_empty_enum_cache(object: Tagged<JSReceiver>) {
    let map = HeapObject::map(object.arrow() as *const HeapObject);
    // DCHECK_EQ(INVALID_ENUM_CACHE_SENTINEL, map->enum_length());
    if !Map::only_has_simple_properties(map.arrow()) {
        return;
    }
    rt::dcheck!(is_js_object_map(map)); // Implied by {only_has_simple_properties}.
    if Map::number_of_enumerable_properties(map.arrow()) > 0 {
        return;
    }
    Map::set_enum_length(map.arrow(), 0);
}

pub unsafe fn check_and_initialize_empty_enum_cache(object: Tagged<JSReceiver>) -> bool {
    if Map::enum_length(HeapObject::map(object.arrow() as *const HeapObject).arrow()) == INVALID_ENUM_CACHE_SENTINEL {
        try_setting_empty_enum_cache(object);
    }
    if Map::enum_length(HeapObject::map(object.arrow() as *const HeapObject).arrow()) != 0 {
        return false;
    }
    rt::dcheck!(is_js_object_heap_object(object.base));
    !JSObject::has_enumerable_elements(cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(object).arrow())
}

impl FastKeyAccumulator {
    pub unsafe fn prepare(this: *mut Self) {
        // Directly go for the fast path for OWN_ONLY keys.
        if matches!((*this).mode, KeyCollectionMode::OwnOnly) {
            return;
        }
        // Fully walk the prototype chain and find the last prototype with keys.
        (*this).has_initialized_and_usable_enum_cache = false;
        (*this).has_empty_prototype = true;
        (*this).only_own_has_simple_elements = !is_custom_elements_receiver_map(HeapObject::map(
            (*this).receiver.arrow().arrow().arrow() as *const HeapObject,
        ));
        let mut last_prototype = <Tagged<JSReceiver>>::new();
        (*this).may_have_elements = Self::may_have_elements_with_receiver(this, (*this).receiver.deref());
        {
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    (*this).isolate,
                    (*this).receiver.deref(),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !PrototypeIterator::is_at_end(iter) {
                'next: {
                    let current = PrototypeIterator::get_current::<JSReceiver, Tagged<JSReceiver>>(iter);
                    if !(*this).may_have_elements || (*this).only_own_has_simple_elements {
                        if Self::may_have_elements_with_receiver(this, current) {
                            (*this).may_have_elements = true;
                            (*this).only_own_has_simple_elements = false;
                        }
                    }
                    let has_no_properties = check_and_initialize_empty_enum_cache(current);
                    if has_no_properties {
                        break 'next;
                    }
                    last_prototype = current;
                    (*this).has_empty_prototype = false;
                }
                PrototypeIterator::advance(iter);
            }
        }
        // Check if we should try to create/use prototype info cache.
        (*this).try_prototype_info_cache = Self::try_prototype_info_cache(this, (*this).receiver);
        if (*this).has_prototype_info_cache {
            return;
        }
        if (*this).has_empty_prototype {
            (*this).has_initialized_and_usable_enum_cache = Map::enum_length(
                HeapObject::map((*this).receiver.arrow().arrow().arrow() as *const HeapObject).arrow(),
            ) != INVALID_ENUM_CACHE_SENTINEL
                && !(*this).may_have_elements;
        } else if !last_prototype.base.is_null() {
            (*this).last_non_empty_prototype =
                direct_handle_tagged::<JSReceiver, Tagged<JSReceiver>>(last_prototype, (*this).isolate);
        }
    }
}

pub unsafe fn reduce_fixed_array_to(
    isolate: *mut Isolate,
    array: Handle<FixedArray>,
    length: u32,
    used_same_array: *mut bool,
) -> Handle<FixedArray> {
    let array_len =
        *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(array.arrow().arrow() as *const FixedArrayBase));
    rt::dcheck!(length <= array_len);
    if array_len == length {
        *used_same_array = true;
        return array;
    }
    Factory::copy_fixed_array_up_to(
        Isolate::factory(isolate),
        DirectHandle::from_handle(array),
        length,
        AllocationType::Young,
    )
}

/// Initializes and directly returns the enum cache. Users of this function
/// have to make sure to never directly leak the enum cache (check the value
/// of the out parameter is_from_enum_cache).
pub unsafe fn get_fast_enum_property_keys(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    is_from_enum_cache: *mut bool,
) -> Handle<FixedArray> {
    let map = DirectHandle::with_object(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject), isolate);
    let keys = Handle::with_object(
        EnumCache::keys(
            DescriptorArray::enum_cache(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow()).arrow(),
        ),
        isolate,
    );
    // Check if the {map} has a valid enum length, which implies that it
    // must have a valid enum cache as well.
    let mut enum_length = Map::enum_length(map.arrow().arrow().arrow());
    if enum_length != INVALID_ENUM_CACHE_SENTINEL {
        // DCHECK(map->only_has_simple_properties());
        rt::dcheck!(enum_length >= 0);
        // DCHECK_LE(static_cast<uint32_t>(enum_length), keys->ulength().value());
        // DCHECK_EQ(enum_length, map->number_of_enumerable_properties());
        StatsCounter::increment(Counters::enum_cache_hits(Isolate::counters(isolate)), 1);
        return reduce_fixed_array_to(isolate, keys, enum_length as u32, is_from_enum_cache);
    }
    // Determine the actual number of enumerable properties of the {map}.
    enum_length = Map::number_of_enumerable_properties(map.arrow().arrow().arrow());
    // Check if there's already a shared enum cache on the {map}s
    // DescriptorArray with sufficient number of entries.
    rt::dcheck!(enum_length >= 0);
    if enum_length as u32
        <= *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(keys.arrow().arrow() as *const FixedArrayBase))
    {
        if Map::only_has_simple_properties(map.arrow().arrow().arrow()) {
            Map::set_enum_length(map.arrow().arrow().arrow(), enum_length);
        }
        StatsCounter::increment(Counters::enum_cache_hits(Isolate::counters(isolate)), 1);
        return reduce_fixed_array_to(isolate, keys, enum_length as u32, is_from_enum_cache);
    }
    *is_from_enum_cache = true;
    FastKeyAccumulator::initialize_fast_property_enum_cache(isolate, map, enum_length, AllocationType::Old)
}

pub unsafe fn get_own_keys_with_elements_no_fast_properties(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    convert: GetKeysConversion,
    skip_indices: bool,
    is_from_enum_cache: *mut bool,
) -> MaybeHandle<FixedArray> {
    // TODO(cbruni): preallocate big enough array to also hold elements.
    let keys = KeyAccumulator::get_own_enum_property_keys(isolate, object, is_from_enum_cache);
    let result: MaybeHandle<FixedArray>;
    if skip_indices {
        result = MaybeHandle::<FixedArray>::from_handle(keys);
    } else {
        let accessor = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
        result = ElementsAccessor::prepend_element_indices(
            accessor,
            isolate,
            object,
            DirectHandle::from_handle(keys),
            convert,
            ONLY_ENUMERABLE,
        );
        // prepend_element_indices always returns a new array.
        *is_from_enum_cache = false;
    }
    let mut result_array = Handle::<FixedArray>::new();
    if V8_FLAGS.trace_for_in_enumerate.to_value() && result.to_handle(&raw mut result_array) {
        printf(
            c"| strings=%d symbols=0 elements=%u || prototypes>=1 ||\n".as_ptr(),
            rt::va!(
                *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    keys.arrow().arrow() as *const FixedArrayBase
                )),
                (*SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    result_array.arrow().arrow() as *const FixedArrayBase
                )))
                .wrapping_sub(*SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    keys.arrow().arrow() as *const FixedArrayBase
                )))
            ),
        );
    }
    result
}

pub unsafe fn get_own_keys_with_elements_fast_properties(
    isolate: *mut Isolate,
    object: DirectHandle<JSObject>,
    convert: GetKeysConversion,
    skip_indices: bool,
    is_from_enum_cache: *mut bool,
) -> MaybeHandle<FixedArray> {
    let keys = get_fast_enum_property_keys(isolate, object, is_from_enum_cache);
    let result: MaybeHandle<FixedArray>;
    if skip_indices {
        result = MaybeHandle::<FixedArray>::from_handle(keys);
    } else {
        let accessor = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
        result = ElementsAccessor::prepend_element_indices(
            accessor,
            isolate,
            object,
            DirectHandle::from_handle(keys),
            convert,
            ONLY_ENUMERABLE,
        );
        // prepend_element_indices always returns a new array.
        *is_from_enum_cache = false;
    }
    let mut result_array = Handle::<FixedArray>::new();
    if V8_FLAGS.trace_for_in_enumerate.to_value() && result.to_handle(&raw mut result_array) {
        printf(
            c"| strings=%d symbols=0 elements=%u || prototypes>=1 ||\n".as_ptr(),
            rt::va!(
                *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    keys.arrow().arrow() as *const FixedArrayBase
                )),
                (*SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    result_array.arrow().arrow() as *const FixedArrayBase
                )))
                .wrapping_sub(*SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    keys.arrow().arrow() as *const FixedArrayBase
                )))
            ),
        );
    }
    result
}

impl FastKeyAccumulator {
    pub unsafe fn get_keys(
        this: *mut Self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        // TODO(v8:9401): We should extend the fast path of KeyAccumulator::get_keys to
        // also use fast path even when filter = SKIP_SYMBOLS. We used to pass wrong
        // filter to use fast path in cases where we tried to verify all properties
        // are enumerable. However these checks weren't correct and passing the wrong
        // filter led to wrong behaviour.
        if (*this).filter == ENUMERABLE_STRINGS {
            let mut keys = Handle::<FixedArray>::new();
            if Self::get_keys_fast(this, keys_conversion, is_from_enum_cache).to_handle(&raw mut keys) {
                return MaybeHandle::from_handle(keys);
            }
            if Isolate::has_exception((*this).isolate) {
                return MaybeHandle::new();
            }
        } else if (*this).filter == SKIP_STRINGS && !Self::may_have_symbols(this) {
            return MaybeHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        }
        if (*this).try_prototype_info_cache {
            return Self::get_keys_with_prototype_info_cache(this, keys_conversion, is_from_enum_cache);
        }
        Self::get_keys_slow(this, keys_conversion)
    }

    pub unsafe fn may_have_symbols(this: *mut Self) -> bool {
        let own_only = (*this).has_empty_prototype || matches!((*this).mode, KeyCollectionMode::OwnOnly);
        let map = HeapObject::map((*this).receiver.arrow().arrow().arrow() as *const HeapObject);
        if !own_only || is_custom_elements_receiver_map(map) {
            return true;
        }
        // From this point on we are certain to only collect own keys.
        // DCHECK(is_js_object(*receiver));
        if Map::is_dictionary_map(map.arrow()) {
            // TODO(olivf): Keep a bit in the dictionary to remember if we have any
            // symbols.
            return true;
        }
        let num = Map::number_of_own_descriptors(map.arrow());
        if num == 0 {
            return false;
        }
        let enum_length =
            Map::enum_length(HeapObject::map((*this).receiver.arrow().arrow().arrow() as *const HeapObject).arrow());
        if enum_length != INVALID_ENUM_CACHE_SENTINEL {
            return enum_length != num;
        }
        // TODO(olivf): Keep a bit in the descriptor to remember if we have any
        // symbols.
        true
    }

    pub unsafe fn get_keys_fast(
        this: *mut Self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let own_only = (*this).has_empty_prototype || matches!((*this).mode, KeyCollectionMode::OwnOnly);
        let map = HeapObject::map((*this).receiver.arrow().arrow().arrow() as *const HeapObject);
        if !own_only || is_custom_elements_receiver_map(map) {
            return MaybeHandle::new();
        }
        // From this point on we are certain to only collect own keys.
        // DCHECK(is_js_object(*receiver));
        let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>((*this).receiver);
        // Do not try to use the enum-cache for dict-mode objects.
        if Map::is_dictionary_map(map.arrow()) {
            return get_own_keys_with_elements_no_fast_properties(
                (*this).isolate,
                object,
                keys_conversion,
                (*this).skip_indices || !(*this).may_have_elements,
                is_from_enum_cache,
            );
        }
        let enum_length =
            Map::enum_length(HeapObject::map((*this).receiver.arrow().arrow().arrow() as *const HeapObject).arrow());
        if enum_length == INVALID_ENUM_CACHE_SENTINEL {
            let mut keys = Handle::<FixedArray>::new();
            // Try initializing the enum cache and return own properties.
            if Self::get_own_keys_with_uninitialized_enum_length(this, is_from_enum_cache).to_handle(&raw mut keys) {
                if V8_FLAGS.trace_for_in_enumerate.to_value() {
                    printf(
                        c"| strings=%d symbols=0 elements=0 || prototypes>=1 ||\n".as_ptr(),
                        rt::va!(*SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                            keys.arrow().arrow() as *const FixedArrayBase
                        ))),
                    );
                }
                (*this).has_initialized_and_usable_enum_cache =
                    Map::enum_length(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow())
                        != INVALID_ENUM_CACHE_SENTINEL;
                return MaybeHandle::from_handle(keys);
            }
        }
        // The properties-only case failed because there were probably elements on the
        // receiver.
        get_own_keys_with_elements_fast_properties(
            (*this).isolate,
            object,
            keys_conversion,
            (*this).skip_indices || !(*this).may_have_elements,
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
    pub unsafe fn initialize_fast_property_enum_cache(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        enum_length: i32,
        allocation: AllocationType,
    ) -> Handle<FixedArray> {
        // DCHECK_EQ(INVALID_ENUM_CACHE_SENTINEL, map->enum_length());
        rt::dcheck!(enum_length > 0);
        // DCHECK_EQ(enum_length, map->number_of_enumerable_properties());
        // DCHECK(!map->is_dictionary_map());
        let descriptors = DirectHandle::with_object(Map::instance_descriptors(map.arrow().arrow().arrow()), isolate);
        // The enum cache should have been a hit if the number of enumerable
        // properties is fewer than what's already in the cache.
        // DCHECK_LT(descriptors->enum_cache()->keys()->ulength().value(), static_cast<uint32_t>(enum_length));
        StatsCounter::increment(Counters::enum_cache_misses(Isolate::counters(isolate)), 1);
        // Create the keys array.
        let mut index: u32 = 0;
        let mut fields_only = true;
        let keys = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            enum_length as u32,
            allocation,
            AllocationHint::new(),
        );
        let mut range = Map::iterate_own_descriptors(map.arrow().arrow().arrow());
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), i);
                if details.is_dont_enum() {
                    break 'next;
                }
                let key = TaggedObject::from_tagged_impl(
                    DescriptorArray::get_key(descriptors.arrow().arrow().arrow(), i).base.base,
                );
                if is_symbol(key) {
                    break 'next;
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    keys.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    index,
                    key,
                    DEFAULT_MODE,
                );
                if !matches!(details.location(), PropertyLocation::Field) {
                    fields_only = false;
                }
                index = index.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        // DCHECK_EQ(index, keys->ulength().value());
        // Optionally also create the indices array.
        let mut indices = DirectHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ));
        if fields_only {
            indices = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                enum_length as u32,
                allocation,
                AllocationHint::new(),
            ));
            index = 0;
            let raw_map = map.deref();
            let raw_indices = indices.deref();
            let raw_descriptors = descriptors.deref();
            let mut range_2 = Map::iterate_own_descriptors(raw_map.arrow());
            let mut begin_2 = InternalIndexRange::begin(&raw mut range_2);
            let end_2 = InternalIndexRange::end(&raw mut range_2);
            while begin_2.ne(end_2) {
                'next: {
                    let i = InternalIndex::deref(&raw mut begin_2);
                    let details = DescriptorArray::get_details(raw_descriptors.arrow(), i);
                    if details.is_dont_enum() {
                        break 'next;
                    }
                    let key =
                        TaggedObject::from_tagged_impl(DescriptorArray::get_key(raw_descriptors.arrow(), i).base.base);
                    if is_symbol(key) {
                        break 'next;
                    }
                    rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
                    rt::dcheck!(matches!(details.location(), PropertyLocation::Field));
                    let field_index = FieldIndex::for_details(raw_map, details);
                    <TaggedArrayBase<FixedArray, Object>>::set(
                        raw_indices.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        index,
                        Smi::from_int(field_index.get_load_by_field_index()),
                    );
                    index = index.wrapping_add(1);
                }
                InternalIndex::inc(&raw mut begin_2);
            }
            // DCHECK_EQ(index, indices->ulength().value());
        }
        DescriptorArray::initialize_or_change_enum_cache(
            descriptors,
            isolate,
            DirectHandle::from_handle(keys),
            indices,
            allocation,
        );
        if Map::only_has_simple_properties(map.arrow().arrow().arrow()) {
            Map::set_enum_length(map.arrow().arrow().arrow(), enum_length);
        }
        keys
    }

    pub unsafe fn get_own_keys_with_uninitialized_enum_length(
        this: *mut Self,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>((*this).receiver);
        // Uninitialized enum length
        let map = HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject);
        if (*this).may_have_elements
            && JSObject::elements(object.arrow().arrow().arrow()).base.base.ne(ReadOnlyRoots::from_isolate(
                (*this).isolate,
            )
            .empty_fixed_array()
            .base
            .base
            .base)
            && JSObject::elements(object.arrow().arrow().arrow()).base.base.ne(ReadOnlyRoots::from_isolate(
                (*this).isolate,
            )
            .empty_slow_element_dictionary()
            .base
            .base
            .base)
        {
            // Assume that there are elements.
            return MaybeHandle::new();
        }
        let number_of_own_descriptors = Map::number_of_own_descriptors(map.arrow());
        if number_of_own_descriptors == 0 {
            Map::set_enum_length(map.arrow(), 0);
            return MaybeHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
        }
        // We have no elements but possibly enumerable property keys, hence we can
        // directly initialize the enum cache.
        MaybeHandle::from_handle(get_fast_enum_property_keys((*this).isolate, object, is_from_enum_cache))
    }

    pub unsafe fn get_keys_slow(this: *mut Self, keys_conversion: GetKeysConversion) -> MaybeHandle<FixedArray> {
        let mut accumulator = KeyAccumulator::new((*this).isolate, (*this).mode, (*this).filter);
        KeyAccumulator::set_is_for_in(&raw mut accumulator, (*this).is_for_in);
        KeyAccumulator::set_skip_indices(&raw mut accumulator, (*this).skip_indices);
        KeyAccumulator::set_last_non_empty_prototype(&raw mut accumulator, (*this).last_non_empty_prototype);
        KeyAccumulator::set_may_have_elements(&raw mut accumulator, (*this).may_have_elements);
        KeyAccumulator::set_first_prototype_map(&raw mut accumulator, (*this).first_prototype_map);
        KeyAccumulator::set_try_prototype_info_cache(&raw mut accumulator, (*this).try_prototype_info_cache);
        maybe_return!(
            KeyAccumulator::collect_keys(&raw mut accumulator, (*this).receiver, (*this).receiver),
            MaybeHandle::<FixedArray>::new()
        );
        MaybeHandle::from_handle(KeyAccumulator::get_keys(&raw mut accumulator, keys_conversion))
    }

    pub unsafe fn get_keys_with_prototype_info_cache(
        this: *mut Self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: *mut bool,
    ) -> MaybeHandle<FixedArray> {
        let mut own_keys = Handle::<FixedArray>::new();
        let mut own_keys_is_from_enum_cache = false;
        if (*this).may_have_elements {
            let maybe_own_keys: MaybeHandle<FixedArray> = if Map::is_dictionary_map(
                HeapObject::map((*this).receiver.arrow().arrow().arrow() as *const HeapObject).arrow(),
            ) {
                get_own_keys_with_elements_no_fast_properties(
                    (*this).isolate,
                    cast::<JSObject, JSReceiver, _, _>((*this).receiver),
                    keys_conversion,
                    (*this).skip_indices,
                    &raw mut own_keys_is_from_enum_cache,
                )
            } else {
                get_own_keys_with_elements_fast_properties(
                    (*this).isolate,
                    cast::<JSObject, JSReceiver, _, _>((*this).receiver),
                    keys_conversion,
                    (*this).skip_indices,
                    &raw mut own_keys_is_from_enum_cache,
                )
            };
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_4!(&raw mut own_keys, maybe_own_keys);
        } else {
            own_keys = KeyAccumulator::get_own_enum_property_keys(
                (*this).isolate,
                cast::<JSObject, JSReceiver, _, _>((*this).receiver),
                &raw mut own_keys_is_from_enum_cache,
            );
        }
        let prototype_chain_keys: Handle<FixedArray> = if (*this).has_prototype_info_cache {
            handle::<FixedArray, Tagged<FixedArray>>(
                cast::<FixedArray, Union3<Smi, FixedArray, Undefined>, _, Tagged<FixedArray>>(
                    PrototypeInfo::prototype_chain_enum_cache(
                        cast::<
                            PrototypeInfo,
                            Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>,
                            _,
                            Tagged<PrototypeInfo>,
                        >(Map::prototype_info(
                            (*this).first_prototype_map.arrow().arrow().arrow(),
                        ))
                        .arrow(),
                    ),
                ),
                (*this).isolate,
            )
        } else {
            let mut accumulator = KeyAccumulator::new((*this).isolate, (*this).mode, (*this).filter);
            KeyAccumulator::set_is_for_in(&raw mut accumulator, (*this).is_for_in);
            KeyAccumulator::set_skip_indices(&raw mut accumulator, (*this).skip_indices);
            KeyAccumulator::set_last_non_empty_prototype(&raw mut accumulator, (*this).last_non_empty_prototype);
            KeyAccumulator::set_may_have_elements(&raw mut accumulator, (*this).may_have_elements);
            KeyAccumulator::set_receiver(&raw mut accumulator, (*this).receiver);
            KeyAccumulator::set_first_prototype_map(&raw mut accumulator, (*this).first_prototype_map);
            KeyAccumulator::set_try_prototype_info_cache(&raw mut accumulator, (*this).try_prototype_info_cache);
            maybe_return!(
                KeyAccumulator::collect_keys(&raw mut accumulator, (*this).first_prototype, (*this).first_prototype),
                MaybeHandle::<FixedArray>::new()
            );
            KeyAccumulator::get_keys(&raw mut accumulator, keys_conversion)
        };
        let result =
            combine_keys((*this).isolate, own_keys, prototype_chain_keys, (*this).receiver, (*this).may_have_elements);
        *is_from_enum_cache = own_keys_is_from_enum_cache && own_keys.base.is_identical_to_handle_base(result.base);
        MaybeHandle::from_handle(result)
    }

    pub unsafe fn may_have_elements_with_receiver(this: *mut Self, receiver: Tagged<JSReceiver>) -> bool {
        if !is_js_object_heap_object(receiver.base) {
            if is_wasm_object_heap_object(receiver.base) {
                return false;
            }
            return true;
        }
        let object = cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(receiver);
        if JSObject::has_enumerable_elements(object.arrow()) {
            return true;
        }
        if JSObject::has_indexed_interceptor(object.arrow()) {
            return true;
        }
        false
    }

    pub unsafe fn try_prototype_info_cache(this: *mut Self, receiver: DirectHandle<JSReceiver>) -> bool {
        if (*this).may_have_elements && !(*this).only_own_has_simple_elements {
            return false;
        }
        if is_wasm_object_heap_object(receiver.deref().base) {
            return false;
        }
        let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(receiver);
        if !JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver) {
            return false;
        }
        if JSObject::has_named_interceptor(object.arrow().arrow().arrow()) {
            return false;
        }
        if is_access_check_needed_heap_object(object.deref().base)
            && !Isolate::may_access(
                (*this).isolate,
                DirectHandle::from_handle(Isolate::native_context((*this).isolate)),
                object,
            )
        {
            return false;
        }
        let prototype =
            Map::prototype(HeapObject::map(receiver.arrow().arrow().arrow() as *const HeapObject).arrow()).base;
        if prototype.is_null() {
            return false;
        }
        let maybe_proto_map = HeapObject::map(prototype.arrow());
        if !Map::is_prototype_map(maybe_proto_map.arrow()) {
            return false;
        }
        let mut prototype_info = <Tagged<PrototypeInfo>>::new();
        if !Map::try_get_prototype_info(maybe_proto_map.arrow(), &raw mut prototype_info) {
            return false;
        }
        (*this).first_prototype = direct_handle_tagged::<JSReceiver, Tagged<JSReceiver>>(
            cast::<JSReceiver, HeapObject, _, Tagged<JSReceiver>>(prototype),
            (*this).isolate,
        );
        (*this).first_prototype_map = direct_handle_tagged::<Map, Tagged<Map>>(maybe_proto_map, (*this).isolate);
        (*this).has_prototype_info_cache = Map::is_prototype_validity_cell_valid(maybe_proto_map.arrow())
            && is_fixed_array(PrototypeInfo::prototype_chain_enum_cache(prototype_info.arrow()).base);
        true
    }
}

impl KeyAccumulator {
    pub unsafe fn filter_for_enumerable_properties(
        this: *mut Self,
        args: *mut PropertyCallbackArguments,
        interceptor: DirectHandle<InterceptorInfo>,
        result: DirectHandle<JSArray>,
        type_: IndexedOrNamed,
    ) -> ExceptionStatus {
        let accessor = JSObject::get_elements_accessor(result.arrow().arrow().arrow() as *const JSObject);
        let length = ElementsAccessor::get_capacity(
            accessor,
            Tagged::from_tagged(result.deref()),
            JSObject::elements(result.arrow().arrow().arrow() as *const JSObject),
        );
        let mut range = InternalIndexRange::new(length);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                if !ElementsAccessor::has_entry(accessor, (*this).isolate, Tagged::from_tagged(result.deref()), entry) {
                    break 'next;
                }
                // Query callbacks are not expected to have side effects.
                let element = DirectHandle::from_handle(ElementsAccessor::get(
                    accessor,
                    (*this).isolate,
                    DirectHandle::from_direct_handle_js_array(result),
                    entry,
                ));
                let attributes: DirectHandle<Object> = if matches!(type_, IndexedOrNamed::Indexed) {
                    let mut number: u32 = 0;
                    check!(
                        Object::to_uint32(element.deref_object(), &raw mut number),
                        c"Object::ToUint32(*element, &number)"
                    );
                    PropertyCallbackArguments::call_indexed_query(args, (*this).isolate, interceptor, number)
                } else {
                    check!(is_name(element.deref_object()), c"IsName(*element)");
                    PropertyCallbackArguments::call_named_query(
                        args,
                        (*this).isolate,
                        interceptor,
                        cast::<Name, Object, _, _>(element),
                    )
                };
                // An exception was thrown in the interceptor. Propagate.
                let isolate = (*this).isolate;
                if Isolate::has_exception(isolate) {
                    return ExceptionStatus::Exception;
                }
                if !attributes.is_null() {
                    let mut value: i32 = 0;
                    check!(
                        Object::to_int32_object(attributes.deref_object(), &raw mut value),
                        c"Object::ToInt32(*attributes, &value)"
                    );
                    if (value & DONT_ENUM as i32) == 0 {
                        let status_enum_result =
                            Self::add_key_direct_handle(this, element, AddKeyConversion::DO_NOT_CONVERT);
                        if not(status_enum_result) {
                            return status_enum_result;
                        }
                    }
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        ExceptionStatus::Success
    }

    /// Returns |true| on success, |nothing| on exception.
    pub unsafe fn collect_interceptor_keys_internal(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        interceptor: DirectHandle<InterceptorInfo>,
        type_: IndexedOrNamed,
    ) -> Maybe<bool> {
        rt::object!(args = PropertyCallbackArguments::construct((*this).isolate, get_holder_for_api(object.deref())));
        // DCHECK_EQ(interceptor->is_named(), type == Named);
        if !InterceptorInfo::has_enumerator(interceptor.arrow().arrow().arrow()) {
            return just(true);
        }
        let maybe_result: DirectHandle<JSObjectOrUndefined> = if matches!(type_, IndexedOrNamed::Indexed) {
            PropertyCallbackArguments::call_indexed_enumerator(args, (*this).isolate, interceptor)
        } else {
            PropertyCallbackArguments::call_named_enumerator(args, (*this).isolate, interceptor)
        };
        // An exception was thrown in the interceptor. Propagate.
        let isolate = (*this).isolate;
        if Isolate::has_exception(isolate) {
            return nothing_bool();
        }
        if is_undefined(maybe_result.deref_3().base) {
            return just(true);
        }
        let mut result = cast::<JSArray, JSObjectOrUndefined, _, DirectHandle<JSArray>>(maybe_result);
        // Request was successfully intercepted, so accept potential side effects
        // happened up to this point.
        if ((*this).filter & ONLY_ENUMERABLE) as i32 != 0
            && InterceptorInfo::has_query(interceptor.arrow().arrow().arrow())
        {
            // Create a new handle for the result object, since we are going to reuse
            // |args| object where |result| handle is currently located.
            result = direct_handle_tagged::<JSArray, Tagged<JSArray>>(result.deref(), (*this).isolate);
            return_nothing_if_not_successful!(Self::filter_for_enumerable_properties(
                this,
                args,
                interceptor,
                result,
                type_
            ));
        } else if not(Self::add_keys_js_array(
            this,
            result,
            if matches!(type_, IndexedOrNamed::Indexed) {
                AddKeyConversion::CONVERT_TO_ARRAY_INDEX
            } else {
                AddKeyConversion::DO_NOT_CONVERT
            },
        )) {
            return nothing_bool();
        }
        just(true)
    }

    pub unsafe fn collect_interceptor_keys(
        this: *mut Self,
        object: DirectHandle<JSObject>,
        type_: IndexedOrNamed,
    ) -> Maybe<bool> {
        if matches!(type_, IndexedOrNamed::Indexed) {
            if !JSObject::has_indexed_interceptor(object.arrow().arrow().arrow()) {
                return just(true);
            }
        } else if !JSObject::has_named_interceptor(object.arrow().arrow().arrow()) {
            return just(true);
        }
        let interceptor = DirectHandle::<InterceptorInfo>::with_object(
            if matches!(type_, IndexedOrNamed::Indexed) {
                JSObject::get_indexed_interceptor(object.arrow().arrow().arrow())
            } else {
                JSObject::get_named_interceptor(object.arrow().arrow().arrow())
            },
            (*this).isolate,
        );
        Self::collect_interceptor_keys_internal(this, object, interceptor, type_)
    }

    pub unsafe fn collect_own_element_indices(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        if ((*this).filter & SKIP_STRINGS) as i32 != 0 || (*this).skip_indices {
            return just(true);
        }
        let accessor = JSObject::get_elements_accessor(object.arrow().arrow().arrow());
        return_nothing_if_not_successful!(ElementsAccessor::collect_element_indices(accessor, object, this));
        Self::collect_interceptor_keys(this, object, IndexedOrNamed::Indexed)
    }
}

pub unsafe fn collect_own_property_names_internal<const SKIP_SYMBOLS: bool>(
    object: DirectHandle<JSObject>,
    keys: *mut KeyAccumulator,
    descs: DirectHandle<DescriptorArray>,
    start_index: i32,
    limit: i32,
) -> optional<i32> {
    let mut allow_gc = AllowGarbageCollection::new();
    let mut first_skipped: i32 = -1;
    let filter = KeyAccumulator::filter(keys);
    let mode = KeyAccumulator::mode(keys);
    let mut range = InternalIndexRange::with_max(start_index as usize, limit as usize);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let mut is_shadowing_key = false;
            let details = DescriptorArray::get_details(descs.arrow().arrow().arrow(), i);
            if (details.attributes() & filter) != 0 {
                if matches!(mode, KeyCollectionMode::IncludePrototypes) {
                    is_shadowing_key = true;
                } else {
                    break 'next;
                }
            }
            let key = DescriptorArray::get_key(descs.arrow().arrow().arrow(), i);
            if SKIP_SYMBOLS == is_symbol_heap_object(key.base) {
                if first_skipped == -1 {
                    first_skipped = i.as_int();
                }
                break 'next;
            }
            if Object::filter_key(TaggedObject::from_tagged_impl(key.base.base), KeyAccumulator::filter(keys)) {
                break 'next;
            }
            if is_shadowing_key {
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::add_shadowing_key_tagged(
                    keys,
                    TaggedObject::from_tagged_impl(key.base.base),
                    &raw mut allow_gc,
                );
            } else if !matches!(
                KeyAccumulator::add_key(
                    keys,
                    TaggedObject::from_tagged_impl(key.base.base),
                    AddKeyConversion::DO_NOT_CONVERT
                ),
                ExceptionStatus::Success
            ) {
                return optional::<i32>::new_2();
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    optional::from_value(first_skipped)
}

/// Logic shared between different specializations of copy_enum_keys_to.
pub unsafe fn common_copy_enum_keys_to<Dictionary: Copy, T: Copy, const N: i32, const M: i32, U: Copy>(
    isolate: *mut Isolate,
    dictionary: DirectHandle<Dictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) where
    U: Unwrap,
    dictionary::Dictionary<Dictionary, T>: DetailsAt,
{
    // DCHECK_IMPLIES(mode != KeyCollectionMode::OwnOnly, accumulator != nullptr);
    let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        storage.arrow().arrow().arrow() as *const FixedArrayBase
    ));
    let mut properties: u32 = 0;
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let mut allow_gc = AllowGarbageCollection::new();
    let mut range = HashTableBase::iterate_entries(dictionary.arrow().arrow().arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    'outer: while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let mut key = TaggedObject::new();
            if !HashTable::to_key_read_only_roots::<N, M, U>(
                dictionary.arrow().arrow().arrow() as *mut HashTable<Dictionary, T>,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            let mut is_shadowing_key = false;
            if is_symbol(key) {
                break 'next;
            }
            let details = <dictionary::Dictionary<Dictionary, T> as DetailsAt>::details_at(
                dictionary.arrow().arrow().arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                i,
            );
            if details.is_dont_enum() {
                if matches!(mode, KeyCollectionMode::IncludePrototypes) {
                    is_shadowing_key = true;
                } else {
                    break 'next;
                }
            }
            if is_shadowing_key {
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::add_shadowing_key_tagged(accumulator, key, &raw mut allow_gc);
                break 'next;
            } else if IS_ORDERED_DICTIONARY_TYPE {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    properties,
                    TaggedObject::from_tagged_impl(cast::<Name, Object, _, Tagged<Name>>(key).base.base),
                    DEFAULT_MODE,
                );
            } else {
                // If the dictionary does not store elements in enumeration order,
                // we need to sort it afterwards in copy_enum_keys_to. To enable this we
                // need to store indices at this point, rather than the values at the
                // given indices.
                <TaggedArrayBase<FixedArray, Object>>::set(
                    storage.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    properties,
                    Smi::from_int(i.as_int()),
                );
            }
            properties = properties.wrapping_add(1);
            if matches!(mode, KeyCollectionMode::OwnOnly) && properties == length {
                break 'outer;
            }
        }
        InternalIndex::inc(&raw mut begin);
    }
    check_eq_2!(length, properties, c"length == properties");
}

pub trait NameAt: Sized {
    unsafe fn name_at(this: *mut Self, entry: InternalIndex) -> Tagged<Name>;
}

/// Copies enumerable keys to preallocated fixed array.
/// Does not throw for uninitialized exports in module namespace objects, so
/// this has to be checked separately.
pub unsafe fn copy_enum_keys_to<Dictionary: Copy, T: Copy, const N: i32, const M: i32, U: Copy>(
    isolate: *mut Isolate,
    dictionary: DirectHandle<Dictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
) where
    U: Unwrap,
    dictionary::Dictionary<Dictionary, T>: DetailsAt,
    Dictionary: NameAt,
{
    common_copy_enum_keys_to::<_, T, N, M, U>(isolate, dictionary, storage, mode, accumulator);
    let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
        storage.arrow().arrow().arrow() as *const FixedArrayBase
    ));
    let raw_dictionary = dictionary.deref();
    let raw_storage = storage.deref();
    let cmp = EnumIndexComparator::new(raw_dictionary);
    // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
    // store operations that are safe for concurrent marking.
    let start = AtomicSlot::from_compressed_object_slot(TaggedArrayBase::raw_field_of_first_element::<_, MainCage>(
        storage.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
    ));
    sort_with_comp::<_, _, AtomicSlot, _, T, UnwrapIterImplFalse<AtomicSlot>>(
        start,
        start.base.add::<{ SLOT_DATA_SIZE_U32 }>(length),
        cmp,
    );
    for i in 0..length {
        let index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            raw_storage.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i,
        )) as usize);
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            raw_storage.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            i,
            TaggedObject::from_tagged_impl(<Dictionary as NameAt>::name_at(raw_dictionary.arrow(), index).base.base),
            DEFAULT_MODE,
        );
    }
}

pub unsafe fn get_own_enum_property_dictionary_keys<T: Copy, U: Copy, const N: i32, const M: i32, V: Copy>(
    isolate: *mut Isolate,
    mode: KeyCollectionMode,
    accumulator: *mut KeyAccumulator,
    object: DirectHandle<JSObject>,
    raw_dictionary: Tagged<T>,
) -> Handle<FixedArray>
where
    V: Unwrap,
    Dictionary<T, U>: DetailsAt,
    T: NameAt,
{
    let dictionary = DirectHandle::with_object(raw_dictionary, isolate);
    if HashTableBase::number_of_elements(dictionary.arrow().arrow().arrow() as *const HashTableBase) == 0 {
        return FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
    }
    let length = Dictionary::<T, U>::number_of_enumerable_properties::<N, M, V>(
        dictionary.arrow().arrow().arrow() as *mut Dictionary<T, U>
    );
    let storage = FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length as u32,
        AllocationType::Young,
        AllocationHint::new(),
    );
    copy_enum_keys_to::<_, U, N, M, V>(isolate, dictionary, DirectHandle::from_handle(storage), mode, accumulator);
    storage
}

/// Collect the keys from |dictionary| into |keys|, in ascending chronological
/// order of property creation.
pub unsafe fn collect_keys_from_dictionary<Dictionary: Copy, T: Copy, const N: i32, const M: i32, U: Copy>(
    dictionary: DirectHandle<Dictionary>,
    keys: *mut KeyAccumulator,
) -> ExceptionStatus
where
    U: Unwrap,
    dictionary::Dictionary<Dictionary, T>: DetailsAt,
    Dictionary: NameAt,
{
    let isolate = KeyAccumulator::isolate(keys);
    let roots = ReadOnlyRoots::from_isolate(isolate);
    // TODO(jkummerow): Consider using a std::unique_ptr<InternalIndex[]> instead.
    let array = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        HashTableBase::number_of_elements(dictionary.arrow().arrow().arrow() as *const HashTableBase),
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut array_size: i32 = 0;
    let filter = KeyAccumulator::filter(keys);
    // Handle enumerable strings in copy_enum_keys_to.
    // DCHECK_NE(keys->filter(), ENUMERABLE_STRINGS);
    let mut range = HashTableBase::iterate_entries(dictionary.arrow().arrow().arrow() as *const HashTableBase);
    let mut begin = InternalIndexRange::begin(&raw mut range);
    let end = InternalIndexRange::end(&raw mut range);
    while begin.ne(end) {
        'next: {
            let i = InternalIndex::deref(&raw mut begin);
            let mut key = TaggedObject::new();
            let raw_dictionary = dictionary.deref();
            if !HashTable::to_key_read_only_roots::<N, M, U>(
                raw_dictionary.arrow() as *mut HashTable<Dictionary, T>,
                roots,
                i,
                &raw mut key,
            ) {
                break 'next;
            }
            if Object::filter_key(key, filter) {
                break 'next;
            }
            let details = <dictionary::Dictionary<Dictionary, T> as DetailsAt>::details_at(
                raw_dictionary.arrow() as *mut dictionary::Dictionary<Dictionary, T>,
                i,
            );
            if (details.attributes() & filter) != 0 {
                let mut gc = AllowGarbageCollection::new();
                // This might allocate, but {key} is not used afterwards.
                KeyAccumulator::add_shadowing_key_tagged(keys, key, &raw mut gc);
                break 'next;
            }
            // TODO(emrich): consider storing keys instead of indices into the array
            // in case of ordered dictionary type.
            <TaggedArrayBase<FixedArray, Object>>::set(
                array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                array_size as u32,
                Smi::from_int(i.as_int()),
            );
            array_size = array_size.wrapping_add(1);
        }
        InternalIndex::inc(&raw mut begin);
    }
    if !IS_ORDERED_DICTIONARY_TYPE {
        // Sorting only needed if it's an unordered dictionary,
        // otherwise we traversed elements in insertion order

        let cmp = EnumIndexComparator::new(dictionary.deref());
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start =
            AtomicSlot::from_compressed_object_slot(TaggedArrayBase::raw_field_of_first_element::<_, MainCage>(
                array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            ));
        sort_with_comp::<_, _, AtomicSlot, _, T, UnwrapIterImplFalse<AtomicSlot>>(
            start,
            start.base.add::<{ SLOT_DATA_SIZE_U32 }>(array_size as u32),
            cmp,
        );
    }
    let mut has_seen_symbol = false;
    for i in 0..array_size {
        let index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i as u32,
        )) as usize);
        let mut key = TaggedObject::from_tagged_impl(
            <Dictionary as NameAt>::name_at(dictionary.arrow().arrow().arrow(), index).base.base,
        );
        if is_symbol(key) {
            has_seen_symbol = true;
            continue;
        }
        let status = KeyAccumulator::add_key(keys, key, AddKeyConversion::DO_NOT_CONVERT);
        if not(status) {
            return status;
        }
    }
    if has_seen_symbol {
        for i in 0..array_size {
            let index = InternalIndex::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
                array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i as u32,
            )) as usize);
            let mut key = TaggedObject::from_tagged_impl(
                <Dictionary as NameAt>::name_at(dictionary.arrow().arrow().arrow(), index).base.base,
            );
            if !is_symbol(key) {
                continue;
            }
            let status = KeyAccumulator::add_key(keys, key, AddKeyConversion::DO_NOT_CONVERT);
            if not(status) {
                return status;
            }
        }
    }
    ExceptionStatus::Success
}

impl KeyAccumulator {
    pub unsafe fn collect_own_property_names(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        if (*this).filter == ENUMERABLE_STRINGS {
            let mut is_from_enum_cache = false;
            let enum_keys: DirectHandle<FixedArray>;
            if JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver) {
                enum_keys = DirectHandle::from_handle(Self::get_own_enum_property_keys(
                    (*this).isolate,
                    object,
                    &raw mut is_from_enum_cache,
                ));
                // If the number of properties equals the length of enumerable properties
                // we do not have to filter out non-enumerable ones
                let map = HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject);
                let nof_descriptors = Map::number_of_own_descriptors(map.arrow());
                if *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    enum_keys.arrow().arrow().arrow() as *const FixedArrayBase
                )) != nof_descriptors as u32
                {
                    if Map::prototype(map.arrow()).base.base.ne(ReadOnlyRoots::from_isolate((*this).isolate)
                        .null_value()
                        .base
                        .base
                        .base)
                    {
                        let mut allow_gc = AllowGarbageCollection::new();
                        let descs = DirectHandle::with_object(Map::instance_descriptors(map.arrow()), (*this).isolate);
                        let mut range = InternalIndexRange::new(nof_descriptors as usize);
                        let mut begin = InternalIndexRange::begin(&raw mut range);
                        let end = InternalIndexRange::end(&raw mut range);
                        while begin.ne(end) {
                            'next: {
                                let i = InternalIndex::deref(&raw mut begin);
                                let details = DescriptorArray::get_details(descs.arrow().arrow().arrow(), i);
                                if !details.is_dont_enum() {
                                    break 'next;
                                }
                                Self::add_shadowing_key_tagged(
                                    this,
                                    TaggedObject::from_tagged_impl(
                                        DescriptorArray::get_key(descs.arrow().arrow().arrow(), i).base.base,
                                    ),
                                    &raw mut allow_gc,
                                );
                            }
                            InternalIndex::inc(&raw mut begin);
                        }
                    }
                }
            } else if is_js_global_object_heap_object(object.deref().base) {
                enum_keys = DirectHandle::from_handle(get_own_enum_property_dictionary_keys::<
                    _,
                    GlobalDictionaryShape,
                    { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                    GlobalDictionaryShape,
                >(
                    (*this).isolate,
                    (*this).mode,
                    this,
                    object,
                    JSGlobalObject::global_dictionary(
                        cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object.deref()).arrow(),
                        ACQUIRE_LOAD,
                    ),
                ));
            } else {
                enum_keys = DirectHandle::from_handle(get_own_enum_property_dictionary_keys::<
                    _,
                    NameDictionaryShape,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    BaseShape<DirectHandle<Name>>,
                >(
                    (*this).isolate,
                    (*this).mode,
                    this,
                    object,
                    JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
                ));
            }
            if is_js_module_namespace_heap_object(object.deref().base) {
                // Simulate [[GetOwnProperty]] for establishing enumerability, which
                // throws for uninitialized exports.
                let enum_keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    enum_keys.arrow().arrow().arrow() as *const FixedArrayBase,
                ));
                for i in 0..enum_keys_len {
                    let key = DirectHandle::with_object(
                        cast::<String, Object, _, Tagged<String>>(<TaggedArrayBase<FixedArray, Object>>::get(
                            enum_keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        )),
                        (*this).isolate,
                    );
                    if JSModuleNamespace::get_export(
                        cast::<JSModuleNamespace, JSObject, _, DirectHandle<JSModuleNamespace>>(object)
                            .arrow()
                            .arrow()
                            .arrow(),
                        Self::isolate(this),
                        key,
                    )
                    .is_null()
                    {
                        return nothing_bool();
                    }
                }
            }
            // This won't leak the enum cache FixedArray even if is_from_enum_cache is
            // true.
            return_nothing_if_not_successful!(Self::add_keys(this, enum_keys, AddKeyConversion::DO_NOT_CONVERT));
        } else if JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver) {
            let limit = Map::number_of_own_descriptors(
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow(),
            );
            let descs = DirectHandle::with_object(
                Map::instance_descriptors(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
                (*this).isolate,
            );
            // First collect the strings,
            let mut first_symbol = collect_own_property_names_internal::<true>(object, this, descs, 0, limit);
            // then the symbols.
            if !first_symbol.to_bool() {
                return nothing_bool();
            }
            if *optional::value_mut(&raw mut first_symbol) != -1 {
                if !collect_own_property_names_internal::<false>(
                    object,
                    this,
                    descs,
                    *optional::value_mut(&raw mut first_symbol),
                    limit,
                )
                .to_bool()
                {
                    return nothing_bool();
                }
            }
        } else if is_js_global_object_heap_object(object.deref().base) {
            return_nothing_if_not_successful!(collect_keys_from_dictionary::<
                _,
                GlobalDictionaryShape,
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                GlobalDictionaryShape,
            >(
                direct_handle_tagged::<GlobalDictionary, Tagged<GlobalDictionary>>(
                    JSGlobalObject::global_dictionary(
                        cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object.deref()).arrow(),
                        ACQUIRE_LOAD
                    ),
                    (*this).isolate
                ),
                this
            ));
        } else if not(collect_keys_from_dictionary::<
            _,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            BaseShape<DirectHandle<Name>>,
        >(
            direct_handle_tagged::<NameDictionary, Tagged<NameDictionary>>(
                JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
                (*this).isolate,
            ),
            this,
        )) {
            return nothing_bool();
        }
        // Add the property keys from the interceptor.
        Self::collect_interceptor_keys(this, object, IndexedOrNamed::Named)
    }

    pub unsafe fn collect_private_names(this: *mut Self, object: DirectHandle<JSObject>) -> ExceptionStatus {
        rt::dcheck!(matches!((*this).mode, KeyCollectionMode::OwnOnly));
        if JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver) {
            let limit = Map::number_of_own_descriptors(
                HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow(),
            );
            let descs = DirectHandle::with_object(
                Map::instance_descriptors(HeapObject::map(object.arrow().arrow().arrow() as *const HeapObject).arrow()),
                (*this).isolate,
            );
            collect_own_property_names_internal::<false>(object, this, descs, 0, limit);
        } else if is_js_global_object_heap_object(object.deref().base) {
            let status_enum_result = collect_keys_from_dictionary::<
                _,
                GlobalDictionaryShape,
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                GlobalDictionaryShape,
            >(
                direct_handle_tagged::<GlobalDictionary, Tagged<GlobalDictionary>>(
                    JSGlobalObject::global_dictionary(
                        cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object.deref()).arrow(),
                        ACQUIRE_LOAD,
                    ),
                    (*this).isolate,
                ),
                this,
            );
            if not(status_enum_result) {
                return status_enum_result;
            }
        } else {
            let status_enum_result = collect_keys_from_dictionary::<
                _,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                BaseShape<DirectHandle<Name>>,
            >(
                direct_handle_tagged::<NameDictionary, Tagged<NameDictionary>>(
                    JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
                    (*this).isolate,
                ),
                this,
            );
            if not(status_enum_result) {
                return status_enum_result;
            }
        }
        ExceptionStatus::Success
    }

    pub unsafe fn collect_access_check_interceptor_keys(
        this: *mut Self,
        access_check_info: DirectHandle<AccessCheckInfo>,
        object: DirectHandle<JSObject>,
    ) -> Maybe<bool> {
        if !(*this).skip_indices {
            if Self::collect_interceptor_keys_internal(
                this,
                object,
                direct_handle_tagged::<InterceptorInfo, Tagged<InterceptorInfo>>(
                    cast::<InterceptorInfo, Union3<Smi, InterceptorInfo, Undefined>, _, Tagged<InterceptorInfo>>(
                        AccessCheckInfo::indexed_interceptor(access_check_info.arrow().arrow().arrow()),
                    ),
                    (*this).isolate,
                ),
                IndexedOrNamed::Indexed,
            )
            .is_empty()
            {
                return nothing_bool();
            }
        }
        if Self::collect_interceptor_keys_internal(
            this,
            object,
            direct_handle_tagged::<InterceptorInfo, Tagged<InterceptorInfo>>(
                cast::<InterceptorInfo, Union3<Smi, InterceptorInfo, Undefined>, _, Tagged<InterceptorInfo>>(
                    AccessCheckInfo::named_interceptor(access_check_info.arrow().arrow().arrow()),
                ),
                (*this).isolate,
            ),
            IndexedOrNamed::Named,
        )
        .is_empty()
        {
            return nothing_bool();
        }
        just(true)
    }

    /// Returns |true| on success, |false| if prototype walking should be stopped,
    /// |nothing| if an exception was thrown.
    pub unsafe fn collect_own_keys(this: *mut Self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        // Check access rights if required.
        if is_access_check_needed_heap_object(object.deref().base)
            && !Isolate::may_access(
                (*this).isolate,
                DirectHandle::from_handle(Isolate::native_context((*this).isolate)),
                object,
            )
        {
            // The cross-origin spec says that [[Enumerate]] shall return an empty
            // iterator when it doesn't have access...
            if matches!((*this).mode, KeyCollectionMode::IncludePrototypes) {
                return just(false);
            }
            // ...whereas [[own_property_keys]] shall return allowlisted properties.
            rt::dcheck!(matches!((*this).mode, KeyCollectionMode::OwnOnly));
            let mut access_check_info = DirectHandle::<AccessCheckInfo>::new();
            let maybe_info = AccessCheckInfo::get((*this).isolate, object);
            if !maybe_info.base.is_null() {
                access_check_info =
                    direct_handle_tagged::<AccessCheckInfo, Tagged<AccessCheckInfo>>(maybe_info, (*this).isolate);
            }
            // We always have both kinds of interceptors or none.
            if !access_check_info.is_null()
                && AccessCheckInfo::named_interceptor(access_check_info.arrow().arrow().arrow())
                    .base
                    .base
                    .ne(TaggedObject::new().base)
            {
                maybe_return!(
                    Self::collect_access_check_interceptor_keys(this, access_check_info, object),
                    nothing_bool()
                );
            }
            return just(false);
        }
        if ((*this).filter & PRIVATE_NAMES_ONLY) as i32 != 0 {
            return_nothing_if_not_successful!(Self::collect_private_names(this, object));
            return just(true);
        }
        if is_js_deferred_module_namespace_heap_object(object.deref().base) {
            let ns = cast::<JSDeferredModuleNamespace, JSObject, _, DirectHandle<JSDeferredModuleNamespace>>(object);
            if !matches!(
                Module::status(
                    JSModuleNamespace::module(ns.arrow().arrow().arrow() as *const JSModuleNamespace).arrow()
                ),
                ModuleStatus::Evaluated
            ) {
                JSDeferredModuleNamespace::evaluate_module_sync((*this).isolate, ns);
                let isolate = (*this).isolate;
                if Isolate::has_exception(isolate) {
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
            }
        }
        if (*this).may_have_elements {
            maybe_return!(Self::collect_own_element_indices(this, object), nothing_bool());
        }
        maybe_return!(Self::collect_own_property_names(this, object), nothing_bool());
        just(true)
    }

    /// Might return directly the object's enum_cache, copy the result before using
    /// as an elements backing store for a JSObject.
    /// Does not throw for uninitialized exports in module namespace objects, so
    /// this has to be checked separately.
    pub unsafe fn get_own_enum_property_keys(
        isolate: *mut Isolate,
        object: DirectHandle<JSObject>,
        is_from_enum_cache: *mut bool,
    ) -> Handle<FixedArray> {
        if JSReceiver::has_fast_properties(object.arrow().arrow().arrow() as *const JSReceiver) {
            get_fast_enum_property_keys(isolate, object, is_from_enum_cache)
        } else if is_js_global_object_heap_object(object.deref().base) {
            get_own_enum_property_dictionary_keys::<
                _,
                GlobalDictionaryShape,
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                GlobalDictionaryShape,
            >(
                isolate,
                KeyCollectionMode::OwnOnly,
                ptr::null_mut(),
                object,
                JSGlobalObject::global_dictionary(
                    cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object.deref()).arrow(),
                    ACQUIRE_LOAD,
                ),
            )
        } else {
            get_own_enum_property_dictionary_keys::<
                _,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                BaseShape<DirectHandle<Name>>,
            >(
                isolate,
                KeyCollectionMode::OwnOnly,
                ptr::null_mut(),
                object,
                JSReceiver::property_dictionary(object.arrow().arrow().arrow() as *const JSReceiver),
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameComparator {
    pub isolate: *mut Isolate,
}

impl NameComparator {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self { Self { isolate } }

    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: DirectHandle<Name>, key2: DirectHandle<Name>) -> bool {
        Name::equals_isolate(self.isolate, key1, key2)
    }
}

impl KeyAccumulator {
    /// https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-ownpropertykeys
    /// Returns |true| on success, |nothing| in case of exception.
    pub unsafe fn collect_own_js_proxy_keys(
        this: *mut Self,
        receiver: DirectHandle<JSReceiver>,
        proxy: DirectHandle<JSProxy>,
    ) -> Maybe<bool> {
        stack_check!((*this).isolate, nothing_bool());
        if (*this).filter == PRIVATE_NAMES_ONLY {
            return_nothing_if_not_successful!(collect_keys_from_dictionary::<
                _,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                BaseShape<DirectHandle<Name>>,
            >(
                direct_handle_tagged::<NameDictionary, Tagged<NameDictionary>>(
                    JSReceiver::property_dictionary(proxy.arrow().arrow().arrow() as *const JSReceiver),
                    (*this).isolate
                ),
                this
            ));
            return just(true);
        }
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object>::with_object_object(
            TaggedObject::from_tagged_impl(JSProxy::handler(proxy.arrow().arrow().arrow()).base.base),
            (*this).isolate,
        );
        // 2. If handler is null, throw a TypeError exception.
        // 3. Assert: Type(handler) is Object.
        if JSProxy::is_revoked(proxy.arrow().arrow().arrow()) {
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_internalized_string(
                        Isolate::factory((*this).isolate),
                        MessageTemplate::ProxyRevoked,
                        FactoryBase::own_keys_string::<Isolate>(
                            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                ptr::null_mut(),
                false,
            );
            return nothing_bool();
        }
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = DirectHandle::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(JSProxy::target(proxy.arrow().arrow().arrow())),
            (*this).isolate,
        );
        // 5. Let trap be ? GetMethod(handler, "ownKeys").
        let mut trap = DirectHandle::<Object>::new();
        if !Object::get_method(
            (*this).isolate,
            cast::<JSReceiver, Object, _, _>(handler),
            DirectHandle::from_handle_internalized_string(FactoryBase::own_keys_string::<Isolate>(Isolate::factory(
                (*this).isolate,
            )
                as *mut FactoryBase<Factory>)),
        )
        .to(&raw mut trap)
        {
            rt::dcheck!(Isolate::has_exception((*this).isolate));
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 6. If trap is undefined, then
        if is_undefined_object(trap.deref_object()) {
            // 6a. Return target.[[OwnPropertyKeys]]().
            return Self::collect_own_js_proxy_target_keys(this, proxy, target);
        }
        // 7. Let trapResultArray be Call(trap, handler, «target»).
        let mut trap_result_array = DirectHandle::<Object>::new();
        let mut args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_direct_handle_js_receiver(target)];
        if !Execution::call((*this).isolate, trap, handler, vector_of_array_ref(&raw mut args).to_vector())
            .to_direct_handle(&raw mut trap_result_array)
        {
            rt::dcheck!(Isolate::has_exception((*this).isolate));
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 8. Let trapResult be ? CreateListFromArrayLike(trapResultArray,
        //    «String, Symbol»).
        let mut trap_result = DirectHandle::<FixedArray>::new();
        if !Object::create_list_from_array_like((*this).isolate, trap_result_array, ElementTypes::StringAndSymbol)
            .to(&raw mut trap_result)
        {
            rt::dcheck!(Isolate::has_exception((*this).isolate));
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 9. If trapResult contains any duplicate entries, throw a TypeError
        // exception. Combine with step 18
        // 18. Let uncheckedResultKeys be a new List which is a copy of trapResult.
        rt::object!(set_zone = Zone::construct(Isolate::allocator((*this).isolate), c"CollectOwnJSProxyKeys".as_ptr()));
        let present: i32 = 1;
        let gone: i32 = 0;
        rt::local!(
            unchecked_result_keys = TemplateHashMapImplNameComparator::construct_with_initial_capacity(
                DEFAULT_HASH_MAP_CAPACITY,
                NameComparator::new((*this).isolate),
                ZoneAllocationPolicy::with_zone(set_zone)
            )
        );
        let mut unchecked_result_keys_size: i32 = 0;
        let trap_result_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            trap_result.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..trap_result_len {
            let key = Handle::with_object(
                cast::<Name, Object, _, Tagged<Name>>(<TaggedArrayBase<FixedArray, Object>>::get(
                    trap_result.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )),
                (*this).isolate,
            );
            let entry = TemplateHashMapImplNameComparator::lookup_or_insert(
                unchecked_result_keys,
                &raw const key,
                Name::ensure_hash(key.arrow().arrow()),
            );
            if (*entry).value != present {
                (*entry).value = present;
                unchecked_result_keys_size = unchecked_result_keys_size.wrapping_add(1);
            } else {
                // found dupes, throw exception
                Isolate::throw(
                    (*this).isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error(
                            Isolate::factory((*this).isolate),
                            MessageTemplate::ProxyOwnKeysDuplicateEntries,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    ptr::null_mut(),
                    false,
                );
                return nothing_bool();
            }
        }
        // 10. Let extensibleTarget be ? IsExtensible(target).
        let maybe_extensible = JSReceiver::is_extensible((*this).isolate, target);
        maybe_return!(maybe_extensible, nothing_bool());
        let extensible_target = Maybe::from_just(&raw const maybe_extensible);
        // 11. Let targetKeys be ? target.[[OwnPropertyKeys]]().
        let mut target_keys = DirectHandle::<FixedArray>::new();
        if !JSReceiver::own_property_keys((*this).isolate, target).to(&raw mut target_keys) {
            rt::dcheck!(Isolate::has_exception((*this).isolate));
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 12, 13. (Assert)
        // 14. Let targetConfigurableKeys be an empty List.
        // To save memory, we're reusing target_keys and will modify it in-place.
        let target_configurable_keys = target_keys;
        // 15. Let targetNonconfigurableKeys be an empty List.
        let target_keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            target_keys.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let target_nonconfigurable_keys = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            target_keys_len,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let mut nonconfigurable_keys_length: u32 = 0;
        // 16. Repeat, for each element key of targetKeys:
        for i in 0..target_keys_len {
            // 16a. Let desc be ? target.[[GetOwnProperty]](key).
            let mut desc = PropertyDescriptor::new();
            let found = JSReceiver::get_own_property_descriptor_isolate(
                (*this).isolate,
                target,
                direct_handle_tagged::<Object, TaggedObject>(
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        target_keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    (*this).isolate,
                ),
                &raw mut desc,
            );
            maybe_return!(found, nothing_bool());
            // 16b. If desc is not undefined and desc.[[Configurable]] is false, then
            if Maybe::from_just(&raw const found) && !PropertyDescriptor::configurable(&raw const desc) {
                // 16b i. Append key as an element of targetNonconfigurableKeys.
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    target_nonconfigurable_keys.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    nonconfigurable_keys_length,
                    <TaggedArrayBase<FixedArray, Object>>::get(
                        target_keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        i,
                    ),
                    DEFAULT_MODE,
                );
                nonconfigurable_keys_length = nonconfigurable_keys_length.wrapping_add(1);
                // The key was moved, null it out in the original list.
                <TaggedArrayBase<FixedArray, Object>>::set(
                    target_keys.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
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
            return Self::add_keys_from_js_proxy(this, proxy, trap_result);
        }
        // 18. (Done in step 9)
        // 19. Repeat, for each key that is an element of targetNonconfigurableKeys:
        for i in 0..nonconfigurable_keys_length {
            let raw_key = <TaggedArrayBase<FixedArray, Object>>::get(
                target_nonconfigurable_keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            );
            let key = Handle::with_object(cast::<Name, Object, _, Tagged<Name>>(raw_key), (*this).isolate);
            // 19a. If key is not an element of uncheckedResultKeys, throw a
            //      type_error exception.
            let found = TemplateHashMapImplNameComparator::lookup_2(
                unchecked_result_keys,
                &raw const key,
                Name::hash(key.arrow().arrow()),
            );
            if found.is_null() || (*found).value == gone {
                Isolate::throw(
                    (*this).isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_name_handle(
                            Isolate::factory((*this).isolate),
                            MessageTemplate::ProxyOwnKeysMissing,
                            key,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    ptr::null_mut(),
                    false,
                );
                return nothing_bool();
            }
            // 19b. Remove key from uncheckedResultKeys.
            (*found).value = gone;
            unchecked_result_keys_size = unchecked_result_keys_size.wrapping_sub(1);
        }
        // 20. If extensibleTarget is true, return trapResult.
        if extensible_target {
            return Self::add_keys_from_js_proxy(this, proxy, trap_result);
        }
        // 21. Repeat, for each key that is an element of targetConfigurableKeys:
        let target_configurable_keys_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            target_configurable_keys.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        for i in 0..target_configurable_keys_len {
            let raw_key = <TaggedArrayBase<FixedArray, Object>>::get(
                target_configurable_keys.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                i,
            );
            if is_smi_object(raw_key) {
                // Zapped entry, was nonconfigurable.
                continue;
            }
            let key = Handle::with_object(cast::<Name, Object, _, Tagged<Name>>(raw_key), (*this).isolate);
            // 21a. If key is not an element of uncheckedResultKeys, throw a
            //      type_error exception.
            let found = TemplateHashMapImplNameComparator::lookup_2(
                unchecked_result_keys,
                &raw const key,
                Name::hash(key.arrow().arrow()),
            );
            if found.is_null() || (*found).value == gone {
                Isolate::throw(
                    (*this).isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_name_handle(
                            Isolate::factory((*this).isolate),
                            MessageTemplate::ProxyOwnKeysMissing,
                            key,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    ptr::null_mut(),
                    false,
                );
                return nothing_bool();
            }
            // 21b. Remove key from uncheckedResultKeys.
            (*found).value = gone;
            unchecked_result_keys_size = unchecked_result_keys_size.wrapping_sub(1);
        }
        // 22. If uncheckedResultKeys is not empty, throw a TypeError exception.
        if unchecked_result_keys_size != 0 {
            rt::dcheck!(unchecked_result_keys_size > 0);
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error(
                        Isolate::factory((*this).isolate),
                        MessageTemplate::ProxyOwnKeysNonExtensible,
                    )
                    .deref()
                    .base
                    .base,
                ),
                ptr::null_mut(),
                false,
            );
            return nothing_bool();
        }
        // 23. Return trapResult.
        Self::add_keys_from_js_proxy(this, proxy, trap_result)
    }

    pub unsafe fn collect_own_js_proxy_target_keys(
        this: *mut Self,
        proxy: DirectHandle<JSProxy>,
        target: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // TODO(cbruni): avoid creating another KeyAccumulator
        let mut keys = DirectHandle::<FixedArray>::new();
        if !Self::get_keys_isolate(
            (*this).isolate,
            target,
            KeyCollectionMode::OwnOnly,
            ALL_PROPERTIES,
            GetKeysConversion::ConvertToString,
            (*this).is_for_in,
            (*this).skip_indices,
        )
        .to_direct_handle(&raw mut keys)
        {
            rt::dcheck!(Isolate::has_exception((*this).isolate));
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        let result = Self::add_keys_from_js_proxy(this, proxy, keys);
        result
    }
}
