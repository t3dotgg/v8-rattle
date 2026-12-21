// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/keys.cc, src/objects/keys.h

use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, nothing};
use crate::lib::algorithm::{UnwrapIterImplFalse, sort_with_comp};
use crate::lib::optional::optional_2;
use crate::src::api::api_arguments::PropertyCallbackArguments;
use crate::src::base::hashmap::{DEFAULT_HASH_MAP_CAPACITY, TemplateHashMapImplNameComparator};
use crate::src::base::logging::{check, check_eq};
use crate::src::base::vector::vector_of_2;
use crate::src::common::assert_scope::AllowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationHint, AllocationType, ExceptionStatus, MinimumCapacity, WhereToStart, not,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception_3, assign_return_on_exception_5, maybe_return, stack_check,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::objects::{dictionary, property_details};
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo, get_holder_for_api};
use crate::src::objects::casting::cast;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    DetailsAt, Dictionary, EnumIndexComparator, GlobalDictionary, GlobalDictionaryShape, IS_ORDERED_DICTIONARY_TYPE,
    NameDictionary, NameDictionaryShape,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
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
use crate::src::objects::module::{JSDeferredModuleNamespace, JSModuleNamespace, ModuleStatus};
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
use crate::src::objects::slots_atomic::AtomicSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnionFixedArray};
use crate::src::objects::union::{JSObjectOrUndefined, JSPrototype, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use rt::{Place as _, Ptr, Text as _};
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
    pub isolate: Ptr<Isolate>,
    pub keys: Handle_2<OrderedHashSet>,
    pub first_prototype_map: DirectHandle<Map>,
    pub receiver: DirectHandle<JSReceiver>,
    pub last_non_empty_prototype: DirectHandle<JSReceiver>,
    pub shadowing_keys: Handle_2<ObjectHashSet>,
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
    pub unsafe fn new(isolate: Ptr<Isolate>, mode: KeyCollectionMode, filter: PropertyFilter) -> Self {
        Self {
            isolate,
            keys: Handle_2::new(),
            first_prototype_map: DirectHandle::new(),
            receiver: DirectHandle::new(),
            last_non_empty_prototype: DirectHandle::new(),
            shadowing_keys: Handle_2::new(),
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
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    /// Filter keys based on their property descriptors.
    #[inline]
    pub unsafe fn filter(&self) -> PropertyFilter { self.filter }

    /// The collection mode defines whether we collect the keys from the prototype
    /// chain or only look at the receiver.
    #[inline]
    pub unsafe fn mode(&self) -> KeyCollectionMode { self.mode }

    #[inline]
    pub unsafe fn set_skip_indices(&self, value: bool) { self.m().skip_indices = value; }

    /// In case of for-in loops we have to treat JSProxy keys differently and
    /// deduplicate them. Additionally we convert JSProxy keys back to array
    /// indices.
    #[inline]
    pub unsafe fn set_is_for_in(&self, value: bool) { self.m().is_for_in = value; }

    #[inline]
    pub unsafe fn set_first_prototype_map(&self, value: DirectHandle<Map>) { self.m().first_prototype_map = value; }

    #[inline]
    pub unsafe fn set_try_prototype_info_cache(&self, value: bool) { self.m().try_prototype_info_cache = value; }

    #[inline]
    pub unsafe fn set_receiver(&self, object: DirectHandle<JSReceiver>) { self.m().receiver = object; }

    /// The last_non_empty_prototype is used to limit the prototypes for which
    /// we have to keep track of non-enumerable keys that can shadow keys
    /// repeated on the prototype chain.
    #[inline]
    pub unsafe fn set_last_non_empty_prototype(&self, object: DirectHandle<JSReceiver>) {
        self.m().last_non_empty_prototype = object;
    }

    #[inline]
    pub unsafe fn set_may_have_elements(&self, value: bool) { self.m().may_have_elements = value; }
}

/// The FastKeyAccumulator handles the cases where there are no elements on the
/// prototype chain and forwards the complex/slow cases to the normal
/// KeyAccumulator. This significantly speeds up the cases where the OWN_ONLY
/// case where we do not have to walk the prototype chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastKeyAccumulator {
    pub isolate: Ptr<Isolate>,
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
        &self,
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        mode: KeyCollectionMode,
        filter: PropertyFilter,
        is_for_in: bool,
        skip_indices: bool,
    ) {
        self.m().isolate = isolate;
        self.m().receiver = receiver;
        self.m().first_prototype_map = <DirectHandle<Map>>::new();
        self.m().first_prototype = <DirectHandle<JSReceiver>>::new();
        self.m().last_non_empty_prototype = <DirectHandle<JSReceiver>>::new();
        self.m().mode = mode;
        self.m().filter = filter;
        self.m().is_for_in = is_for_in;
        self.m().skip_indices = skip_indices;
        self.m().has_initialized_and_usable_enum_cache = false;
        self.m().has_empty_prototype = false;
        self.m().may_have_elements = true;
        self.m().has_prototype_info_cache = false;
        self.m().try_prototype_info_cache = false;
        self.m().only_own_has_simple_elements = false;
        self.prepare();
    }

    #[inline]
    pub unsafe fn has_initialized_and_usable_enum_cache(&self) -> bool { self.has_initialized_and_usable_enum_cache }

    #[inline]
    pub unsafe fn has_empty_prototype(&self) -> bool { self.has_empty_prototype }

    #[inline]
    pub unsafe fn may_have_elements(&self) -> bool { self.may_have_elements }
}

macro_rules! return_nothing_if_not_successful {
    ($call:expr) => {
        if crate::src::common::globals::not($call) {
            return crate::include::v8_maybe::nothing::<bool>();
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
    let range = InternalIndexRange::new(nof_descriptors as usize);
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        if descs.get_key(i).base.base.eq(key.base) {
            return 0;
        }
        begin.inc();
    }
    combined_keys.set_value(target as u32, key, DEFAULT_MODE);
    1
}

pub unsafe fn combine_keys(
    isolate: Ptr<Isolate>,
    own_keys: Handle_2<FixedArray>,
    prototype_chain_keys: Handle_2<FixedArray>,
    receiver: DirectHandle<JSReceiver>,
    may_have_elements: bool,
) -> Handle_2<FixedArray> {
    let prototype_chain_keys_length = *Ptr::to(&mut prototype_chain_keys.ulength()).value_move();
    if prototype_chain_keys_length == 0 {
        return own_keys;
    }
    let map = receiver.map();
    let nof_descriptors = map.number_of_own_descriptors();
    if nof_descriptors == 0 && !may_have_elements {
        return prototype_chain_keys;
    }
    let descs = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
    let own_keys_length: u32 = if own_keys.base.is_null() { 0 } else { *Ptr::to(&mut own_keys.ulength()).value_move() };
    let combined_keys = isolate.factory().new_fixed_array(
        own_keys_length.wrapping_add(prototype_chain_keys_length),
        AllocationType::Young,
        AllocationHint::new(),
    );
    if own_keys_length != 0 {
        <TaggedArrayBase<FixedArray, Object>>::copy_elements(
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
            prototype_chain_keys.get(i),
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
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSReceiver>,
        mode: KeyCollectionMode,
        filter: PropertyFilter,
        keys_conversion: GetKeysConversion,
        is_for_in: bool,
        skip_indices: bool,
    ) -> MaybeHandle<FixedArray> {
        rt::local!(accumulator = FastKeyAccumulator::construct(isolate, object, mode, filter, is_for_in, skip_indices));
        let mut is_from_enum_cache = false;
        let maybe_keys = accumulator.get_keys(keys_conversion, is_from_enum_cache.p());
        let mut keys = Handle_2::<FixedArray>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_3!(keys.p(), maybe_keys);
        if is_from_enum_cache {
            keys = isolate.factory().copy_fixed_array(keys);
        }
        MaybeHandle::from_handle(keys)
    }

    pub unsafe fn get_keys(&self, convert: GetKeysConversion) -> Handle_2<FixedArray> {
        if self.keys.base.is_null() {
            return self.isolate.factory().empty_fixed_array();
        }
        let result = OrderedHashSet::convert_to_keys_array(self.isolate(), self.keys(), convert);
        // DCHECK(ContainsOnlyValidKeys(result));
        if self.try_prototype_info_cache && !self.first_prototype_map.is_null() {
            let mut prototype_info = <DirectHandle<PrototypeInfo>>::new();
            Map::get_or_create_prototype_chain_validity_cell(
                self.first_prototype_map,
                self.isolate,
                prototype_info.p(),
            );
            prototype_info.set_prototype_chain_enum_cache(
                TaggedUnionFixedArray::from_tagged(result.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            // DCHECK(first_prototype_map->is_prototype_validity_cell_valid());
        }
        result
    }

    pub unsafe fn keys(&self) -> Handle_2<OrderedHashSet> { cast::<OrderedHashSet, OrderedHashSet, _, _>(self.keys) }

    pub unsafe fn add_key(&self, key: TaggedObject, convert: AddKeyConversion) -> ExceptionStatus {
        self.add_key_direct_handle(direct_handle_tagged(key, self.isolate), convert)
    }

    pub unsafe fn add_key_direct_handle(
        &self,
        mut key: DirectHandle<Object, Handle<Object>>,
        convert: AddKeyConversion,
    ) -> ExceptionStatus {
        if self.filter == PRIVATE_NAMES_ONLY {
            if !is_symbol(key.deref_object()) {
                return ExceptionStatus::Success;
            }
            if !cast::<Symbol, Object, _, Tagged<Symbol>>(key.deref_object()).is_any_private_name() {
                return ExceptionStatus::Success;
            }
        } else if is_symbol(key.deref_object()) {
            if (self.filter & property_details::SKIP_SYMBOLS) as i32 != 0 {
                return ExceptionStatus::Success;
            }
            if cast::<Symbol, Object, _, Tagged<Symbol>>(key.deref_object()).is_any_private() {
                return ExceptionStatus::Success;
            }
        } else if (self.filter & SKIP_STRINGS) as i32 != 0 {
            return ExceptionStatus::Success;
        }
        if self.is_shadowed(key) {
            return ExceptionStatus::Success;
        }
        if self.keys.base.is_null() {
            self.m().keys = OrderedHashSet::allocate(self.isolate, 16, AllocationType::Young).to_handle_checked();
        }
        let mut index: u32 = 0;
        if matches!(convert, AddKeyConversion::CONVERT_TO_ARRAY_INDEX)
            && is_string(key.deref_object())
            && cast::<String, Object, _, DirectHandle<String>>(key).as_array_index(index.p())
        {
            key = DirectHandle::<Object, Handle<Object>>::from_handle_number(
                self.isolate.factory().new_number_from_uint_young(index),
            );
        }
        let new_set_candidate = OrderedHashSet::add_handle(self.isolate(), self.keys(), key);
        let mut new_set = Handle_2::<OrderedHashSet>::new();
        if !new_set_candidate.to_handle(new_set.p()) {
            // Replace generic range_error exception with a more descriptive one.
            rt::dcheck!(self.isolate.has_exception());
            self.isolate.clear_exception();
            let isolate = self.isolate;
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate.factory().new_range_error(MessageTemplate::TooManyProperties).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return ExceptionStatus::Exception;
        }
        if new_set.deref().base.base.ne(self.keys.deref().base.base) {
            // The keys Set is converted directly to a FixedArray in get_keys which can
            // be left-trimmer. Hence the previous Set should not keep a pointer to the
            // new one.
            self.keys.set(
                OrderedHashTable::<OrderedHashSet, 1>::next_table_index::<{ OrderedHashSet::PREFIX_SIZE }>() as u32,
                Smi::zero(),
            );
            self.m().keys = new_set;
        }
        ExceptionStatus::Success
    }

    pub unsafe fn add_keys(&self, array: DirectHandle<FixedArray>, convert: AddKeyConversion) -> ExceptionStatus {
        let add_length = *Ptr::to(&mut array.ulength()).value_move();
        for i in 0..add_length {
            let current = DirectHandle::<Object, Handle<Object>>::with_object_object(array.get(i), self.isolate);
            let status_enum_result = self.add_key_direct_handle(current, convert);
            if not(status_enum_result) {
                return status_enum_result;
            }
        }
        ExceptionStatus::Success
    }

    pub unsafe fn add_keys_js_array(&self, array: DirectHandle<JSArray>, convert: AddKeyConversion) -> ExceptionStatus {
        let accessor = array.get_elements_accessor();
        accessor.add_elements_to_key_accumulator(DirectHandle::from_direct_handle_js_array(array), self.p(), convert)
    }
}

pub unsafe fn filter_proxy_keys(
    accumulator: Ptr<KeyAccumulator>,
    owner: DirectHandle<JSProxy>,
    keys: DirectHandle<FixedArray>,
    filter: PropertyFilter,
    skip_indices: bool,
) -> MaybeDirectHandle<FixedArray> {
    if filter == ALL_PROPERTIES {
        // Nothing to do.
        return MaybeDirectHandle::from_direct_handle(keys);
    }
    let isolate = accumulator.isolate();
    let mut store_position: u32 = 0;
    let keys_len = *Ptr::to(&mut keys.ulength()).value_move();
    for i in 0..keys_len {
        let key = <DirectHandle<Name>>::with_object(cast::<Name, Object, _, Tagged<Name>>(keys.get(i)), isolate);
        if Object::filter_key(TaggedObject::from_tagged_impl(key.deref().base.base), filter) {
            // Skip this key.
            continue;
        }
        if skip_indices {
            let mut index: u32 = 0;
            if key.as_array_index(index.p()) {
                // Skip this key.
                continue;
            }
        }
        if (filter & ONLY_ENUMERABLE) as i32 != 0 {
            let mut desc = PropertyDescriptor::new();
            let found = JSProxy::get_own_property_descriptor(isolate, owner, key, desc.p());
            maybe_return!(found, MaybeDirectHandle::<FixedArray>::new());
            if !found.from_just() {
                continue;
            }
            if !desc.enumerable() {
                accumulator.add_shadowing_key(DirectHandle::from_direct_handle_name(key));
                continue;
            }
        }
        // Keep this key.
        if store_position != i {
            keys.set_value(store_position, TaggedObject::from_tagged_impl(key.deref().base.base), DEFAULT_MODE);
        }
        store_position = store_position.wrapping_add(1);
    }
    MaybeDirectHandle::from_direct_handle(FixedArray::right_trim_or_empty_direct_handle(isolate, keys, store_position))
}

impl KeyAccumulator {
    /// Returns "nothing" in case of exception, "true" on success.
    pub unsafe fn add_keys_from_js_proxy(
        &self,
        proxy: DirectHandle<JSProxy>,
        mut keys: DirectHandle<FixedArray>,
    ) -> Maybe<bool> {
        // Postpone the enumerable check for for-in to the ForInFilter step.
        if !self.is_for_in {
            if !filter_proxy_keys(self.p(), proxy, keys, self.filter, self.skip_indices).to(keys.p()) {
                rt::dcheck!(self.isolate.has_exception());
                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
            }
        }
        // https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-ownpropertykeys
        // As of 10.5.11.9 says, the keys collected from Proxy should not contain
        // any duplicates. And the order of the keys is preserved by the
        // OrderedHashTable.
        return_nothing_if_not_successful!(self.add_keys(keys, AddKeyConversion::CONVERT_TO_ARRAY_INDEX));
        just(true)
    }

    pub unsafe fn collect_keys(
        &self,
        receiver: DirectHandle<JSReceiver>,
        object: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // Proxies have no hidden prototype and we should not trigger the
        // [[GetPrototypeOf]] trap on the last iteration when using
        // advance_following_proxies.
        if matches!(self.mode, KeyCollectionMode::OwnOnly) && is_js_proxy_heap_object(object.deref().base) {
            maybe_return!(
                self.collect_own_js_proxy_keys(receiver, cast::<JSProxy, JSReceiver, _, _>(object)),
                nothing::<bool>()
            );
            return just(true);
        }
        let end: WhereToEnd = if matches!(self.mode, KeyCollectionMode::OwnOnly) {
            WhereToEnd::END_AT_NON_HIDDEN
        } else {
            WhereToEnd::END_AT_NULL
        };
        {
            rt::local!(iter = PrototypeIterator::construct(self.isolate, object, WhereToStart::StartAtReceiver, end));
            while !iter.is_at_end() {
                // Start the shadow checks only after the first prototype has added
                // shadowing keys.
                if self.has_shadowing_keys() {
                    self.m().skip_shadow_check = false;
                }
                let current = PrototypeIterator::get_current_with_iterator::<JSReceiver, Handle_2<JSReceiver>>(iter);
                let mut result = just(false); // Dummy initialization.
                if is_js_proxy_heap_object(current.deref().base) {
                    result = self.collect_own_js_proxy_keys(receiver, cast::<JSProxy, JSReceiver, _, _>(current));
                } else if is_wasm_object_heap_object(current.deref().base) {
                    if matches!(self.mode, KeyCollectionMode::IncludePrototypes) {
                        // No keys to report, also no reason to stop iterating.
                        result = just(true);
                        // DCHECK_EQ(KeyCollectionMode::OwnOnly, mode);
                        // DCHECK_EQ(result, just(false));  // Stop iterating.
                    }
                } else {
                    // DCHECK(is_js_object(*current));
                    result = self.collect_own_keys(cast::<JSObject, JSReceiver, _, _>(current));
                }
                maybe_return!(result, nothing::<bool>());
                if !result.from_just() {
                    // |false| means "stop iterating".
                    break;
                }
                // Iterate through proxies but ignore access checks case on API objects for
                // OWN_ONLY keys handled in collect_own_keys.
                if !iter.advance_following_proxies_ignoring_access_checks() {
                    return nothing::<bool>();
                }
                if !self.last_non_empty_prototype.is_null()
                    && self.last_non_empty_prototype.deref().base.base.eq(current.deref().base.base)
                {
                    break;
                }
            }
        }
        just(true)
    }

    pub unsafe fn has_shadowing_keys(&self) -> bool { !self.shadowing_keys.base.is_null() }

    pub unsafe fn is_shadowed(&self, key: DirectHandle<Object, Handle<Object>>) -> bool {
        if !self.has_shadowing_keys() || self.skip_shadow_check {
            return false;
        }
        self.shadowing_keys.has(self.isolate, key)
    }

    /// Shadowing keys are used to filter keys. This happens when non-enumerable
    /// keys appear again on the prototype chain.
    pub unsafe fn add_shadowing_key_tagged(&self, key: TaggedObject, allow_gc: Ptr<AllowGarbageCollection>) {
        if matches!(self.mode, KeyCollectionMode::OwnOnly) {
            return;
        }
        self.add_shadowing_key(direct_handle_tagged(key, self.isolate));
    }

    pub unsafe fn add_shadowing_key(&self, key: DirectHandle<Object, Handle<Object>>) {
        if matches!(self.mode, KeyCollectionMode::OwnOnly) {
            return;
        }
        if self.shadowing_keys.base.is_null() {
            self.m().shadowing_keys = HashTable::<ObjectHashSet, ObjectHashSetShape>::make_isolate(
                self.isolate,
                16,
                AllocationType::Young,
                MinimumCapacity::USE_DEFAULT_MINIMUM_CAPACITY,
            );
        }
        self.m().shadowing_keys = ObjectHashSet::add(self.isolate(), self.shadowing_keys, key);
    }
}

pub unsafe fn try_setting_empty_enum_cache(object: Tagged<JSReceiver>) {
    let map = object.map();
    // DCHECK_EQ(INVALID_ENUM_CACHE_SENTINEL, map->enum_length());
    if !map.only_has_simple_properties() {
        return;
    }
    rt::dcheck!(is_js_object_map(map)); // Implied by {only_has_simple_properties}.
    if map.number_of_enumerable_properties() > 0 {
        return;
    }
    map.set_enum_length(0);
}

pub unsafe fn check_and_initialize_empty_enum_cache(object: Tagged<JSReceiver>) -> bool {
    if object.map().enum_length() == INVALID_ENUM_CACHE_SENTINEL {
        try_setting_empty_enum_cache(object);
    }
    if object.map().enum_length() != 0 {
        return false;
    }
    rt::dcheck!(is_js_object_heap_object(object.base));
    !cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(object).has_enumerable_elements()
}

impl FastKeyAccumulator {
    pub unsafe fn prepare(&self) {
        // Directly go for the fast path for OWN_ONLY keys.
        if matches!(self.mode, KeyCollectionMode::OwnOnly) {
            return;
        }
        // Fully walk the prototype chain and find the last prototype with keys.
        self.m().has_initialized_and_usable_enum_cache = false;
        self.m().has_empty_prototype = true;
        self.m().only_own_has_simple_elements = !is_custom_elements_receiver_map(self.receiver.map());
        let mut last_prototype = <Tagged<JSReceiver>>::new();
        self.m().may_have_elements = self.may_have_elements_with_receiver(self.receiver.deref());
        {
            rt::local!(
                iter = PrototypeIterator::construct_tagged(
                    self.isolate,
                    self.receiver.deref(),
                    WhereToStart::StartAtPrototype,
                    WhereToEnd::END_AT_NULL
                )
            );
            while !iter.is_at_end() {
                'next: {
                    let current = iter.get_current::<JSReceiver, Tagged<JSReceiver>>();
                    if !self.may_have_elements || self.only_own_has_simple_elements {
                        if self.may_have_elements_with_receiver(current) {
                            self.m().may_have_elements = true;
                            self.m().only_own_has_simple_elements = false;
                        }
                    }
                    let has_no_properties = check_and_initialize_empty_enum_cache(current);
                    if has_no_properties {
                        break 'next;
                    }
                    last_prototype = current;
                    self.m().has_empty_prototype = false;
                }
                iter.advance();
            }
        }
        // Check if we should try to create/use prototype info cache.
        self.m().try_prototype_info_cache = self.try_prototype_info_cache(self.receiver);
        if self.has_prototype_info_cache {
            return;
        }
        if self.has_empty_prototype {
            self.m().has_initialized_and_usable_enum_cache =
                self.receiver.map().enum_length() != INVALID_ENUM_CACHE_SENTINEL && !self.may_have_elements;
        } else if !last_prototype.base.is_null() {
            self.m().last_non_empty_prototype =
                direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(last_prototype, self.isolate);
        }
    }
}

pub unsafe fn reduce_fixed_array_to(
    isolate: Ptr<Isolate>,
    array: Handle_2<FixedArray>,
    length: u32,
    used_same_array: Ptr<bool>,
) -> Handle_2<FixedArray> {
    let array_len = *Ptr::to(&mut array.ulength()).value_move();
    rt::dcheck!(length <= array_len);
    if array_len == length {
        *used_same_array.m() = true;
        return array;
    }
    isolate.factory().copy_fixed_array_up_to(DirectHandle::from_handle(array), length, AllocationType::Young)
}

/// Initializes and directly returns the enum cache. Users of this function
/// have to make sure to never directly leak the enum cache (check the value
/// of the out parameter is_from_enum_cache).
pub unsafe fn get_fast_enum_property_keys(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    is_from_enum_cache: Ptr<bool>,
) -> Handle_2<FixedArray> {
    let map = <DirectHandle<Map>>::with_object(object.map(), isolate);
    let keys = Handle_2::with_object(map.instance_descriptors().enum_cache().keys(), isolate);
    // Check if the {map} has a valid enum length, which implies that it
    // must have a valid enum cache as well.
    let mut enum_length = map.enum_length();
    if enum_length != INVALID_ENUM_CACHE_SENTINEL {
        // DCHECK(map->only_has_simple_properties());
        rt::dcheck!(enum_length >= 0);
        // DCHECK_LE(static_cast<uint32_t>(enum_length), keys->ulength().value());
        // DCHECK_EQ(enum_length, map->number_of_enumerable_properties());
        isolate.counters().enum_cache_hits().increment(1);
        return reduce_fixed_array_to(isolate, keys, enum_length as u32, is_from_enum_cache);
    }
    // Determine the actual number of enumerable properties of the {map}.
    enum_length = map.number_of_enumerable_properties();
    // Check if there's already a shared enum cache on the {map}s
    // DescriptorArray with sufficient number of entries.
    rt::dcheck!(enum_length >= 0);
    if enum_length as u32 <= *Ptr::to(&mut keys.ulength()).value_move() {
        if map.only_has_simple_properties() {
            map.set_enum_length(enum_length);
        }
        isolate.counters().enum_cache_hits().increment(1);
        return reduce_fixed_array_to(isolate, keys, enum_length as u32, is_from_enum_cache);
    }
    *is_from_enum_cache.m() = true;
    FastKeyAccumulator::initialize_fast_property_enum_cache(isolate, map, enum_length, AllocationType::Old)
}

pub unsafe fn get_own_keys_with_elements_no_fast_properties(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    convert: GetKeysConversion,
    skip_indices: bool,
    is_from_enum_cache: Ptr<bool>,
) -> MaybeHandle<FixedArray> {
    // TODO(cbruni): preallocate big enough array to also hold elements.
    let keys = KeyAccumulator::get_own_enum_property_keys(isolate, object, is_from_enum_cache);
    let result: MaybeHandle<FixedArray>;
    if skip_indices {
        result = MaybeHandle::<FixedArray>::from_handle(keys);
    } else {
        let accessor = object.get_elements_accessor();
        result = accessor.prepend_element_indices(
            isolate,
            object,
            DirectHandle::from_handle(keys),
            convert,
            ONLY_ENUMERABLE,
        );
        // prepend_element_indices always returns a new array.
        *is_from_enum_cache.m() = false;
    }
    let mut result_array = Handle_2::<FixedArray>::new();
    if V8_FLAGS.trace_for_in_enumerate.to_value() && result.to_handle(result_array.p()) {
        printf(
            c"| strings=%d symbols=0 elements=%u || prototypes>=1 ||\n".p(),
            rt::va!(
                *Ptr::to(&mut keys.ulength()).value_move(),
                (*Ptr::to(&mut result_array.ulength()).value_move())
                    .wrapping_sub(*Ptr::to(&mut keys.ulength()).value_move())
            ),
        );
    }
    result
}

pub unsafe fn get_own_keys_with_elements_fast_properties(
    isolate: Ptr<Isolate>,
    object: DirectHandle<JSObject>,
    convert: GetKeysConversion,
    skip_indices: bool,
    is_from_enum_cache: Ptr<bool>,
) -> MaybeHandle<FixedArray> {
    let keys = get_fast_enum_property_keys(isolate, object, is_from_enum_cache);
    let result: MaybeHandle<FixedArray>;
    if skip_indices {
        result = MaybeHandle::<FixedArray>::from_handle(keys);
    } else {
        let accessor = object.get_elements_accessor();
        result = accessor.prepend_element_indices(
            isolate,
            object,
            DirectHandle::from_handle(keys),
            convert,
            ONLY_ENUMERABLE,
        );
        // prepend_element_indices always returns a new array.
        *is_from_enum_cache.m() = false;
    }
    let mut result_array = Handle_2::<FixedArray>::new();
    if V8_FLAGS.trace_for_in_enumerate.to_value() && result.to_handle(result_array.p()) {
        printf(
            c"| strings=%d symbols=0 elements=%u || prototypes>=1 ||\n".p(),
            rt::va!(
                *Ptr::to(&mut keys.ulength()).value_move(),
                (*Ptr::to(&mut result_array.ulength()).value_move())
                    .wrapping_sub(*Ptr::to(&mut keys.ulength()).value_move())
            ),
        );
    }
    result
}

impl FastKeyAccumulator {
    pub unsafe fn get_keys(
        &self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: Ptr<bool>,
    ) -> MaybeHandle<FixedArray> {
        // TODO(v8:9401): We should extend the fast path of KeyAccumulator::get_keys to
        // also use fast path even when filter = SKIP_SYMBOLS. We used to pass wrong
        // filter to use fast path in cases where we tried to verify all properties
        // are enumerable. However these checks weren't correct and passing the wrong
        // filter led to wrong behaviour.
        if self.filter == ENUMERABLE_STRINGS {
            let mut keys = Handle_2::<FixedArray>::new();
            if self.get_keys_fast(keys_conversion, is_from_enum_cache).to_handle(keys.p()) {
                return MaybeHandle::from_handle(keys);
            }
            if self.isolate.has_exception() {
                return MaybeHandle::new();
            }
        } else if self.filter == SKIP_STRINGS && !self.may_have_symbols() {
            return MaybeHandle::from_handle(self.isolate.factory().empty_fixed_array());
        }
        if self.try_prototype_info_cache {
            return self.get_keys_with_prototype_info_cache(keys_conversion, is_from_enum_cache);
        }
        self.get_keys_slow(keys_conversion)
    }

    pub unsafe fn may_have_symbols(&self) -> bool {
        let own_only = self.has_empty_prototype || matches!(self.mode, KeyCollectionMode::OwnOnly);
        let map = self.receiver.map();
        if !own_only || is_custom_elements_receiver_map(map) {
            return true;
        }
        // From this point on we are certain to only collect own keys.
        // DCHECK(is_js_object(*receiver));
        if map.is_dictionary_map() {
            // TODO(olivf): Keep a bit in the dictionary to remember if we have any
            // symbols.
            return true;
        }
        let num = map.number_of_own_descriptors();
        if num == 0 {
            return false;
        }
        let enum_length = self.receiver.map().enum_length();
        if enum_length != INVALID_ENUM_CACHE_SENTINEL {
            return enum_length != num;
        }
        // TODO(olivf): Keep a bit in the descriptor to remember if we have any
        // symbols.
        true
    }

    pub unsafe fn get_keys_fast(
        &self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: Ptr<bool>,
    ) -> MaybeHandle<FixedArray> {
        let own_only = self.has_empty_prototype || matches!(self.mode, KeyCollectionMode::OwnOnly);
        let map = self.receiver.map();
        if !own_only || is_custom_elements_receiver_map(map) {
            return MaybeHandle::new();
        }
        // From this point on we are certain to only collect own keys.
        // DCHECK(is_js_object(*receiver));
        let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(self.receiver);
        // Do not try to use the enum-cache for dict-mode objects.
        if map.is_dictionary_map() {
            return get_own_keys_with_elements_no_fast_properties(
                self.isolate,
                object,
                keys_conversion,
                self.skip_indices || !self.may_have_elements,
                is_from_enum_cache,
            );
        }
        let enum_length = self.receiver.map().enum_length();
        if enum_length == INVALID_ENUM_CACHE_SENTINEL {
            let mut keys = Handle_2::<FixedArray>::new();
            // Try initializing the enum cache and return own properties.
            if self.get_own_keys_with_uninitialized_enum_length(is_from_enum_cache).to_handle(keys.p()) {
                if V8_FLAGS.trace_for_in_enumerate.to_value() {
                    printf(
                        c"| strings=%d symbols=0 elements=0 || prototypes>=1 ||\n".p(),
                        rt::va!(*Ptr::to(&mut keys.ulength()).value_move()),
                    );
                }
                self.m().has_initialized_and_usable_enum_cache =
                    object.map().enum_length() != INVALID_ENUM_CACHE_SENTINEL;
                return MaybeHandle::from_handle(keys);
            }
        }
        // The properties-only case failed because there were probably elements on the
        // receiver.
        get_own_keys_with_elements_fast_properties(
            self.isolate,
            object,
            keys_conversion,
            self.skip_indices || !self.may_have_elements,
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
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        enum_length: i32,
        allocation: AllocationType,
    ) -> Handle_2<FixedArray> {
        // DCHECK_EQ(INVALID_ENUM_CACHE_SENTINEL, map->enum_length());
        rt::dcheck!(enum_length > 0);
        // DCHECK_EQ(enum_length, map->number_of_enumerable_properties());
        // DCHECK(!map->is_dictionary_map());
        let descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
        // The enum cache should have been a hit if the number of enumerable
        // properties is fewer than what's already in the cache.
        // DCHECK_LT(descriptors->enum_cache()->keys()->ulength().value(), static_cast<uint32_t>(enum_length));
        isolate.counters().enum_cache_misses().increment(1);
        // Create the keys array.
        let mut index: u32 = 0;
        let mut fields_only = true;
        let keys = isolate.factory().new_fixed_array(enum_length as u32, allocation, AllocationHint::new());
        let range = map.iterate_own_descriptors();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let details = descriptors.get_details(i);
                if details.is_dont_enum() {
                    break 'next;
                }
                let key = TaggedObject::from_tagged_impl(descriptors.get_key(i).base.base);
                if is_symbol(key) {
                    break 'next;
                }
                keys.set_value(index, key, DEFAULT_MODE);
                if !matches!(details.location(), PropertyLocation::Field) {
                    fields_only = false;
                }
                index = index.wrapping_add(1);
            }
            begin.inc();
        }
        // DCHECK_EQ(index, keys->ulength().value());
        // Optionally also create the indices array.
        let mut indices = <DirectHandle<FixedArray>>::from_handle(isolate.factory().empty_fixed_array());
        if fields_only {
            indices = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                enum_length as u32,
                allocation,
                AllocationHint::new(),
            ));
            index = 0;
            let raw_map = map.deref();
            let raw_indices = indices.deref();
            let raw_descriptors = descriptors.deref();
            let range_2 = raw_map.iterate_own_descriptors();
            let begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.ne(end_2) {
                'next: {
                    let i = begin_2.deref();
                    let details = raw_descriptors.get_details(i);
                    if details.is_dont_enum() {
                        break 'next;
                    }
                    let key = TaggedObject::from_tagged_impl(raw_descriptors.get_key(i).base.base);
                    if is_symbol(key) {
                        break 'next;
                    }
                    rt::dcheck!(matches!(details.kind(), PropertyKind::Data));
                    rt::dcheck!(matches!(details.location(), PropertyLocation::Field));
                    let field_index = FieldIndex::for_details(raw_map, details);
                    raw_indices.set(index, Smi::from_int(field_index.get_load_by_field_index()));
                    index = index.wrapping_add(1);
                }
                begin_2.inc();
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
        if map.only_has_simple_properties() {
            map.set_enum_length(enum_length);
        }
        keys
    }

    pub unsafe fn get_own_keys_with_uninitialized_enum_length(
        &self,
        is_from_enum_cache: Ptr<bool>,
    ) -> MaybeHandle<FixedArray> {
        let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(self.receiver);
        // Uninitialized enum length
        let map = object.map();
        if self.may_have_elements
            && object.elements().base.base.ne(ReadOnlyRoots::from_isolate(self.isolate)
                .empty_fixed_array()
                .base
                .base
                .base)
            && object.elements().base.base.ne(ReadOnlyRoots::from_isolate(self.isolate)
                .empty_slow_element_dictionary()
                .base
                .base
                .base)
        {
            // Assume that there are elements.
            return MaybeHandle::new();
        }
        let number_of_own_descriptors = map.number_of_own_descriptors();
        if number_of_own_descriptors == 0 {
            map.set_enum_length(0);
            return MaybeHandle::from_handle(self.isolate.factory().empty_fixed_array());
        }
        // We have no elements but possibly enumerable property keys, hence we can
        // directly initialize the enum cache.
        MaybeHandle::from_handle(get_fast_enum_property_keys(self.isolate, object, is_from_enum_cache))
    }

    pub unsafe fn get_keys_slow(&self, keys_conversion: GetKeysConversion) -> MaybeHandle<FixedArray> {
        let accumulator = KeyAccumulator::new(self.isolate, self.mode, self.filter);
        accumulator.set_is_for_in(self.is_for_in);
        accumulator.set_skip_indices(self.skip_indices);
        accumulator.set_last_non_empty_prototype(self.last_non_empty_prototype);
        accumulator.set_may_have_elements(self.may_have_elements);
        accumulator.set_first_prototype_map(self.first_prototype_map);
        accumulator.set_try_prototype_info_cache(self.try_prototype_info_cache);
        maybe_return!(accumulator.collect_keys(self.receiver, self.receiver), MaybeHandle::<FixedArray>::new());
        MaybeHandle::from_handle(accumulator.get_keys(keys_conversion))
    }

    pub unsafe fn get_keys_with_prototype_info_cache(
        &self,
        keys_conversion: GetKeysConversion,
        is_from_enum_cache: Ptr<bool>,
    ) -> MaybeHandle<FixedArray> {
        let mut own_keys = Handle_2::<FixedArray>::new();
        let mut own_keys_is_from_enum_cache = false;
        if self.may_have_elements {
            let maybe_own_keys: MaybeHandle<FixedArray> = if self.receiver.map().is_dictionary_map() {
                get_own_keys_with_elements_no_fast_properties(
                    self.isolate,
                    cast::<JSObject, JSReceiver, _, _>(self.receiver),
                    keys_conversion,
                    self.skip_indices,
                    own_keys_is_from_enum_cache.p(),
                )
            } else {
                get_own_keys_with_elements_fast_properties(
                    self.isolate,
                    cast::<JSObject, JSReceiver, _, _>(self.receiver),
                    keys_conversion,
                    self.skip_indices,
                    own_keys_is_from_enum_cache.p(),
                )
            };
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_3!(own_keys.p(), maybe_own_keys);
        } else {
            own_keys = KeyAccumulator::get_own_enum_property_keys(
                self.isolate,
                cast::<JSObject, JSReceiver, _, _>(self.receiver),
                own_keys_is_from_enum_cache.p(),
            );
        }
        let prototype_chain_keys: Handle_2<FixedArray> = if self.has_prototype_info_cache {
            handle::<_, Handle_2<FixedArray>>(
                cast::<FixedArray, Union3<Smi, FixedArray, Undefined>, _, Tagged<FixedArray>>(
                    cast::<
                        PrototypeInfo,
                        Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>,
                        _,
                        Tagged<PrototypeInfo>,
                    >(self.first_prototype_map.prototype_info())
                    .prototype_chain_enum_cache(),
                ),
                self.isolate,
            )
        } else {
            let accumulator = KeyAccumulator::new(self.isolate, self.mode, self.filter);
            accumulator.set_is_for_in(self.is_for_in);
            accumulator.set_skip_indices(self.skip_indices);
            accumulator.set_last_non_empty_prototype(self.last_non_empty_prototype);
            accumulator.set_may_have_elements(self.may_have_elements);
            accumulator.set_receiver(self.receiver);
            accumulator.set_first_prototype_map(self.first_prototype_map);
            accumulator.set_try_prototype_info_cache(self.try_prototype_info_cache);
            maybe_return!(
                accumulator.collect_keys(self.first_prototype, self.first_prototype),
                MaybeHandle::<FixedArray>::new()
            );
            accumulator.get_keys(keys_conversion)
        };
        let result = combine_keys(self.isolate, own_keys, prototype_chain_keys, self.receiver, self.may_have_elements);
        *is_from_enum_cache.m() = own_keys_is_from_enum_cache && own_keys.base.is_identical_to_handle_base(result.base);
        MaybeHandle::from_handle(result)
    }

    pub unsafe fn may_have_elements_with_receiver(&self, receiver: Tagged<JSReceiver>) -> bool {
        if !is_js_object_heap_object(receiver.base) {
            if is_wasm_object_heap_object(receiver.base) {
                return false;
            }
            return true;
        }
        let object = cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(receiver);
        if object.has_enumerable_elements() {
            return true;
        }
        if object.has_indexed_interceptor() {
            return true;
        }
        false
    }

    pub unsafe fn try_prototype_info_cache(&self, receiver: DirectHandle<JSReceiver>) -> bool {
        if self.may_have_elements && !self.only_own_has_simple_elements {
            return false;
        }
        if is_wasm_object_heap_object(receiver.deref().base) {
            return false;
        }
        let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(receiver);
        if !object.has_fast_properties() {
            return false;
        }
        if object.has_named_interceptor() {
            return false;
        }
        if is_access_check_needed_heap_object(object.deref().base)
            && !self.isolate.may_access(DirectHandle::from_handle(self.isolate.native_context()), object)
        {
            return false;
        }
        let prototype = receiver.map().prototype().base;
        if prototype.is_null() {
            return false;
        }
        let maybe_proto_map = prototype.map();
        if !maybe_proto_map.is_prototype_map() {
            return false;
        }
        let mut prototype_info = <Tagged<PrototypeInfo>>::new();
        if !maybe_proto_map.try_get_prototype_info(prototype_info.p()) {
            return false;
        }
        self.m().first_prototype = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
            cast::<JSReceiver, HeapObject, _, Tagged<JSReceiver>>(prototype),
            self.isolate,
        );
        self.m().first_prototype_map = direct_handle_tagged::<Map, _, Handle_2<Map>>(maybe_proto_map, self.isolate);
        self.m().has_prototype_info_cache = maybe_proto_map.is_prototype_validity_cell_valid()
            && is_fixed_array(prototype_info.prototype_chain_enum_cache().base);
        true
    }
}

impl KeyAccumulator {
    pub unsafe fn filter_for_enumerable_properties(
        &self,
        args: Ptr<PropertyCallbackArguments>,
        interceptor: DirectHandle<InterceptorInfo>,
        result: DirectHandle<JSArray>,
        type_: IndexedOrNamed,
    ) -> ExceptionStatus {
        let accessor = result.get_elements_accessor();
        let length = accessor.get_capacity(Tagged::from_tagged(result.deref()), result.elements());
        let range = InternalIndexRange::new(length);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let entry = begin.deref();
                if !accessor.has_entry(self.isolate, Tagged::from_tagged(result.deref()), entry) {
                    break 'next;
                }
                // Query callbacks are not expected to have side effects.
                let element = DirectHandle::<Object, Handle<Object>>::from_handle(accessor.get(
                    self.isolate,
                    DirectHandle::from_direct_handle_js_array(result),
                    entry,
                ));
                let attributes: DirectHandle<Object, Handle<Object>> = if matches!(type_, IndexedOrNamed::Indexed) {
                    let mut number: u32 = 0;
                    check!(
                        Object::to_uint32(element.deref_object(), number.p()),
                        c"Object::ToUint32(*element, &number)"
                    );
                    args.call_indexed_query(self.isolate, interceptor, number)
                } else {
                    check!(is_name(element.deref_object()), c"IsName(*element)");
                    args.call_named_query(self.isolate, interceptor, cast::<Name, Object, _, _>(element))
                };
                // An exception was thrown in the interceptor. Propagate.
                let isolate = self.isolate;
                if isolate.has_exception() {
                    return ExceptionStatus::Exception;
                }
                if !attributes.is_null() {
                    let mut value: i32 = 0;
                    check!(
                        Object::to_int32_object(attributes.deref_object(), value.p()),
                        c"Object::ToInt32(*attributes, &value)"
                    );
                    if (value & DONT_ENUM as i32) == 0 {
                        let status_enum_result = self.add_key_direct_handle(element, AddKeyConversion::DO_NOT_CONVERT);
                        if not(status_enum_result) {
                            return status_enum_result;
                        }
                    }
                }
            }
            begin.inc();
        }
        ExceptionStatus::Success
    }

    /// Returns |true| on success, |nothing| on exception.
    pub unsafe fn collect_interceptor_keys_internal(
        &self,
        object: DirectHandle<JSObject>,
        interceptor: DirectHandle<InterceptorInfo>,
        type_: IndexedOrNamed,
    ) -> Maybe<bool> {
        rt::object!(args = PropertyCallbackArguments::construct(self.isolate, get_holder_for_api(object.deref())));
        // DCHECK_EQ(interceptor->is_named(), type == Named);
        if !interceptor.has_enumerator() {
            return just(true);
        }
        let maybe_result: DirectHandle<JSObjectOrUndefined, Handle<JSObjectOrUndefined>> =
            if matches!(type_, IndexedOrNamed::Indexed) {
                args.call_indexed_enumerator(self.isolate, interceptor)
            } else {
                args.call_named_enumerator(self.isolate, interceptor)
            };
        // An exception was thrown in the interceptor. Propagate.
        let isolate = self.isolate;
        if isolate.has_exception() {
            return nothing::<bool>();
        }
        if is_undefined(maybe_result.deref_2().base) {
            return just(true);
        }
        let mut result = cast::<JSArray, JSObjectOrUndefined, _, DirectHandle<JSArray>>(maybe_result);
        // Request was successfully intercepted, so accept potential side effects
        // happened up to this point.
        if (self.filter & ONLY_ENUMERABLE) as i32 != 0 && interceptor.has_query() {
            // Create a new handle for the result object, since we are going to reuse
            // |args| object where |result| handle is currently located.
            result = direct_handle_tagged::<JSArray, _, Handle_2<JSArray>>(result.deref(), self.isolate);
            return_nothing_if_not_successful!(self.filter_for_enumerable_properties(args, interceptor, result, type_));
        } else if not(self.add_keys_js_array(
            result,
            if matches!(type_, IndexedOrNamed::Indexed) {
                AddKeyConversion::CONVERT_TO_ARRAY_INDEX
            } else {
                AddKeyConversion::DO_NOT_CONVERT
            },
        )) {
            return nothing::<bool>();
        }
        just(true)
    }

    pub unsafe fn collect_interceptor_keys(
        &self,
        object: DirectHandle<JSObject>,
        type_: IndexedOrNamed,
    ) -> Maybe<bool> {
        if matches!(type_, IndexedOrNamed::Indexed) {
            if !object.has_indexed_interceptor() {
                return just(true);
            }
        } else if !object.has_named_interceptor() {
            return just(true);
        }
        let interceptor = <DirectHandle<InterceptorInfo>>::with_object(
            if matches!(type_, IndexedOrNamed::Indexed) {
                object.get_indexed_interceptor()
            } else {
                object.get_named_interceptor()
            },
            self.isolate,
        );
        self.collect_interceptor_keys_internal(object, interceptor, type_)
    }

    pub unsafe fn collect_own_element_indices(&self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        if (self.filter & SKIP_STRINGS) as i32 != 0 || self.skip_indices {
            return just(true);
        }
        let accessor = object.get_elements_accessor();
        return_nothing_if_not_successful!(accessor.collect_element_indices(object, self.p()));
        self.collect_interceptor_keys(object, IndexedOrNamed::Indexed)
    }
}

pub unsafe fn collect_own_property_names_internal<const SKIP_SYMBOLS: bool>(
    object: DirectHandle<JSObject>,
    keys: Ptr<KeyAccumulator>,
    descs: DirectHandle<DescriptorArray>,
    start_index: i32,
    limit: i32,
) -> optional_2<i32> {
    let mut allow_gc = AllowGarbageCollection::new();
    let mut first_skipped: i32 = -1;
    let filter = keys.filter();
    let mode = keys.mode();
    let range = InternalIndexRange::with_max(start_index as usize, limit as usize);
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let mut is_shadowing_key = false;
            let details = descs.get_details(i);
            if (details.attributes() & filter) != 0 {
                if matches!(mode, KeyCollectionMode::IncludePrototypes) {
                    is_shadowing_key = true;
                } else {
                    break 'next;
                }
            }
            let key = descs.get_key(i);
            if SKIP_SYMBOLS == is_symbol_heap_object(key.base) {
                if first_skipped == -1 {
                    first_skipped = i.as_int();
                }
                break 'next;
            }
            if Object::filter_key(TaggedObject::from_tagged_impl(key.base.base), keys.filter()) {
                break 'next;
            }
            if is_shadowing_key {
                // This might allocate, but {key} is not used afterwards.
                keys.add_shadowing_key_tagged(TaggedObject::from_tagged_impl(key.base.base), allow_gc.p());
            } else if !matches!(
                keys.add_key(TaggedObject::from_tagged_impl(key.base.base), AddKeyConversion::DO_NOT_CONVERT),
                ExceptionStatus::Success
            ) {
                return optional_2::new();
            }
        }
        begin.inc();
    }
    optional_2::from_value(first_skipped)
}

/// Logic shared between different specializations of CopyEnumKeysTo.
pub unsafe fn common_copy_enum_keys_to<Dictionary: Copy, T: Copy, const N: i32, const M: i32, U: Copy>(
    isolate: Ptr<Isolate>,
    dictionary: DirectHandle<Dictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: Ptr<KeyAccumulator>,
) where
    U: Unwrap,
    dictionary::Dictionary<Dictionary, T>: DetailsAt,
{
    // DCHECK_IMPLIES(mode != KeyCollectionMode::OwnOnly, accumulator != nullptr);
    let length = *Ptr::to(&mut storage.ulength()).value_move();
    let mut properties: u32 = 0;
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let mut allow_gc = AllowGarbageCollection::new();
    let range = dictionary.arrow().arrow().arrow().cast::<HashTableBase>().iterate_entries();
    let begin = range.begin();
    let end = range.end();
    'outer: while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let mut key = TaggedObject::new();
            if !dictionary.arrow().arrow().arrow().cast::<HashTable<Dictionary, T>>().to_key_read_only_roots::<N, M, U>(
                roots,
                i,
                key.p(),
            ) {
                break 'next;
            }
            let mut is_shadowing_key = false;
            if is_symbol(key) {
                break 'next;
            }
            let details = <dictionary::Dictionary<Dictionary, T> as DetailsAt>::details_at(
                &dictionary.arrow().arrow().arrow().cast::<dictionary::Dictionary<Dictionary, T>>(),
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
                accumulator.add_shadowing_key_tagged(key, allow_gc.p());
                break 'next;
            } else if IS_ORDERED_DICTIONARY_TYPE {
                storage.set_value(
                    properties,
                    TaggedObject::from_tagged_impl(cast::<Name, Object, _, Tagged<Name>>(key).base.base),
                    DEFAULT_MODE,
                );
            } else {
                // If the dictionary does not store elements in enumeration order,
                // we need to sort it afterwards in CopyEnumKeysTo. To enable this we
                // need to store indices at this point, rather than the values at the
                // given indices.
                storage.set(properties, Smi::from_int(i.as_int()));
            }
            properties = properties.wrapping_add(1);
            if matches!(mode, KeyCollectionMode::OwnOnly) && properties == length {
                break 'outer;
            }
        }
        begin.inc();
    }
    check_eq!(length, properties, c"length == properties");
}

/// Copies enumerable keys to preallocated fixed array.
/// Does not throw for uninitialized exports in module namespace objects, so
/// this has to be checked separately.
pub unsafe fn copy_enum_keys_to_global_dictionary(
    isolate: Ptr<Isolate>,
    dictionary: DirectHandle<GlobalDictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: Ptr<KeyAccumulator>,
) {
    common_copy_enum_keys_to::<
        _,
        GlobalDictionaryShape,
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
        { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
        GlobalDictionaryShape,
    >(isolate, dictionary, storage, mode, accumulator);
    let length = *Ptr::to(&mut storage.ulength()).value_move();
    let raw_dictionary = dictionary.deref();
    let raw_storage = storage.deref();
    let cmp = EnumIndexComparator::new(raw_dictionary);
    // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
    // store operations that are safe for concurrent marking.
    let start = AtomicSlot::from_compressed_object_slot(storage.raw_field_of_first_element());
    sort_with_comp::<_, _, AtomicSlot, _, GlobalDictionaryShape, UnwrapIterImplFalse<AtomicSlot>>(
        start,
        start.add(length),
        cmp,
    );
    for i in 0..length {
        let index = InternalIndex::new(Smi::to_int(raw_storage.get(i)) as usize);
        raw_storage.set_value(i, TaggedObject::from_tagged_impl(raw_dictionary.name_at(index).base.base), DEFAULT_MODE);
    }
}

pub unsafe fn copy_enum_keys_to_name_dictionary(
    isolate: Ptr<Isolate>,
    dictionary: DirectHandle<NameDictionary>,
    storage: DirectHandle<FixedArray>,
    mode: KeyCollectionMode,
    accumulator: Ptr<KeyAccumulator>,
) {
    common_copy_enum_keys_to::<
        _,
        NameDictionaryShape,
        { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
        { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        BaseShape<DirectHandle<Name>>,
    >(isolate, dictionary, storage, mode, accumulator);
    let length = *Ptr::to(&mut storage.ulength()).value_move();
    let raw_dictionary = dictionary.deref();
    let raw_storage = storage.deref();
    let cmp = EnumIndexComparator::new(raw_dictionary);
    // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
    // store operations that are safe for concurrent marking.
    let start = AtomicSlot::from_compressed_object_slot(storage.raw_field_of_first_element());
    sort_with_comp::<_, _, AtomicSlot, _, NameDictionaryShape, UnwrapIterImplFalse<AtomicSlot>>(
        start,
        start.add(length),
        cmp,
    );
    for i in 0..length {
        let index = InternalIndex::new(Smi::to_int(raw_storage.get(i)) as usize);
        raw_storage.set_value(i, TaggedObject::from_tagged_impl(raw_dictionary.name_at(index).base.base), DEFAULT_MODE);
    }
}

rt::forward!(Ptr<Isolate> as CopyEnumKeysTo<GlobalDictionary>: copy_enum_keys_to(isolate: Self, dictionary: DirectHandle<GlobalDictionary>, storage: DirectHandle<FixedArray>, mode: KeyCollectionMode, accumulator: Ptr<KeyAccumulator>) = copy_enum_keys_to_global_dictionary);
rt::forward!(Ptr<Isolate> as CopyEnumKeysTo<NameDictionary>: copy_enum_keys_to(isolate: Self, dictionary: DirectHandle<NameDictionary>, storage: DirectHandle<FixedArray>, mode: KeyCollectionMode, accumulator: Ptr<KeyAccumulator>) = copy_enum_keys_to_name_dictionary);

pub trait CopyEnumKeysTo<Dictionary>: Sized {
    unsafe fn copy_enum_keys_to(
        isolate: Ptr<Isolate>,
        dictionary: DirectHandle<Dictionary>,
        storage: DirectHandle<FixedArray>,
        mode: KeyCollectionMode,
        accumulator: Ptr<KeyAccumulator>,
    );
}

pub unsafe fn get_own_enum_property_dictionary_keys<T: Copy, U: Copy, const N: i32, const M: i32, V: Copy>(
    isolate: Ptr<Isolate>,
    mode: KeyCollectionMode,
    accumulator: Ptr<KeyAccumulator>,
    object: DirectHandle<JSObject>,
    raw_dictionary: Tagged<T>,
) -> Handle_2<FixedArray>
where
    V: Unwrap,
    Dictionary<T, U>: DetailsAt,
    Ptr<Isolate>: CopyEnumKeysTo<T>,
{
    let dictionary = <DirectHandle<T>>::with_object(raw_dictionary, isolate);
    if dictionary.arrow().arrow().arrow().cast::<HashTableBase>().number_of_elements() == 0 {
        return isolate.factory().empty_fixed_array();
    }
    let length =
        dictionary.arrow().arrow().arrow().cast::<Dictionary<T, U>>().number_of_enumerable_properties::<N, M, V>();
    let storage = isolate.factory().new_fixed_array(length as u32, AllocationType::Young, AllocationHint::new());
    <Ptr<Isolate> as CopyEnumKeysTo<T>>::copy_enum_keys_to(
        isolate,
        dictionary,
        <DirectHandle<FixedArray>>::from_handle(storage),
        mode,
        accumulator,
    );
    storage
}

/// Collect the keys from |dictionary| into |keys|, in ascending chronological
/// order of property creation.
pub unsafe fn collect_keys_from_dictionary_global_dictionary(
    dictionary: DirectHandle<GlobalDictionary>,
    keys: Ptr<KeyAccumulator>,
) -> ExceptionStatus {
    let isolate = keys.isolate();
    let roots = ReadOnlyRoots::from_isolate(isolate);
    // TODO(jkummerow): Consider using a std::unique_ptr<InternalIndex[]> instead.
    let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        dictionary.number_of_elements(),
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut array_size: i32 = 0;
    let filter = keys.filter();
    // Handle enumerable strings in CopyEnumKeysTo.
    // DCHECK_NE(keys->filter(), ENUMERABLE_STRINGS);
    let range = dictionary.iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let mut key = TaggedObject::new();
            let raw_dictionary = dictionary.deref();
            if !raw_dictionary.to_key_read_only_roots::<{ HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, GlobalDictionaryShape>(roots, i, key.p()) {
                break 'next;
            }
            if Object::filter_key(key, filter) {
                break 'next;
            }
            let details = raw_dictionary.details_at(i);
            if (details.attributes() & filter) != 0 {
                let mut gc = AllowGarbageCollection::new();
                // This might allocate, but {key} is not used afterwards.
                keys.add_shadowing_key_tagged(key, gc.p());
                break 'next;
            }
            // TODO(emrich): consider storing keys instead of indices into the array
            // in case of ordered dictionary type.
            array.set(array_size as u32, Smi::from_int(i.as_int()));
            array_size = array_size.wrapping_add(1);
        }
        begin.inc();
    }
    if !IS_ORDERED_DICTIONARY_TYPE {
        // Sorting only needed if it's an unordered dictionary,
        // otherwise we traversed elements in insertion order

        let cmp = EnumIndexComparator::new(dictionary.deref());
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start = AtomicSlot::from_compressed_object_slot(array.raw_field_of_first_element());
        sort_with_comp::<_, _, AtomicSlot, _, GlobalDictionaryShape, UnwrapIterImplFalse<AtomicSlot>>(
            start,
            start.add(array_size as u32),
            cmp,
        );
    }
    let mut has_seen_symbol = false;
    for i in 0..array_size {
        let index = InternalIndex::new(Smi::to_int(array.get(i as u32)) as usize);
        let mut key = TaggedObject::from_tagged_impl(dictionary.name_at(index).base.base);
        if is_symbol(key) {
            has_seen_symbol = true;
            continue;
        }
        let status = keys.add_key(key, AddKeyConversion::DO_NOT_CONVERT);
        if not(status) {
            return status;
        }
    }
    if has_seen_symbol {
        for i in 0..array_size {
            let index = InternalIndex::new(Smi::to_int(array.get(i as u32)) as usize);
            let mut key = TaggedObject::from_tagged_impl(dictionary.name_at(index).base.base);
            if !is_symbol(key) {
                continue;
            }
            let status = keys.add_key(key, AddKeyConversion::DO_NOT_CONVERT);
            if not(status) {
                return status;
            }
        }
    }
    ExceptionStatus::Success
}

pub unsafe fn collect_keys_from_dictionary_name_dictionary(
    dictionary: DirectHandle<NameDictionary>,
    keys: Ptr<KeyAccumulator>,
) -> ExceptionStatus {
    let isolate = keys.isolate();
    let roots = ReadOnlyRoots::from_isolate(isolate);
    // TODO(jkummerow): Consider using a std::unique_ptr<InternalIndex[]> instead.
    let array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        dictionary.number_of_elements(),
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let mut array_size: i32 = 0;
    let filter = keys.filter();
    // Handle enumerable strings in CopyEnumKeysTo.
    // DCHECK_NE(keys->filter(), ENUMERABLE_STRINGS);
    let range = dictionary.iterate_entries();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        'next: {
            let i = begin.deref();
            let mut key = TaggedObject::new();
            let raw_dictionary = dictionary.deref();
            if !raw_dictionary.to_key_read_only_roots::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, BaseShape<DirectHandle<Name>>>(roots, i, key.p()) {
                break 'next;
            }
            if Object::filter_key(key, filter) {
                break 'next;
            }
            let details = raw_dictionary.details_at_name_dictionary(i);
            if (details.attributes() & filter) != 0 {
                let mut gc = AllowGarbageCollection::new();
                // This might allocate, but {key} is not used afterwards.
                keys.add_shadowing_key_tagged(key, gc.p());
                break 'next;
            }
            // TODO(emrich): consider storing keys instead of indices into the array
            // in case of ordered dictionary type.
            array.set(array_size as u32, Smi::from_int(i.as_int()));
            array_size = array_size.wrapping_add(1);
        }
        begin.inc();
    }
    if !IS_ORDERED_DICTIONARY_TYPE {
        // Sorting only needed if it's an unordered dictionary,
        // otherwise we traversed elements in insertion order

        let cmp = EnumIndexComparator::new(dictionary.deref());
        // Use AtomicSlot wrapper to ensure that std::sort uses atomic load and
        // store operations that are safe for concurrent marking.
        let start = AtomicSlot::from_compressed_object_slot(array.raw_field_of_first_element());
        sort_with_comp::<_, _, AtomicSlot, _, NameDictionaryShape, UnwrapIterImplFalse<AtomicSlot>>(
            start,
            start.add(array_size as u32),
            cmp,
        );
    }
    let mut has_seen_symbol = false;
    for i in 0..array_size {
        let index = InternalIndex::new(Smi::to_int(array.get(i as u32)) as usize);
        let mut key = TaggedObject::from_tagged_impl(dictionary.name_at(index).base.base);
        if is_symbol(key) {
            has_seen_symbol = true;
            continue;
        }
        let status = keys.add_key(key, AddKeyConversion::DO_NOT_CONVERT);
        if not(status) {
            return status;
        }
    }
    if has_seen_symbol {
        for i in 0..array_size {
            let index = InternalIndex::new(Smi::to_int(array.get(i as u32)) as usize);
            let mut key = TaggedObject::from_tagged_impl(dictionary.name_at(index).base.base);
            if !is_symbol(key) {
                continue;
            }
            let status = keys.add_key(key, AddKeyConversion::DO_NOT_CONVERT);
            if not(status) {
                return status;
            }
        }
    }
    ExceptionStatus::Success
}

impl KeyAccumulator {
    pub unsafe fn collect_own_property_names(&self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        if self.filter == ENUMERABLE_STRINGS {
            let mut is_from_enum_cache = false;
            let enum_keys: DirectHandle<FixedArray>;
            if object.has_fast_properties() {
                enum_keys = <DirectHandle<FixedArray>>::from_handle(Self::get_own_enum_property_keys(
                    self.isolate,
                    object,
                    is_from_enum_cache.p(),
                ));
                // If the number of properties equals the length of enumerable properties
                // we do not have to filter out non-enumerable ones
                let map = object.map();
                let nof_descriptors = map.number_of_own_descriptors();
                if *Ptr::to(&mut enum_keys.ulength()).value_move() != nof_descriptors as u32 {
                    if map.prototype().base.base.ne(ReadOnlyRoots::from_isolate(self.isolate)
                        .null_value()
                        .base
                        .base
                        .base)
                    {
                        let mut allow_gc = AllowGarbageCollection::new();
                        let descs =
                            <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), self.isolate);
                        let range = InternalIndexRange::new(nof_descriptors as usize);
                        let begin = range.begin();
                        let end = range.end();
                        while begin.ne(end) {
                            'next: {
                                let i = begin.deref();
                                let details = descs.get_details(i);
                                if !details.is_dont_enum() {
                                    break 'next;
                                }
                                self.add_shadowing_key_tagged(
                                    TaggedObject::from_tagged_impl(descs.get_key(i).base.base),
                                    allow_gc.p(),
                                );
                            }
                            begin.inc();
                        }
                    }
                }
            } else if is_js_global_object_heap_object(object.deref().base) {
                enum_keys = <DirectHandle<FixedArray>>::from_handle(get_own_enum_property_dictionary_keys::<
                    _,
                    GlobalDictionaryShape,
                    { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                    GlobalDictionaryShape,
                >(
                    self.isolate,
                    self.mode,
                    self.p(),
                    object,
                    cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object.deref())
                        .global_dictionary(ACQUIRE_LOAD),
                ));
            } else {
                enum_keys = <DirectHandle<FixedArray>>::from_handle(get_own_enum_property_dictionary_keys::<
                    _,
                    NameDictionaryShape,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    BaseShape<DirectHandle<Name>>,
                >(
                    self.isolate,
                    self.mode,
                    self.p(),
                    object,
                    object.property_dictionary(),
                ));
            }
            if is_js_module_namespace_heap_object(object.deref().base) {
                // Simulate [[GetOwnProperty]] for establishing enumerability, which
                // throws for uninitialized exports.
                let enum_keys_len = *Ptr::to(&mut enum_keys.ulength()).value_move();
                for i in 0..enum_keys_len {
                    let key = <DirectHandle<String>>::with_object(
                        cast::<String, Object, _, Tagged<String>>(enum_keys.get(i)),
                        self.isolate,
                    );
                    if cast::<JSModuleNamespace, JSObject, _, DirectHandle<JSModuleNamespace>>(object)
                        .get_export(self.isolate(), key)
                        .is_null()
                    {
                        return nothing::<bool>();
                    }
                }
            }
            // This won't leak the enum cache FixedArray even if is_from_enum_cache is
            // true.
            return_nothing_if_not_successful!(self.add_keys(enum_keys, AddKeyConversion::DO_NOT_CONVERT));
        } else if object.has_fast_properties() {
            let limit = object.map().number_of_own_descriptors();
            let descs = <DirectHandle<DescriptorArray>>::with_object(object.map().instance_descriptors(), self.isolate);
            // First collect the strings,
            let first_symbol = collect_own_property_names_internal::<true>(object, self.p(), descs, 0, limit);
            // then the symbols.
            if !first_symbol.to_bool() {
                return nothing::<bool>();
            }
            if *first_symbol.value_mut() != -1 {
                if !collect_own_property_names_internal::<false>(
                    object,
                    self.p(),
                    descs,
                    *first_symbol.value_mut(),
                    limit,
                )
                .to_bool()
                {
                    return nothing::<bool>();
                }
            }
        } else if is_js_global_object_heap_object(object.deref().base) {
            return_nothing_if_not_successful!(collect_keys_from_dictionary_global_dictionary(
                direct_handle_tagged(
                    cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object.deref())
                        .global_dictionary(ACQUIRE_LOAD),
                    self.isolate
                ),
                self.p()
            ));
        } else if not(collect_keys_from_dictionary_name_dictionary(
            direct_handle_tagged(object.property_dictionary(), self.isolate),
            self.p(),
        )) {
            return nothing::<bool>();
        }
        // Add the property keys from the interceptor.
        self.collect_interceptor_keys(object, IndexedOrNamed::Named)
    }

    pub unsafe fn collect_private_names(&self, object: DirectHandle<JSObject>) -> ExceptionStatus {
        rt::dcheck!(matches!(self.mode, KeyCollectionMode::OwnOnly));
        if object.has_fast_properties() {
            let limit = object.map().number_of_own_descriptors();
            let descs = <DirectHandle<DescriptorArray>>::with_object(object.map().instance_descriptors(), self.isolate);
            collect_own_property_names_internal::<false>(object, self.p(), descs, 0, limit);
        } else if is_js_global_object_heap_object(object.deref().base) {
            let status_enum_result = collect_keys_from_dictionary_global_dictionary(
                direct_handle_tagged(
                    cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object.deref())
                        .global_dictionary(ACQUIRE_LOAD),
                    self.isolate,
                ),
                self.p(),
            );
            if not(status_enum_result) {
                return status_enum_result;
            }
        } else {
            let status_enum_result = collect_keys_from_dictionary_name_dictionary(
                direct_handle_tagged(object.property_dictionary(), self.isolate),
                self.p(),
            );
            if not(status_enum_result) {
                return status_enum_result;
            }
        }
        ExceptionStatus::Success
    }

    pub unsafe fn collect_access_check_interceptor_keys(
        &self,
        access_check_info: DirectHandle<AccessCheckInfo>,
        object: DirectHandle<JSObject>,
    ) -> Maybe<bool> {
        if !self.skip_indices {
            if self
                .collect_interceptor_keys_internal(
                    object,
                    direct_handle_tagged(
                        cast::<InterceptorInfo, Union3<Smi, InterceptorInfo, Undefined>, _, Tagged<InterceptorInfo>>(
                            access_check_info.indexed_interceptor(),
                        ),
                        self.isolate,
                    ),
                    IndexedOrNamed::Indexed,
                )
                .is_empty()
            {
                return nothing::<bool>();
            }
        }
        if self
            .collect_interceptor_keys_internal(
                object,
                direct_handle_tagged(
                    cast::<InterceptorInfo, Union3<Smi, InterceptorInfo, Undefined>, _, Tagged<InterceptorInfo>>(
                        access_check_info.named_interceptor(),
                    ),
                    self.isolate,
                ),
                IndexedOrNamed::Named,
            )
            .is_empty()
        {
            return nothing::<bool>();
        }
        just(true)
    }

    /// Returns |true| on success, |false| if prototype walking should be stopped,
    /// |nothing| if an exception was thrown.
    pub unsafe fn collect_own_keys(&self, object: DirectHandle<JSObject>) -> Maybe<bool> {
        // Check access rights if required.
        if is_access_check_needed_heap_object(object.deref().base)
            && !self.isolate.may_access(DirectHandle::from_handle(self.isolate.native_context()), object)
        {
            // The cross-origin spec says that [[Enumerate]] shall return an empty
            // iterator when it doesn't have access...
            if matches!(self.mode, KeyCollectionMode::IncludePrototypes) {
                return just(false);
            }
            // ...whereas [[own_property_keys]] shall return allowlisted properties.
            rt::dcheck!(matches!(self.mode, KeyCollectionMode::OwnOnly));
            let mut access_check_info = <DirectHandle<AccessCheckInfo>>::new();
            let maybe_info = AccessCheckInfo::get(self.isolate, object);
            if !maybe_info.base.is_null() {
                access_check_info =
                    direct_handle_tagged::<AccessCheckInfo, _, Handle_2<AccessCheckInfo>>(maybe_info, self.isolate);
            }
            // We always have both kinds of interceptors or none.
            if !access_check_info.is_null()
                && access_check_info.named_interceptor().base.base.ne(TaggedObject::new().base)
            {
                maybe_return!(self.collect_access_check_interceptor_keys(access_check_info, object), nothing::<bool>());
            }
            return just(false);
        }
        if (self.filter & PRIVATE_NAMES_ONLY) as i32 != 0 {
            return_nothing_if_not_successful!(self.collect_private_names(object));
            return just(true);
        }
        if is_js_deferred_module_namespace_heap_object(object.deref().base) {
            let ns = cast::<JSDeferredModuleNamespace, JSObject, _, DirectHandle<JSDeferredModuleNamespace>>(object);
            if !matches!(ns.module().status(), ModuleStatus::Evaluated) {
                JSDeferredModuleNamespace::evaluate_module_sync(self.isolate, ns);
                let isolate = self.isolate;
                if isolate.has_exception() {
                    return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
                }
            }
        }
        if self.may_have_elements {
            maybe_return!(self.collect_own_element_indices(object), nothing::<bool>());
        }
        maybe_return!(self.collect_own_property_names(object), nothing::<bool>());
        just(true)
    }

    /// Might return directly the object's enum_cache, copy the result before using
    /// as an elements backing store for a JSObject.
    /// Does not throw for uninitialized exports in module namespace objects, so
    /// this has to be checked separately.
    pub unsafe fn get_own_enum_property_keys(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSObject>,
        is_from_enum_cache: Ptr<bool>,
    ) -> Handle_2<FixedArray> {
        if object.has_fast_properties() {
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
                Ptr::null(),
                object,
                cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(object.deref())
                    .global_dictionary(ACQUIRE_LOAD),
            )
        } else {
            get_own_enum_property_dictionary_keys::<
                _,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                BaseShape<DirectHandle<Name>>,
            >(isolate, KeyCollectionMode::OwnOnly, Ptr::null(), object, object.property_dictionary())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameComparator {
    pub isolate: Ptr<Isolate>,
}

impl NameComparator {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self { Self { isolate } }

    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: DirectHandle<Name>, key2: DirectHandle<Name>) -> bool {
        Name::equals_isolate(self.isolate, key1, key2)
    }
}

impl KeyAccumulator {
    /// https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-ownpropertykeys
    /// Returns |true| on success, |nothing| in case of exception.
    pub unsafe fn collect_own_js_proxy_keys(
        &self,
        receiver: DirectHandle<JSReceiver>,
        proxy: DirectHandle<JSProxy>,
    ) -> Maybe<bool> {
        stack_check!(self.isolate, nothing::<bool>());
        if self.filter == PRIVATE_NAMES_ONLY {
            return_nothing_if_not_successful!(collect_keys_from_dictionary_name_dictionary(
                direct_handle_tagged(proxy.property_dictionary(), self.isolate),
                self.p()
            ));
            return just(true);
        }
        // 1. Let handler be the value of the [[ProxyHandler]] internal slot of O.
        let handler = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(proxy.handler().base.base),
            self.isolate,
        );
        // 2. If handler is null, throw a TypeError exception.
        // 3. Assert: Type(handler) is Object.
        if proxy.is_revoked() {
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate
                        .factory()
                        .new_type_error_with_args_internalized_string(
                            MessageTemplate::ProxyRevoked,
                            self.isolate.factory().own_keys_string(),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 4. Let target be the value of the [[ProxyTarget]] internal slot of O.
        let target = <DirectHandle<JSReceiver>>::with_object(
            cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(proxy.target()),
            self.isolate,
        );
        // 5. Let trap be ? GetMethod(handler, "ownKeys").
        let mut trap = DirectHandle::<Object, Handle<Object>>::new();
        if !Object::get_method(
            self.isolate,
            cast::<JSReceiver, Object, _, _>(handler),
            DirectHandle::from_handle_internalized_string(self.isolate.factory().own_keys_string()),
        )
        .to_direct_handle_ptr(trap.p())
        {
            rt::dcheck!(self.isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 6. If trap is undefined, then
        if is_undefined_object(trap.deref_object()) {
            // 6a. Return target.[[OwnPropertyKeys]]().
            return self.collect_own_js_proxy_target_keys(proxy, target);
        }
        // 7. Let trapResultArray be Call(trap, handler, «target»).
        let mut trap_result_array = DirectHandle::<Object, Handle<Object>>::new();
        let mut args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_receiver(target)];
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_5!(
            trap_result_array.p(),
            Execution::call(self.isolate, trap, handler, vector_of_2(args.p()).to_vector())
        );
        // 8. Let trapResult be ? CreateListFromArrayLike(trapResultArray,
        //    «String, Symbol»).
        let mut trap_result = <DirectHandle<FixedArray>>::new();
        if !Object::create_list_from_array_like(self.isolate, trap_result_array, ElementTypes::StringAndSymbol)
            .to(trap_result.p())
        {
            rt::dcheck!(self.isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 9. If trapResult contains any duplicate entries, throw a TypeError
        // exception. Combine with step 18
        // 18. Let uncheckedResultKeys be a new List which is a copy of trapResult.
        rt::object!(set_zone = Zone::construct(self.isolate.allocator(), c"CollectOwnJSProxyKeys".p()));
        let present: i32 = 1;
        let gone: i32 = 0;
        rt::local!(
            unchecked_result_keys = TemplateHashMapImplNameComparator::construct_with_initial_capacity(
                DEFAULT_HASH_MAP_CAPACITY,
                NameComparator::new(self.isolate),
                ZoneAllocationPolicy::with_zone(set_zone)
            )
        );
        let mut unchecked_result_keys_size: i32 = 0;
        let trap_result_len = *Ptr::to(&mut trap_result.ulength()).value_move();
        for i in 0..trap_result_len {
            let key = Handle_2::with_object(cast::<Name, Object, _, Tagged<Name>>(trap_result.get(i)), self.isolate);
            let entry = unchecked_result_keys.lookup_or_insert(key.p(), key.ensure_hash());
            if entry.value != present {
                entry.m().value = present;
                unchecked_result_keys_size = unchecked_result_keys_size.wrapping_add(1);
            } else {
                // found dupes, throw exception
                self.isolate.throw(
                    TaggedObject::from_tagged_impl(
                        self.isolate
                            .factory()
                            .new_type_error(MessageTemplate::ProxyOwnKeysDuplicateEntries)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
        }
        // 10. Let extensibleTarget be ? IsExtensible(target).
        let maybe_extensible = JSReceiver::is_extensible(self.isolate, target);
        maybe_return!(maybe_extensible, nothing::<bool>());
        let extensible_target = maybe_extensible.from_just();
        // 11. Let targetKeys be ? target.[[OwnPropertyKeys]]().
        let mut target_keys = <DirectHandle<FixedArray>>::new();
        if !JSReceiver::own_property_keys(self.isolate, target).to(target_keys.p()) {
            rt::dcheck!(self.isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        // 12, 13. (Assert)
        // 14. Let targetConfigurableKeys be an empty List.
        // To save memory, we're reusing target_keys and will modify it in-place.
        let target_configurable_keys = target_keys;
        // 15. Let targetNonconfigurableKeys be an empty List.
        let target_keys_len = *Ptr::to(&mut target_keys.ulength()).value_move();
        let target_nonconfigurable_keys = <DirectHandle<FixedArray>>::from_handle(
            self.isolate.factory().new_fixed_array(target_keys_len, AllocationType::Young, AllocationHint::new()),
        );
        let mut nonconfigurable_keys_length: u32 = 0;
        // 16. Repeat, for each element key of targetKeys:
        for i in 0..target_keys_len {
            // 16a. Let desc be ? target.[[GetOwnProperty]](key).
            let mut desc = PropertyDescriptor::new();
            let found = JSReceiver::get_own_property_descriptor_isolate(
                self.isolate,
                target,
                direct_handle_tagged(target_keys.get(i), self.isolate),
                desc.p(),
            );
            maybe_return!(found, nothing::<bool>());
            // 16b. If desc is not undefined and desc.[[Configurable]] is false, then
            if found.from_just() && !desc.configurable() {
                // 16b i. Append key as an element of targetNonconfigurableKeys.
                target_nonconfigurable_keys.set_value(nonconfigurable_keys_length, target_keys.get(i), DEFAULT_MODE);
                nonconfigurable_keys_length = nonconfigurable_keys_length.wrapping_add(1);
                // The key was moved, null it out in the original list.
                target_keys.set(i, Smi::zero());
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
            return self.add_keys_from_js_proxy(proxy, trap_result);
        }
        // 18. (Done in step 9)
        // 19. Repeat, for each key that is an element of targetNonconfigurableKeys:
        for i in 0..nonconfigurable_keys_length {
            let raw_key = target_nonconfigurable_keys.get(i);
            let key = Handle_2::with_object(cast::<Name, Object, _, Tagged<Name>>(raw_key), self.isolate);
            // 19a. If key is not an element of uncheckedResultKeys, throw a
            //      type_error exception.
            let found = unchecked_result_keys.lookup(key.p(), key.hash());
            if found.is_null() || found.value == gone {
                self.isolate.throw(
                    TaggedObject::from_tagged_impl(
                        self.isolate
                            .factory()
                            .new_type_error_with_args_name_handle(MessageTemplate::ProxyOwnKeysMissing, key)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 19b. Remove key from uncheckedResultKeys.
            found.m().value = gone;
            unchecked_result_keys_size = unchecked_result_keys_size.wrapping_sub(1);
        }
        // 20. If extensibleTarget is true, return trapResult.
        if extensible_target {
            return self.add_keys_from_js_proxy(proxy, trap_result);
        }
        // 21. Repeat, for each key that is an element of targetConfigurableKeys:
        let target_configurable_keys_len = *Ptr::to(&mut target_configurable_keys.ulength()).value_move();
        for i in 0..target_configurable_keys_len {
            let raw_key = target_configurable_keys.get(i);
            if is_smi_object(raw_key) {
                // Zapped entry, was nonconfigurable.
                continue;
            }
            let key = Handle_2::with_object(cast::<Name, Object, _, Tagged<Name>>(raw_key), self.isolate);
            // 21a. If key is not an element of uncheckedResultKeys, throw a
            //      type_error exception.
            let found = unchecked_result_keys.lookup(key.p(), key.hash());
            if found.is_null() || found.value == gone {
                self.isolate.throw(
                    TaggedObject::from_tagged_impl(
                        self.isolate
                            .factory()
                            .new_type_error_with_args_name_handle(MessageTemplate::ProxyOwnKeysMissing, key)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return nothing::<bool>();
            }
            // 21b. Remove key from uncheckedResultKeys.
            found.m().value = gone;
            unchecked_result_keys_size = unchecked_result_keys_size.wrapping_sub(1);
        }
        // 22. If uncheckedResultKeys is not empty, throw a TypeError exception.
        if unchecked_result_keys_size != 0 {
            rt::dcheck!(unchecked_result_keys_size > 0);
            self.isolate.throw(
                TaggedObject::from_tagged_impl(
                    self.isolate.factory().new_type_error(MessageTemplate::ProxyOwnKeysNonExtensible).deref().base.base,
                ),
                Ptr::null(),
                false,
            );
            return nothing::<bool>();
        }
        // 23. Return trapResult.
        self.add_keys_from_js_proxy(proxy, trap_result)
    }

    pub unsafe fn collect_own_js_proxy_target_keys(
        &self,
        proxy: DirectHandle<JSProxy>,
        target: DirectHandle<JSReceiver>,
    ) -> Maybe<bool> {
        // TODO(cbruni): avoid creating another KeyAccumulator
        let mut keys = <DirectHandle<FixedArray>>::new();
        if !Self::get_keys_isolate(
            self.isolate,
            target,
            KeyCollectionMode::OwnOnly,
            ALL_PROPERTIES,
            GetKeysConversion::ConvertToString,
            self.is_for_in,
            self.skip_indices,
        )
        .to_direct_handle_direct_handle_ptr(keys.p())
        {
            rt::dcheck!(self.isolate.has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        let result = self.add_keys_from_js_proxy(proxy, keys);
        result
    }
}
