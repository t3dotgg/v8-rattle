// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-inl.h, src/objects/lookup.cc, src/objects/lookup.h

use crate::instance_types;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::{Maybe, just, just_copy, nothing};
use crate::lib::optional::optional_3;
use crate::src::base::small_vector;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::strong_alias::AllowAllocation;
use crate::src::builtins::builtins_utils::New;
use crate::src::common::assert_scope::AllowJSObjectModification;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, HOLE_NAN_INT64, RELAXED_LOAD, RELAXED_STORE, RELEASE_STORE, ShouldThrow, StoreOrigin,
};
use crate::src::copies::base::logging::{cmp_eq_impl_lhs_map, cmp_eq_impl_lhs_object_map};
use crate::src::execution::isolate::{Isolate, maybe_return, maybe_return_null};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::protectors::Protectors;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleJSObject, DirectHandleMap, DirectHandleSmiCell, Handle, Handle_2, UncheckedCast,
    direct_handle_tagged, direct_handle_tagged_local_isolate, handle,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::numbers::conversions::is_special_index;
use crate::src::objects::api_callbacks::{AccessCheckInfo, InterceptorInfo, get_holder_for_api};
use crate::src::objects::arguments::SloppyArgumentsElements;
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_direct_handle};
use crate::src::objects::contexts::ContextField;
use crate::src::objects::descriptor_array::{DescriptorArray, ENTRY, can_search, search};
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, GlobalDictionary, GlobalDictionaryShape,
    HAS_DETAILS, NameDictionary, NameDictionaryShape, NumberDictionary,
};
use crate::src::objects::elements_kind::{
    ElementsKind, get_holey_elements_kind, get_more_general_elements_kind, is_dictionary_elements_kind,
    is_frozen_elements_kind, is_holey_elements_kind, is_holey_elements_kind_for_read, is_nonextensible_elements_kind,
    is_sealed_elements_kind, is_smi_or_object_elements_kind, is_string_wrapper_elements_kind,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{BaseShape, HashTable, HashTableBase, MAX_CAPACITY, MAX_CAPACITY_2};
use crate::src::objects::heap_object::{
    BIT_FIELD_3, CAGE, CastTraitsAccessorPair, DESCRIPTORS, DESCRIPTORS_MASK, DESCRIPTORS_SHIFT, ELEMENTS, ENTRIES,
    FIRST, HeapObject, IS_DICTIONARY_MAP, KIND_SHIFT, LENGTH, PROPERTIES, PROTOTYPE, TAG, TYPE_AND_BITS,
    is_accessor_pair, is_fixed_array_heap_object, is_js_array_constructor, is_js_array_heap_object,
    is_js_array_iterator, is_js_array_iterator_prototype, is_js_function, is_js_global_object_heap_object,
    is_js_global_proxy, is_js_iterator_prototype, is_js_map_iterator_heap_object, is_js_map_iterator_prototype,
    is_js_object, is_js_object_heap_object, is_js_object_prototype, is_js_primitive_wrapper_heap_object,
    is_js_promise_constructor, is_js_promise_heap_object, is_js_promise_prototype, is_js_proxy_heap_object,
    is_js_receiver, is_js_regexp_constructor, is_js_regexp_heap_object, is_js_regexp_prototype, is_js_set_heap_object,
    is_js_set_iterator_heap_object, is_js_set_iterator_prototype, is_js_set_prototype, is_js_string_iterator,
    is_js_string_iterator_prototype, is_js_typed_array_heap_object, is_js_typed_array_prototype, is_map,
    is_number_dictionary_heap_object, is_property_cell_heap_object, is_string, is_string_heap_object,
    is_symbol_heap_object, is_typed_array_constructor, is_uninitialized_heap_number, is_wasm_object_heap_object,
    object_at, object_of, word,
};
use crate::src::objects::instance_type::{
    IS_NOT_INTERNALIZED_MASK, IS_NOT_STRING_MASK, is_any_wasm_object_map, is_internalized_string, is_js_array_map,
    is_js_global_object_map, is_js_global_proxy_map, is_js_module_namespace_map, is_js_proxy_map,
    is_maybe_read_only_js_object_map, is_thin_string, kNotInternalizedTag,
};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_objects::{JSGlobalObject, JSGlobalProxy, JSObject, JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{
    Object, PropertyNormalizationMode, WriteBarrierMode, is_special_receiver_map, is_string_wrapper_heap_object,
};
use crate::src::objects::oddball_predicates::{is_null, is_property_cell_hole_object, is_uninitialized_hole_object};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{
    DONT_ENUM, FROZEN, PropertyAttributes, PropertyCellType, PropertyConstness, PropertyDetails, PropertyKind,
    PropertyLocation, READ_ONLY, Representation, SEALED,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::string_table::StringTable;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, JSPrototype, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::strings::unicode::Latin1;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::elements_kind::is_fast_elements_kind, src::objects::heap_object::is_accessor_info,
    src::objects::heap_object::is_heap_number, src::objects::oddball_predicates::is_null_object,
    src::objects::oddball_predicates::is_the_hole_object,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyKey {
    pub name: DirectHandle<Name>,
    pub index: usize,
}

impl PropertyKey {
    #[inline]
    pub unsafe fn name(self) -> DirectHandle<Name> { self.name }

    #[inline]
    pub unsafe fn index(self) -> usize { self.index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupIterator {
    /// If configuration becomes mutable, update
    /// holder_is_receiver_or_hidden_prototype.
    pub configuration: LookupIteratorConfiguration,
    pub state: LookupIteratorState,
    pub has_property: bool,
    pub interceptor_state: InterceptorState,
    pub property_details: PropertyDetails,
    pub isolate: Ptr<Isolate>,
    pub name: DirectHandle<Name>,
    pub transition: DirectHandleMap,
    pub receiver: DirectHandle<JSAny, Handle<JSAny>>,
    pub holder: DirectHandle<JSReceiver>,
    pub lookup_start_object: DirectHandle<JSAny, Handle<JSAny>>,
    pub index: usize,
    pub number: InternalIndex,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LookupIteratorConfiguration {
    /// Configuration bits.
    Interceptor = 1 << 0,
    PrototypeChain = 1 << 1,
    /// Convenience combinations of bits.
    OWN_SKIP_INTERCEPTOR = 0,
    PROTOTYPE_CHAIN = 3,
}

impl LookupIteratorConfiguration {
    pub const OWN: Self = Self::Interceptor;

    pub const PROTOTYPE_CHAIN_SKIP_INTERCEPTOR: Self = Self::PrototypeChain;

    pub const DEFAULT: Self = Self::PROTOTYPE_CHAIN;
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LookupIteratorState {
    /// The property was not found by the iterator (this is a terminal state,
    /// iteration should not continue after hitting a not-found state).
    NOT_FOUND,
    /// This is an initial state of a lookup starting from primitive String.
    /// This case requires special handling since String is not a JSReceiver
    /// and we don't want to create a wrapper object just for this case.
    STRING_LOOKUP_START_OBJECT,
    /// Typed arrays have special handling for "canonical numeric index string"
    /// (https://tc39.es/ecma262/#sec-canonicalnumericindexstring), where not
    /// finding such an index (either because of OOB, or because it's not a valid
    /// integer index) immediately returns undefined, without walking the
    /// prototype (https://tc39.es/ecma262/#sec-typedarray-get).
    TYPED_ARRAY_INDEX_NOT_FOUND,
    /// The next lookup requires an access check -- we can continue iteration on
    /// a successful check, otherwise we should abort.
    ACCESS_CHECK,
    /// Interceptors are API-level hooks for optionally handling a lookup in
    /// embedder code -- if their handling returns false, then we should continue
    /// the iteration, though we should be conscious that an interceptor may have
    /// side effects despite returning false and might invalidate the lookup
    /// iterator state.
    INTERCEPTOR,
    /// Proxies are user-space hooks for handling lookups in JS code.
    /// https://tc39.es/ecma262/#proxy-exotic-object
    JSPROXY,
    /// Accessors are hooks for property getters/setters -- these can be
    /// user-space accessors (AccessorPair), or API accessors (AccessorInfo).
    ACCESSOR,
    /// Data properties are stored as data fields on an object (either properties
    /// or elements).
    DATA,
    /// wasm_gc objects are opaque in JS, and appear to have no properties.
    WASM_OBJECT,
    /// The property is being accessed to a deferred module namespace and we need
    /// to trigger evaluation of this module in some accesses.
    MODULE_NAMESPACE,
    /// A LookupIterator in the transition state is in the middle of performing
    /// a data transition (that is, as part of a data property write, updating
    /// the receiver and its map to allow the write).
    ///
    /// This state is not expected to be observed while performing a lookup.
    TRANSITION,
}

impl LookupIteratorState {
    /// Set state to BEFORE_PROPERTY to ensure that the next lookup will be a
    /// PROPERTY lookup.
    pub const BEFORE_PROPERTY: Self = Self::INTERCEPTOR;
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterceptorState {
    Uninitialized,
    SkipNonMasking,
    SkipNonMaskingOwnProperty,
    ProcessNonMasking,
}

impl LookupIterator {
    #[inline]
    pub unsafe fn restart(&self) {
        let state = InterceptorState::Uninitialized;
        if self.is_element() {
            Self::restart_internal_is_element(self.p().raw(), state);
        } else {
            Self::restart_internal_no_is_element(self.p().raw(), state);
        }
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn state(&self) -> LookupIteratorState { self.state }

    #[inline]
    pub unsafe fn index(&self) -> usize { self.index }

    #[inline]
    // DCHECK_LE(index, JSArray::MAX_ARRAY_INDEX);
    pub unsafe fn array_index(&self) -> u32 { self.index as u32 }

    /// Returns true if this LookupIterator has an index in the range
    /// [0, size_t::max).
    #[inline]
    pub unsafe fn is_element(&self) -> bool { self.index != Self::INVALID_INDEX }

    #[inline]
    pub unsafe fn is_found(&self) -> bool { !matches!(self.state, LookupIteratorState::NOT_FOUND) }

    #[inline]
    pub unsafe fn not_found(&self) {
        self.m().has_property = false;
        self.m().state = LookupIteratorState::NOT_FOUND;
    }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate.factory() }

    #[inline]
    pub unsafe fn get_receiver(&self) -> DirectHandle<JSAny, Handle<JSAny>> { self.receiver }

    #[inline]
    pub unsafe fn lookup_start_object(&self) -> DirectHandle<JSAny, Handle<JSAny>> { self.lookup_start_object }

    #[inline]
    pub unsafe fn check_prototype_chain(&self) -> bool {
        (self.configuration as i32 & LookupIteratorConfiguration::PrototypeChain as i32) != 0
    }

    #[inline]
    // DCHECK(has_property);
    pub unsafe fn property_details(&self) -> PropertyDetails { self.property_details }

    #[inline]
    pub unsafe fn property_attributes(&self) -> PropertyAttributes { self.property_details().attributes() }

    #[inline]
    pub unsafe fn is_configurable(&self) -> bool { self.property_details().is_configurable() }

    #[inline]
    pub unsafe fn is_read_only(&self) -> bool { self.property_details().is_read_only() }

    #[inline]
    pub unsafe fn is_enumerable(&self) -> bool { self.property_details().is_enumerable() }

    #[inline]
    pub unsafe fn representation(&self) -> Representation { self.property_details().representation() }

    #[inline]
    pub unsafe fn constness(&self) -> PropertyConstness { self.property_details().constness() }

    pub const INVALID_INDEX: usize = usize::MAX;

    #[inline]
    pub unsafe fn assume_valid_index(&self, index: usize) -> usize { index }

    #[inline]
    pub unsafe fn is_js_array_element(&self, is_element: bool) -> bool {
        is_element && self.index <= JSArray::MAX_ARRAY_INDEX as usize
    }

    pub unsafe fn start_raw<const IS_ELEMENT: bool>(p0: *mut Self)
    where
        Self: Start<IS_ELEMENT>,
    {
        <Self as Start<IS_ELEMENT>>::start(&(*p0))
    }

    #[inline]
    pub unsafe fn lookup_in_holder<const IS_ELEMENT: bool>(
        &self,
        map: Tagged<Map>,
        holder: Tagged<JSReceiver>,
    ) -> LookupIteratorState
    where
        Self: LookupInSpecialHolder<IS_ELEMENT> + LookupInRegularHolder<IS_ELEMENT>,
    {
        if is_special_receiver_map(map) {
            <Self as LookupInSpecialHolder<IS_ELEMENT>>::lookup_in_special_holder(self, map, holder)
        } else {
            <Self as LookupInRegularHolder<IS_ELEMENT>>::lookup_in_regular_holder(self, map, holder)
        }
    }

    #[inline]
    pub unsafe fn restart_lookup_for_non_masking_interceptors<const IS_ELEMENT: bool>(&self)
    where
        Self: RestartInternal<IS_ELEMENT>,
    {
        <Self as RestartInternal<IS_ELEMENT>>::restart_internal(self.p().raw(), InterceptorState::ProcessNonMasking);
    }

    #[inline]
    pub unsafe fn get_holder<T: Copy, U: Copy>(&self) -> DirectHandle<T, U>
    where
        U: New,
    {
        // DCHECK(is_found());
        // Holder is not initialized in this state and one should use
        // lookup_start_object() instead.
        // DCHECK_NE(state, STRING_LOOKUP_START_OBJECT);
        cast::<T, JSReceiver, _, _>(self.holder)
    }

    #[inline]
    pub unsafe fn get_store_target<T: Copy, U: Copy>(&self) -> DirectHandle<T, U>
    where
        U: small_vector::New<Handle_2<JSGlobalObject>, JSGlobalObject> + New,
    {
        // DCHECK(is_js_receiver(*receiver));
        if is_js_global_proxy(self.receiver.deref().base) {
            let prototype =
                cast::<JSGlobalProxy, JSAny, _, Tagged<JSGlobalProxy>>(self.receiver.deref()).map().prototype().base;
            if is_js_global_object_heap_object(prototype) {
                return DirectHandle::<T, U>::from_direct_handle_js_global_object(direct_handle_tagged(
                    cast::<JSGlobalObject, HeapObject, _, Tagged<JSGlobalObject>>(prototype),
                    self.isolate,
                ));
            }
        }
        cast::<T, JSAny, _, _>(self.receiver)
    }

    pub unsafe fn reload_property_information<const IS_ELEMENT: bool>(&self)
    where
        Self: LookupInSpecialHolder<IS_ELEMENT> + LookupInRegularHolder<IS_ELEMENT>,
    {
        self.m().state = LookupIteratorState::BEFORE_PROPERTY;
        self.m().interceptor_state = InterceptorState::Uninitialized;
        self.m().state = self.lookup_in_holder::<IS_ELEMENT>(self.holder.map(), self.holder.deref());
        // DCHECK(is_found() || !holder->has_fast_properties());
    }

    #[inline]
    pub unsafe fn check_interceptor(&self) -> bool {
        (self.configuration as i32 & LookupIteratorConfiguration::Interceptor as i32) != 0
    }

    pub unsafe fn get_root_for_non_js_receiver_raw(p0: *const Self) -> Tagged<JSReceiver> {
        (*p0).get_root_for_non_js_receiver()
    }
}

pub trait Start<const IS_ELEMENT: bool>: Sized {
    unsafe fn start(&self);
}

pub trait LookupInSpecialHolder<const IS_ELEMENT: bool>: Sized {
    unsafe fn lookup_in_special_holder(&self, map: Tagged<Map>, holder: Tagged<JSReceiver>) -> LookupIteratorState;
}

pub trait LookupInRegularHolder<const IS_ELEMENT: bool>: Sized {
    unsafe fn lookup_in_regular_holder(&self, map: Tagged<Map>, holder: Tagged<JSReceiver>) -> LookupIteratorState;
}

pub trait RestartInternal<const IS_ELEMENT: bool>: Sized {
    unsafe fn restart_internal(this: *mut LookupIterator, interceptor_state: InterceptorState);
}

/// Similar to the LookupIterator, but for concurrent accesses from a background
/// thread.
///
/// Note: This is a work in progress, intended to bundle code related to
/// concurrent lookups here. In its current state, the class is obviously not an
/// 'iterator'. Still, keeping the name for now, with the intent to clarify
/// names and implementation once we've gotten some experience with more
/// involved logic.
/// TODO(jgruber, v8:7790): Consider using a LookupIterator-style interface.
/// TODO(jgruber, v8:7790): Consider merging back into the LookupIterator once
/// functionality and constraints are better known.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentLookupIterator {
    pub _empty: u8,
}

/// Tri-state to distinguish between 'not-present' and 'who-knows' failures.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConcurrentLookupIteratorResult {
    /// The value was found.
    Present,
    /// No value exists.
    NotPresent,
    /// The operation can't be completed.
    GaveUp,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SearchCachedProperty {
    Yes,
    No,
}

impl LookupIterator {
    // Include the non-inl header before the rest of the headers.

    // Include other inline headers *after* including lookup.h, such that e.g. the
    // definition of LookupIterator is available (and this comment prevents
    // clang-format from merging that include into the following ones).

    /// {name} is guaranteed to be a property name (and not e.g. "123").
    /// TODO(leszeks): Port these constructors to use JSAny.
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Name>,
        configuration: LookupIteratorConfiguration,
    ) {
        Self::construct_with_index_and_name(
            self.p().raw(),
            isolate.raw(),
            receiver,
            name,
            Self::INVALID_INDEX,
            receiver,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn construct_with_lookup_start_object(
        &self,
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Name>,
        lookup_start_object: DirectHandle<JSAny, Handle<JSAny>>,
        configuration: LookupIteratorConfiguration,
    ) {
        Self::construct_with_index_and_name(
            self.p().raw(),
            isolate.raw(),
            receiver,
            name,
            Self::INVALID_INDEX,
            lookup_start_object,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn construct_with_index(
        &self,
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        index: usize,
        configuration: LookupIteratorConfiguration,
    ) {
        Self::construct_with_index_and_name(
            self.p().raw(),
            isolate.raw(),
            receiver,
            DirectHandle::new(),
            self.assume_valid_index(index),
            receiver,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn construct_with_index_and_lookup_start_object(
        &self,
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        index: usize,
        lookup_start_object: DirectHandle<JSAny, Handle<JSAny>>,
        configuration: LookupIteratorConfiguration,
    ) {
        Self::construct_with_index_and_name(
            self.p().raw(),
            isolate.raw(),
            receiver,
            DirectHandle::new(),
            self.assume_valid_index(index),
            lookup_start_object,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn construct_with_key(
        &self,
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        key: PropertyKey,
        configuration: LookupIteratorConfiguration,
    ) {
        Self::construct_with_index_and_name(
            self.p().raw(),
            isolate.raw(),
            receiver,
            key.name(),
            key.index(),
            receiver,
            configuration,
        );
    }

    #[inline]
    pub unsafe fn construct_with_key_and_lookup_start_object(
        &self,
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        key: PropertyKey,
        lookup_start_object: DirectHandle<JSAny, Handle<JSAny>>,
        configuration: LookupIteratorConfiguration,
    ) {
        Self::construct_with_index_and_name(
            self.p().raw(),
            isolate.raw(),
            receiver,
            key.name(),
            key.index(),
            lookup_start_object,
            configuration,
        );
    }

    // This private constructor is the central bottleneck that all the other
    // constructors use.
    #[inline(always)]
    pub unsafe fn construct_with_index_and_name(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Name>,
        index: usize,
        lookup_start_object: DirectHandle<JSAny, Handle<JSAny>>,
        configuration: LookupIteratorConfiguration,
    ) {
        if index == Self::INVALID_INDEX {
            with_name(this, isolate, receiver, name, lookup_start_object, configuration);
        } else if index <= JSObject::MAX_ELEMENT_INDEX as usize {
            with_index(this, isolate, receiver, name, index, lookup_start_object, configuration);
        } else {
            with_large_index(this, isolate, receiver, name, index, lookup_start_object, configuration);
        }
    }
}

impl PropertyKey {
    #[inline]
    // DCHECK_EQ(index, static_cast<uint64_t>(index));
    pub unsafe fn new(isolate: Ptr<Isolate>, index: f64) -> Self {
        Self { name: DirectHandle::new(), index: rt::f64_to_usize(index) }
    }

    /// Shortcut for constructing PropertyKey from an active LookupIterator.
    #[inline]
    // DCHECK_IMPLIES(index == LookupIterator::INVALID_INDEX, !name.is_null());
    pub unsafe fn with_name(isolate: Ptr<Isolate>, name: DirectHandle<Name>, index: usize) -> Self {
        Self { name, index }
    }

    /// {name} might be a string representation of an element index.
    #[inline]
    pub unsafe fn construct_direct_handle(&self, isolate: Ptr<Isolate>, name: DirectHandle<Name>) {
        self.m().name = <DirectHandle<Name>>::new();
        if name.as_integer_index(self.index.p()) {
            self.m().name = name;
        } else {
            self.m().index = LookupIterator::INVALID_INDEX;
            self.m().name = isolate.factory().internalize_name_name_2(name);
        }
    }

    #[inline]
    pub unsafe fn construct_handle(&self, isolate: Ptr<Isolate>, name: Handle_2<Name>) {
        self.m().name = <DirectHandle<Name>>::new();
        if name.as_integer_index(self.index.p()) {
            self.m().name = <DirectHandle<Name>>::from_handle(name);
        } else {
            self.m().index = LookupIterator::INVALID_INDEX;
            self.m().name = <DirectHandle<Name>>::from_handle(isolate.factory().internalize_name_name(name));
        }
    }

    /// {valid_key} is a Name or Number.
    #[inline]
    pub unsafe fn construct_direct_handle_2<T: Copy>(
        &self,
        isolate: Ptr<Isolate>,
        valid_key: DirectHandle<T, Handle<T>>,
    ) {
        self.m().name = <DirectHandle<Name>>::new();
        let mut valid_obj = cast::<Object, T, _, DirectHandle<Object, Handle<Object>>>(valid_key);
        // DCHECK(is_name(*valid_obj) || IsNumber(*valid_obj));
        if Object::to_integer_index(valid_obj.deref_object(), self.index.p()) {
            return;
        }
        if is_number(valid_obj.deref_object()) {
            // Negative or out of range -> treat as named property.
            valid_obj = DirectHandle::<Object, Handle<Object>>::from_handle_string(
                isolate.factory().number_to_string_with_number(valid_obj, NumberCacheMode::Both),
            );
        }
        // DCHECK(is_name(*valid_obj));
        self.m().name = cast::<Name, Object, _, DirectHandle<Name>>(valid_obj);
        if !self.name.as_integer_index(self.index.p()) {
            self.m().index = LookupIterator::INVALID_INDEX;
            self.m().name = isolate.factory().internalize_name_name_2(self.name);
        }
    }

    #[inline]
    pub unsafe fn construct<T_2: Copy, T: Copy>(&self, isolate: Ptr<Isolate>, valid_key: T)
    where
        T: UncheckedCast<Handle<Object>, Object, T_2>,
    {
        self.m().name = <DirectHandle<Name>>::new();
        let mut valid_obj = cast::<Object, T_2, _, Handle<Object>>(valid_key);
        // DCHECK(is_name(*valid_obj) || IsNumber(*valid_obj));
        if Object::to_integer_index(valid_obj.deref_object(), self.index.p()) {
            return;
        }
        if is_number(valid_obj.deref_object()) {
            // Negative or out of range -> treat as named property.
            valid_obj = Handle::<Object>::from_handle(
                isolate
                    .factory()
                    .number_to_string_with_number(DirectHandle::from_handle(valid_obj), NumberCacheMode::Both),
            );
        }
        // DCHECK(is_name(*valid_obj));
        self.m().name =
            <DirectHandle<Name>>::from_handle(cast::<Name, Object, Handle<Object>, Handle_2<Name>>(valid_obj));
        if !self.name.as_integer_index(self.index.p()) {
            self.m().index = LookupIterator::INVALID_INDEX;
            self.m().name = isolate.factory().internalize_name_name_2(self.name);
        }
    }

    /// {key} could be anything.
    pub unsafe fn construct_with_success_direct_handle(
        &self,
        isolate: Ptr<Isolate>,
        key: DirectHandle<Object, Handle<Object>>,
        success: Ptr<bool>,
    ) {
        self.m().name = <DirectHandle<Name>>::new();
        if Object::to_integer_index(key.deref_object(), self.index.p()) {
            *success.m() = true;
            return;
        }
        *success.m() = Object::to_name_direct_handle(isolate, key).to_handle(self.name.p());
        if !*success {
            // DCHECK(isolate->has_exception());
            self.m().index = LookupIterator::INVALID_INDEX;
            return;
        }
        if !self.name.as_integer_index(self.index.p()) {
            // Make sure the name is internalized.
            self.m().name = isolate.factory().internalize_name_name_2(self.name);
            // {as_integer_index} may modify {index} before deciding to fail.
            self.m().index = LookupIterator::INVALID_INDEX;
        }
    }

    pub unsafe fn construct_with_success_handle(&self, isolate: Ptr<Isolate>, key: Handle<Object>, success: Ptr<bool>) {
        self.m().name = <DirectHandle<Name>>::new();
        if Object::to_integer_index(key.deref_object(), self.index.p()) {
            *success.m() = true;
            return;
        }
        *success.m() = Object::to_name_handle(isolate, key).to_handle_direct_handle(self.name.p());
        if !*success {
            // DCHECK(isolate->has_exception());
            self.m().index = LookupIterator::INVALID_INDEX;
            return;
        }
        if !self.name.as_integer_index(self.index.p()) {
            // Make sure the name is internalized.
            self.m().name = isolate.factory().internalize_name_name_2(self.name);
            // {as_integer_index} may modify {index} before deciding to fail.
            self.m().index = LookupIterator::INVALID_INDEX;
        }
    }

    #[inline]
    pub unsafe fn is_element(self) -> bool { self.index != LookupIterator::INVALID_INDEX }

    #[inline]
    pub unsafe fn get_name(&self, isolate: Ptr<Isolate>) -> DirectHandle<Name> {
        if self.name.is_null() {
            rt::dcheck!(self.is_element());
            self.m().name =
                <DirectHandle<Name>>::from_handle_string(isolate.factory().size_to_string(self.index, true));
        }
        self.name
    }
}

impl LookupIterator {
    #[inline]
    // DCHECK_IMPLIES(holder.is_null(), !is_element());
    // DCHECK_IMPLIES(!holder.is_null(), !is_element(*holder));
    pub unsafe fn name(&self) -> DirectHandle<Name> { self.name }

    /// Same as name() but with relaxed DCHECKs for transition case.
    #[inline]
    // DCHECK_IMPLIES(holder.is_null(), !is_element());
    pub unsafe fn name_for_transition(&self) -> DirectHandle<Name> { self.name }

    #[inline]
    pub unsafe fn get_name(&self) -> DirectHandle<Name> {
        if self.name.is_null() {
            rt::dcheck!(self.is_element());
            self.m().name = <DirectHandle<Name>>::from_handle_string(self.factory().size_to_string(self.index, true));
        }
        self.name
    }

    /// Helper method for creating a copy of of the iterator.
    #[inline]
    pub unsafe fn get_key(&self) -> PropertyKey { PropertyKey::with_name(self.isolate, self.name, self.index) }

    /// Returns true if this LookupIterator has an index that counts as an
    /// element for the given object (up to MAX_ARRAY_INDEX for JSArrays,
    /// any integer for JSTypedArrays).
    #[inline]
    pub unsafe fn is_element_with_object(&self, object: Tagged<JSReceiver>) -> bool {
        self.index <= JSObject::MAX_ELEMENT_INDEX as usize
            || (self.index != Self::INVALID_INDEX && object.map().has_any_typed_array_or_wasm_array_elements())
    }

    #[inline]
    pub unsafe fn is_any_private_name(&self) -> bool { !self.is_element() && self.name().is_any_private_name() }

    #[inline]
    pub unsafe fn is_dictionary_holder(&self) -> bool { !self.holder.has_fast_properties() }

    #[inline]
    // DCHECK_EQ(TRANSITION, state);
    pub unsafe fn transition_map(&self) -> DirectHandle<Map> {
        cast::<Map, Union<Map, PropertyCell>, _, _>(self.transition)
    }

    #[inline]
    // DCHECK_EQ(TRANSITION, state);
    pub unsafe fn transition_cell(&self) -> DirectHandle<PropertyCell> {
        cast::<PropertyCell, Union<Map, PropertyCell>, _, _>(self.transition)
    }

    /// PROPERTY
    #[inline]
    pub unsafe fn extending_non_extensible(&self, receiver: DirectHandle<JSReceiver>) -> bool {
        // DCHECK(receiver.is_identical_to(get_store_target<JSReceiver>()));
        let receiver_map = receiver.map();
        if receiver_map.is_extensible() {
            return false;
        }
        // Extending with elements and non-private properties is not allowed.
        if self.is_element() || !self.name.is_any_private() {
            return true;
        }
        // These JSObject types are wrappers around a set of primitive values
        // and exist only for the purpose of passing the data across V8 Api.
        // They are not supposed to be ever leaked to user JS code.
        check!(!is_maybe_read_only_js_object_map(receiver_map), c"!IsMaybeReadOnlyJSObjectMap(receiver_map)");
        // Wasm objects have a fixed layout and must never transition their map.
        if is_any_wasm_object_map(receiver_map) {
            return true;
        }
        // Extending non-extensible objects with private fields is currently allowed,
        // but we're disallowing it soon.
        // DCHECK(!receiver_map->is_extensible());
        // DCHECK(name->is_any_private());
        // Internal private symbols are engine implementation details and can always
        // be added to non-extensible objects.
        if self.name.is_private_internal() {
            return false;
        }
        // DCHECK(name->is_any_private_name());
        self.isolate().count_usage(UseCounterFeature::ExtendingNonExtensibleWithPrivate);
        V8_FLAGS.js_nonextensible_applies_to_private.to_value()
    }

    #[inline]
    pub unsafe fn is_cacheable_transition(&self) -> bool {
        rt::dcheck!(matches!(self.state, LookupIteratorState::TRANSITION));
        if is_property_cell_heap_object(self.transition.deref_2().base)
            || (self.transition_map().is_dictionary_map()
                && !self.get_store_target::<JSReceiver, Handle_2<JSReceiver>>().has_fast_properties())
        {
            return true;
        }
        let back_pointer = TaggedObject::from_tagged_impl(self.transition_map().get_back_pointer().base);
        if is_map(back_pointer) {
            let _cmp = cmp_eq_impl_lhs_object_map(
                back_pointer,
                self.get_store_target::<JSReceiver, Handle_2<JSReceiver>>().map(),
            );
            rt::check!(_cmp, v8_fatal, c"back_pointer == GetStoreTarget<JSReceiver>()->map()");
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn update_protector_isolate(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Name>,
        value: MaybeDirectHandle<Object>,
        old_value: MaybeDirectHandle<Object>,
    ) {
        // DCHECK(is_internalized_string(*name) || IsSymbol(*name));
        // This check must be kept in sync with
        // CodeStubAssembler::check_for_associated_protector!
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let maybe_protector = roots.is_name_for_protector(name.deref().base);
        if maybe_protector {
            Self::internal_update_protector(isolate, receiver, name, value, old_value);
        }
    }

    #[inline]
    pub unsafe fn update_protector(&self, value: MaybeDirectHandle<Object>, old_value: MaybeDirectHandle<Object>) {
        if self.is_element() {
            return;
        }
        Self::update_protector_isolate(self.isolate, self.receiver, self.name, value, old_value);
    }

    #[inline]
    // DCHECK(!holder.is_null());
    // DCHECK(!is_element(*holder));
    // DCHECK(has_property);
    // DCHECK(holder->has_fast_properties());
    pub unsafe fn descriptor_number(&self) -> InternalIndex { self.number }

    #[inline]
    // DCHECK(!holder.is_null());
    // DCHECK(!is_element(*holder));
    // DCHECK(has_property);
    // DCHECK(!holder->has_fast_properties());
    pub unsafe fn dictionary_entry(&self) -> InternalIndex { self.number }

    #[inline]
    pub unsafe fn get_interceptor_with_holder_no_is_element(
        &self,
        holder: Tagged<JSObject>,
    ) -> Tagged<InterceptorInfo> {
        holder.get_named_interceptor()
    }

    #[inline]
    pub unsafe fn get_interceptor_with_holder_is_element(&self, holder: Tagged<JSObject>) -> Tagged<InterceptorInfo> {
        if self.index <= JSObject::MAX_ELEMENT_INDEX as usize {
            holder.get_indexed_interceptor()
        } else {
            holder.get_named_interceptor()
        }
    }

    #[inline]
    pub unsafe fn get_interceptor(&self) -> DirectHandle<InterceptorInfo> {
        rt::dcheck!(matches!(self.state, LookupIteratorState::INTERCEPTOR));
        let holder = cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(self.holder.deref());
        let result: Tagged<InterceptorInfo> = if self.is_element_with_object(Tagged::from_tagged(holder)) {
            self.get_interceptor_with_holder_is_element(holder)
        } else {
            self.get_interceptor_with_holder_no_is_element(holder)
        };
        direct_handle_tagged(result, self.isolate)
    }
}

impl Object {
    #[inline]
    pub unsafe fn get_property_isolate(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Name>,
    ) -> MaybeHandle<Self> {
        rt::local!(it = LookupIterator::construct(isolate, object, name, LookupIteratorConfiguration::DEFAULT));
        if !it.is_found() {
            return MaybeHandle::from_handle(it.factory().undefined_value());
        }
        Self::get_property(it, false)
    }

    #[inline]
    pub unsafe fn get_element(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        index: u32,
    ) -> MaybeHandle<Self> {
        rt::local!(
            it = LookupIterator::construct_with_index(
                isolate,
                object,
                index as usize,
                LookupIteratorConfiguration::DEFAULT
            )
        );
        if !it.is_found() {
            return MaybeHandle::from_handle(it.factory().undefined_value());
        }
        Self::get_property(it, false)
    }

    #[inline]
    pub unsafe fn set_element(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        index: u32,
        value: DirectHandle<Self, Handle<Self>>,
        should_throw: ShouldThrow,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(
            it = LookupIterator::construct_with_index(
                isolate,
                object,
                index as usize,
                LookupIteratorConfiguration::DEFAULT
            )
        );
        maybe_return_null!(Self::set_property(it, value, StoreOrigin::MaybeKeyed, just_copy(should_throw)));
        MaybeDirectHandle::from_direct_handle_2(value)
    }

    #[inline]
    pub unsafe fn get_property_or_element(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Name>,
    ) -> MaybeHandle<Self> {
        Self::get_property_or_element_property_key(isolate, object, {
            rt::local!(v = PropertyKey::construct_direct_handle(isolate, name));
            *v
        })
    }

    #[inline]
    pub unsafe fn get_property_or_element_property_key(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        key: PropertyKey,
    ) -> MaybeHandle<Self> {
        rt::local!(it = LookupIterator::construct_with_key(isolate, object, key, LookupIteratorConfiguration::DEFAULT));
        Self::get_property(it, false)
    }

    #[inline]
    pub unsafe fn set_property_or_element(
        isolate: Ptr<Isolate>,
        object: DirectHandle<JSAny, Handle<JSAny>>,
        key: PropertyKey,
        value: DirectHandle<Self, Handle<Self>>,
        should_throw: Maybe<ShouldThrow>,
        store_origin: StoreOrigin,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(it = LookupIterator::construct_with_key(isolate, object, key, LookupIteratorConfiguration::DEFAULT));
        maybe_return_null!(Self::set_property(it, value, store_origin, should_throw));
        MaybeDirectHandle::from_direct_handle_2(value)
    }
}

impl LookupIterator {
    pub unsafe fn start_no_is_element(&self) {
        if is_js_receiver(self.lookup_start_object.deref().base) {
            self.m().holder = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(self.lookup_start_object);
        } else {
            // Strings are the only non-JSReceiver objects with properties (only
            // elements and 'length') directly on the wrapper. Inline the lookup
            // implementation here.
            if is_string(self.lookup_start_object.deref().base)
                && self.name.deref().base.base.eq(ReadOnlyRoots::from_isolate(self.isolate)
                    .length_string()
                    .base
                    .base
                    .base)
            {
                self.m().has_property = true;
                self.m().state = LookupIteratorState::STRING_LOOKUP_START_OBJECT;
                return;
            }
            if !self.check_prototype_chain() {
                // This is an attempt to perform an own property lookup on a
                // non-JSReceiver that doesn't have any properties.
                // DCHECK(!is_js_receiver(*lookup_start_object));
                self.m().has_property = false;
                self.m().state = LookupIteratorState::NOT_FOUND;
                return;
            }
            self.m().holder = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
                self.get_root_for_non_js_receiver(),
                self.isolate,
            );
        }
        // This is a regular JSReceiver lookup.
        self.m().has_property = false;
        self.m().state = LookupIteratorState::NOT_FOUND;
        let holder = self.holder.deref();
        let map = holder.map();
        self.m().state = self.lookup_in_holder::<false>(map, holder);
        if self.is_found() {
            return;
        }
        self.next_internal_no_is_element(map, holder);
    }

    pub unsafe fn start_is_element(&self) {
        if is_js_receiver(self.lookup_start_object.deref().base) {
            self.m().holder = cast::<JSReceiver, JSAny, _, DirectHandle<JSReceiver>>(self.lookup_start_object);
        } else {
            // Strings are the only non-JSReceiver objects with properties (only
            // elements and 'length') directly on the wrapper. Inline the lookup
            // implementation here.
            if is_string(self.lookup_start_object.deref().base)
                && self.index
                    < cast::<String, JSAny, _, Tagged<String>>(self.lookup_start_object.deref()).length() as usize
            {
                self.m().has_property = true;
                self.m().state = LookupIteratorState::STRING_LOOKUP_START_OBJECT;
                return;
            }
            if !self.check_prototype_chain() {
                // This is an attempt to perform an own property lookup on a
                // non-JSReceiver that doesn't have any properties.
                // DCHECK(!is_js_receiver(*lookup_start_object));
                self.m().has_property = false;
                self.m().state = LookupIteratorState::NOT_FOUND;
                return;
            }
            self.m().holder = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(
                self.get_root_for_non_js_receiver(),
                self.isolate,
            );
        }
        // This is a regular JSReceiver lookup.
        self.m().has_property = false;
        self.m().state = LookupIteratorState::NOT_FOUND;
        let holder = self.holder.deref();
        let map = holder.map();
        self.m().state = self.lookup_in_holder::<true>(map, holder);
        if self.is_found() {
            return;
        }
        self.next_internal_is_element(map, holder);
    }
}

rt::forward!(LookupIterator as Start<false>: start(&self) = Self::start_no_is_element);
rt::forward!(LookupIterator as Start<true>: start(&self) = Self::start_is_element);

impl LookupIterator {
    pub unsafe fn next(&self) {
        rt::dcheck!(!matches!(self.state, LookupIteratorState::JSPROXY));
        rt::dcheck!(!matches!(self.state, LookupIteratorState::TRANSITION));
        rt::dcheck!(!matches!(self.state, LookupIteratorState::NOT_FOUND));
        rt::dcheck!(!matches!(self.state, LookupIteratorState::STRING_LOOKUP_START_OBJECT));
        self.m().has_property = false;
        let holder = self.holder.deref();
        let map = holder.map();
        if is_special_receiver_map(map) {
            self.m().state = if self.is_element() {
                self.lookup_in_special_holder_is_element(map, holder)
            } else {
                self.lookup_in_special_holder_no_is_element(map, holder)
            };
            if self.is_found() {
                return;
            }
        } else {
            self.m().state = LookupIteratorState::NOT_FOUND;
        }
        if self.is_element() {
            self.next_internal_is_element(map, holder);
        } else {
            self.next_internal_no_is_element(map, holder);
        }
    }

    pub unsafe fn next_internal_no_is_element(&self, orig_map: Tagged<Map>, mut holder: Tagged<JSReceiver>) {
        let _cmp = matches!(self.state, LookupIteratorState::NOT_FOUND);
        rt::check!(_cmp, v8_fatal, c"NOT_FOUND == state_");
        let mut map = orig_map;
        loop {
            'next: {
                let maybe_holder = self.next_holder(map);
                if maybe_holder.base.is_null() {
                    let on = self.interceptor_state;
                    match on {
                        // We're at the end of the chain, and haven't found anything, so
                        // non-masking interceptors can be applied.
                        InterceptorState::SkipNonMasking | InterceptorState::SkipNonMaskingOwnProperty => {
                            if on == InterceptorState::SkipNonMasking {
                                // If we've found a non-masking interceptor, but we're not checking
                                // the prototype chain, we need to do this now.
                                if !self.check_prototype_chain() {
                                    self.m().interceptor_state = InterceptorState::SkipNonMaskingOwnProperty;
                                    break 'next;
                                }
                            }
                            self.restart_lookup_for_non_masking_interceptors::<false>();
                            return;
                        }
                        _ => {}
                    }
                    self.m().state = LookupIteratorState::NOT_FOUND;
                    if holder.base.base.ne(self.holder.deref().base.base) {
                        self.m().holder =
                            direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(holder, self.isolate);
                    }
                    return;
                }
                holder = maybe_holder;
                map = holder.map();
                self.m().state = self.lookup_in_holder::<false>(map, holder);
                if matches!(self.interceptor_state, InterceptorState::SkipNonMaskingOwnProperty) && self.is_found() {
                    // In theory we also need to check JSPROXY but since the iterator doesn't
                    // know which question to ask, we assume the lookup succeeds.
                    match self.state {
                        // https://webidl.spec.whatwg.org/#dfn-named-property-visibility says a
                        // second named interceptor on the prototype chain is invisible. This
                        // only applies to named interceptors, not indexed ones.
                        LookupIteratorState::INTERCEPTOR => break 'next,
                        LookupIteratorState::ACCESS_CHECK => {
                            // If an access check fails, we assume the lookup succeeds.
                            if self.has_access() {
                                break 'next;
                            }
                        }
                        _ => {}
                    }
                    // We need fully reset state, since this is not a true hit.
                    self.m().number = InternalIndex::not_found();
                    self.m().property_details = PropertyDetails::empty(PropertyCellType::NO_CELL);
                    self.m().state = LookupIteratorState::NOT_FOUND;
                    if holder.base.base.ne(self.holder.deref().base.base) {
                        self.m().holder =
                            direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(holder, self.isolate);
                    }
                    return;
                }
            }
            if self.is_found() {
                break;
            }
        }
        self.m().holder = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(holder, self.isolate);
    }

    pub unsafe fn next_internal_is_element(&self, orig_map: Tagged<Map>, mut holder: Tagged<JSReceiver>) {
        let _cmp = matches!(self.state, LookupIteratorState::NOT_FOUND);
        rt::check!(_cmp, v8_fatal, c"NOT_FOUND == state_");
        let mut map = orig_map;
        loop {
            'next: {
                let maybe_holder = self.next_holder(map);
                if maybe_holder.base.is_null() {
                    let on = self.interceptor_state;
                    match on {
                        // We're at the end of the chain, and haven't found anything, so
                        // non-masking interceptors can be applied.
                        InterceptorState::SkipNonMasking | InterceptorState::SkipNonMaskingOwnProperty => {
                            if on == InterceptorState::SkipNonMasking {
                                // If we've found a non-masking interceptor, but we're not checking
                                // the prototype chain, we need to do this now.
                                if !self.check_prototype_chain() {
                                    self.m().interceptor_state = InterceptorState::SkipNonMaskingOwnProperty;
                                    break 'next;
                                }
                            }
                            self.restart_lookup_for_non_masking_interceptors::<true>();
                            return;
                        }
                        _ => {}
                    }
                    self.m().state = LookupIteratorState::NOT_FOUND;
                    if holder.base.base.ne(self.holder.deref().base.base) {
                        self.m().holder =
                            direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(holder, self.isolate);
                    }
                    return;
                }
                holder = maybe_holder;
                map = holder.map();
                self.m().state = self.lookup_in_holder::<true>(map, holder);
                if matches!(self.interceptor_state, InterceptorState::SkipNonMaskingOwnProperty) && self.is_found() {
                    // In theory we also need to check JSPROXY but since the iterator doesn't
                    // know which question to ask, we assume the lookup succeeds.
                    match self.state {
                        // https://webidl.spec.whatwg.org/#dfn-named-property-visibility says a
                        // second named interceptor on the prototype chain is invisible. This
                        // only applies to named interceptors, not indexed ones.
                        LookupIteratorState::INTERCEPTOR => {}
                        LookupIteratorState::ACCESS_CHECK => {
                            // If an access check fails, we assume the lookup succeeds.
                            if self.has_access() {
                                break 'next;
                            }
                        }
                        _ => {}
                    }
                    // We need fully reset state, since this is not a true hit.
                    self.m().number = InternalIndex::not_found();
                    self.m().property_details = PropertyDetails::empty(PropertyCellType::NO_CELL);
                    self.m().state = LookupIteratorState::NOT_FOUND;
                    if holder.base.base.ne(self.holder.deref().base.base) {
                        self.m().holder =
                            direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(holder, self.isolate);
                    }
                    return;
                }
            }
            if self.is_found() {
                break;
            }
        }
        if is_js_array_map(orig_map) {
            self.isolate.count_usage(UseCounterFeature::HoleyArrayReadthrough);
        }
        self.m().holder = direct_handle_tagged::<JSReceiver, _, Handle_2<JSReceiver>>(holder, self.isolate);
    }

    pub unsafe fn restart_internal_no_is_element(this: *mut Self, interceptor_state: InterceptorState) {
        (*this).interceptor_state = interceptor_state;
        if false {
            look_up_index(this, (*this).index);
        } else {
            look_up_name(this, object_of((*this).name));
        }
    }

    pub unsafe fn restart_internal_is_element(this: *mut Self, interceptor_state: InterceptorState) {
        (*this).interceptor_state = interceptor_state;
        if true {
            look_up_index(this, (*this).index);
        } else {
            look_up_name(this, object_of((*this).name));
        }
    }
}

rt::forward!(LookupIterator as RestartInternal<false>: restart_internal(this: *mut Self, interceptor_state: InterceptorState) = Self::restart_internal_no_is_element);
rt::forward!(LookupIterator as RestartInternal<true>: restart_internal(this: *mut Self, interceptor_state: InterceptorState) = Self::restart_internal_is_element);

impl LookupIterator {
    /// Checks index validity in a TypedArray again, but doesn't do the whole
    /// lookup anew (holder doesn't change).
    pub unsafe fn recheck_typed_array_bounds(&self) {
        // DCHECK(is_js_typed_array(*holder));
        rt::dcheck!(matches!(self.state, LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND));
        if !self.is_element_with_object(self.holder.deref()) {
            // This happens when the index is not an allowed index.
            return;
        }
        let js_object = cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(self.holder.deref());
        let accessor = js_object.get_elements_accessor();
        let backing_store = js_object.elements();
        self.m().number = accessor.get_entry_for_index(self.isolate, js_object, backing_store, self.index);
        if self.number.is_not_found() {
            // The state is already TYPED_ARRAY_INDEX_NOT_FOUND.
            return;
        }
        self.m().property_details = accessor.get_details(js_object, self.number);
        self.m().has_property = true;
        rt::dcheck!(matches!(self.property_details.kind(), PropertyKind::Data));
        self.m().state = LookupIteratorState::DATA;
    }

    pub unsafe fn get_root_for_non_js_receiver(&self) -> Tagged<JSReceiver> {
        // Own property lookup case is handled before calling this method.
        rt::dcheck!(self.check_prototype_chain());
        let root =
            Object::get_prototype_chain_root_map(self.lookup_start_object.deref().base, self.isolate).prototype().base;
        if is_null(root) {
            self.isolate.push_stack_trace_and_die(
                c"null prototype chain root".p(),
                Ptr::new(self.lookup_start_object.deref().ptr() as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
            );
        }
        cast::<JSReceiver, HeapObject, _, _>(root)
    }

    pub unsafe fn get_receiver_map(&self) -> DirectHandle<Map> {
        if is_number(self.receiver.deref().base) {
            return DirectHandle::from_handle(self.factory().heap_number_map());
        }
        direct_handle_tagged(cast::<HeapObject, JSAny, _, DirectHandle<HeapObject>>(self.receiver).map(), self.isolate)
    }

    /// ACCESS_CHECK
    pub unsafe fn has_access(&self) -> bool {
        // TRANSITION is true when being called from define_named_own_ic.
        rt::dcheck!(matches!(self.state, LookupIteratorState::ACCESS_CHECK | LookupIteratorState::TRANSITION));
        self.isolate.may_access(
            DirectHandle::from_handle(self.isolate.native_context()),
            self.get_holder::<JSObject, Handle_2<JSObject>>(),
        )
    }

    pub unsafe fn internal_update_protector(
        isolate: Ptr<Isolate>,
        receiver_generic: DirectHandle<JSAny, Handle<JSAny>>,
        name: DirectHandle<Name>,
        value: MaybeDirectHandle<Object>,
        old_value: MaybeDirectHandle<Object>,
    ) {
        if isolate.bootstrapper().is_active() {
            return;
        }
        if !is_js_object(receiver_generic.deref().base) {
            return;
        }
        let receiver = cast::<JSObject, JSAny, _, DirectHandle<JSObject>>(receiver_generic);
        let roots = ReadOnlyRoots::from_isolate(isolate);
        if name.deref().base.base.eq(roots.constructor_string().base.base.base) {
            // Setting the constructor property could change an instance's @@species
            if is_js_array_heap_object(receiver.deref().base) {
                if !Protectors::is_array_species_lookup_chain_intact(isolate) {
                    return;
                }
                isolate.count_usage(UseCounterFeature::ArrayInstanceConstructorModified);
                Protectors::invalidate_array_species_lookup_chain(isolate);
                return;
            } else if is_js_promise_heap_object(receiver.deref().base) {
                if !Protectors::is_promise_species_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_promise_species_lookup_chain(isolate);
                return;
            } else if is_js_regexp_heap_object(receiver.deref().base) {
                if !Protectors::is_regexp_species_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_regexp_species_lookup_chain(isolate);
                return;
            } else if is_js_typed_array_heap_object(receiver.deref().base) {
                if !Protectors::is_typed_array_species_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_typed_array_species_lookup_chain(isolate);
                return;
            }
            if receiver.map().is_prototype_map() {
                // Setting the constructor of any prototype with the @@species protector
                // (of any realm) also needs to invalidate the protector.
                if isolate.is_in_creation_context(
                    cast::<JSObject, JSObject, _, _>(receiver.deref()),
                    ContextField::INITIAL_ARRAY_PROTOTYPE_INDEX as u32,
                ) {
                    if !Protectors::is_array_species_lookup_chain_intact(isolate) {
                        return;
                    }
                    isolate.count_usage(UseCounterFeature::ArrayPrototypeConstructorModified);
                    Protectors::invalidate_array_species_lookup_chain(isolate);
                } else if is_js_promise_prototype(receiver.deref().base) {
                    if !Protectors::is_promise_species_lookup_chain_intact(isolate) {
                        return;
                    }
                    Protectors::invalidate_promise_species_lookup_chain(isolate);
                } else if is_js_regexp_prototype(receiver.deref().base) {
                    if !Protectors::is_regexp_species_lookup_chain_intact(isolate) {
                        return;
                    }
                    Protectors::invalidate_regexp_species_lookup_chain(isolate);
                } else if is_js_typed_array_prototype(receiver.deref().base) {
                    if !Protectors::is_typed_array_species_lookup_chain_intact(isolate) {
                        return;
                    }
                    Protectors::invalidate_typed_array_species_lookup_chain(isolate);
                }
            }
        } else if name.deref().base.base.eq(roots.next_string().base.base.base) {
            if is_js_array_iterator(receiver.deref().base) || is_js_array_iterator_prototype(receiver.deref().base) {
                // Setting the next property of %ArrayIteratorPrototype% also needs to
                // invalidate the array iterator protector.
                if !Protectors::is_array_iterator_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_array_iterator_lookup_chain(isolate);
            } else if is_js_map_iterator_heap_object(receiver.deref().base)
                || is_js_map_iterator_prototype(receiver.deref().base)
            {
                if !Protectors::is_map_iterator_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_map_iterator_lookup_chain(isolate);
            } else if is_js_set_iterator_heap_object(receiver.deref().base)
                || is_js_set_iterator_prototype(receiver.deref().base)
            {
                if !Protectors::is_set_iterator_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_set_iterator_lookup_chain(isolate);
            } else if is_js_string_iterator(receiver.deref().base)
                || is_js_string_iterator_prototype(receiver.deref().base)
            {
                // Setting the next property of %StringIteratorPrototype% invalidates the
                // string iterator protector.
                if !Protectors::is_string_iterator_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_string_iterator_lookup_chain(isolate);
            }
        } else if name.deref().base.base.eq(roots.species_symbol().base.base.base) {
            // Setting the Symbol.species property of any Array, Promise or TypedArray
            // constructor invalidates the @@species protector
            if is_js_array_constructor(receiver.deref().base) {
                if !Protectors::is_array_species_lookup_chain_intact(isolate) {
                    return;
                }
                isolate.count_usage(UseCounterFeature::ArraySpeciesModified);
                Protectors::invalidate_array_species_lookup_chain(isolate);
            } else if is_js_promise_constructor(receiver.deref().base) {
                if !Protectors::is_promise_species_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_promise_species_lookup_chain(isolate);
            } else if is_js_regexp_constructor(receiver.deref().base) {
                if !Protectors::is_regexp_species_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_regexp_species_lookup_chain(isolate);
            } else if is_typed_array_constructor(receiver.deref().base) {
                if !Protectors::is_typed_array_species_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_typed_array_species_lookup_chain(isolate);
            }
        } else if name.deref().base.base.eq(roots.is_concat_spreadable_symbol().base.base.base) {
            if !Protectors::is_is_concat_spreadable_lookup_chain_intact(isolate) {
                return;
            }
            Protectors::invalidate_is_concat_spreadable_lookup_chain(isolate);
        } else if name.deref().base.base.eq(roots.iterator_symbol().base.base.base) {
            if is_js_array_heap_object(receiver.deref().base) {
                if !Protectors::is_array_iterator_lookup_chain_intact(isolate) {
                    return;
                }
                // When the value of ArrayIterator is canonical, its behavior remains
                // unchanged.
                // Attributes:
                // 1. `writable` and `configurable` are trivial.
                // 2. `enumerable`: The default JSArray iterator only iterates over array
                // elements in the range [0..length). Making ArrayIterator enumerable does
                // not affect this behavior.
                // See: https://tc39.es/ecma262/#sec-%arrayiteratorprototype%.next
                let mut the_old_value = DirectHandle::<Object, Handle<Object>>::new();
                let mut the_value = DirectHandle::<Object, Handle<Object>>::new();
                if old_value.to_direct_handle_ptr(the_old_value.p())
                    && value.to_direct_handle_ptr(the_value.p())
                    && the_old_value.is_identical_to_direct_handle(the_value)
                {
                    return;
                }
                Protectors::invalidate_array_iterator_lookup_chain(isolate);
            } else if is_js_set_heap_object(receiver.deref().base)
                || is_js_set_iterator_heap_object(receiver.deref().base)
                || is_js_set_iterator_prototype(receiver.deref().base)
                || is_js_set_prototype(receiver.deref().base)
            {
                if Protectors::is_set_iterator_lookup_chain_intact(isolate) {
                    Protectors::invalidate_set_iterator_lookup_chain(isolate);
                }
            } else if is_js_map_iterator_heap_object(receiver.deref().base)
                || is_js_map_iterator_prototype(receiver.deref().base)
            {
                if Protectors::is_map_iterator_lookup_chain_intact(isolate) {
                    Protectors::invalidate_map_iterator_lookup_chain(isolate);
                }
            } else if is_js_iterator_prototype(receiver.deref().base) {
                if Protectors::is_map_iterator_lookup_chain_intact(isolate) {
                    Protectors::invalidate_map_iterator_lookup_chain(isolate);
                }
                if Protectors::is_set_iterator_lookup_chain_intact(isolate) {
                    Protectors::invalidate_set_iterator_lookup_chain(isolate);
                }
            } else if isolate
                .is_in_creation_context(receiver.deref(), ContextField::INITIAL_STRING_PROTOTYPE_INDEX as u32)
            {
                // Setting the Symbol.iterator property of String.prototype invalidates
                // the string iterator protector. Symbol.iterator can also be set on a
                // String wrapper, but not on a primitive string. We only support
                // protector for primitive strings.
                if !Protectors::is_string_iterator_lookup_chain_intact(isolate) {
                    return;
                }
                Protectors::invalidate_string_iterator_lookup_chain(isolate);
            }
        } else if name.deref().base.base.eq(roots.resolve_string().base.base.base) {
            if !Protectors::is_promise_resolve_lookup_chain_intact(isolate) {
                return;
            }
            // Setting the "resolve" property on any %Promise% intrinsic object
            // invalidates the Promise.resolve protector.
            if is_js_promise_constructor(receiver.deref().base) {
                Protectors::invalidate_promise_resolve_lookup_chain(isolate);
            }
        } else if name.deref().base.base.eq(roots.then_string().base.base.base) {
            if !Protectors::is_promise_then_lookup_chain_intact(isolate) {
                return;
            }
            // Setting the "then" property on any JSPromise instance or on the
            // initial %PromisePrototype% invalidates the Promise#then protector.
            // Also setting the "then" property on the initial %ObjectPrototype%
            // invalidates the Promise#then protector, since we use this protector
            // to guard the fast-path in async_generator_resolve, where we can skip
            // the resolve_promise step and go directly to FulfillPromise if we
            // know that the Object.prototype doesn't contain a "then" method.
            if is_js_promise_heap_object(receiver.deref().base)
                || is_js_object_prototype(receiver.deref().base)
                || is_js_promise_prototype(receiver.deref().base)
            {
                Protectors::invalidate_promise_then_lookup_chain(isolate);
            }
        } else if name.deref().base.base.eq(roots.match_all_symbol().base.base.base)
            || name.deref().base.base.eq(roots.replace_symbol().base.base.base)
            || name.deref().base.base.eq(roots.split_symbol().base.base.base)
        {
            if !Protectors::is_number_string_not_regexp_like_intact(isolate) {
                return;
            }
            // We need to protect the prototype chains of `Number.prototype` and
            // `String.prototype`: that `Symbol.{matchAll|replace|split}` is not added
            // as a property on any object on these prototype chains. We detect
            // `Number.prototype` and `String.prototype` by checking for a prototype
            // that is a JSPrimitiveWrapper. This is a safe approximation. Using
            // JSPrimitiveWrapper as prototype should be sufficiently rare.
            if receiver.map().is_prototype_map()
                && (is_js_primitive_wrapper_heap_object(receiver.deref().base)
                    || is_js_object_prototype(receiver.deref().base))
            {
                Protectors::invalidate_number_string_not_regexp_like(isolate);
            }
        } else if name.deref().base.base.eq(roots.to_primitive_symbol().base.base.base) {
            if !Protectors::is_string_wrapper_to_primitive_intact(isolate) {
                return;
            }
            if isolate.is_in_creation_context(receiver.deref(), ContextField::INITIAL_STRING_PROTOTYPE_INDEX as u32)
                || isolate.is_in_creation_context(receiver.deref(), ContextField::INITIAL_OBJECT_PROTOTYPE_INDEX as u32)
                || is_string_wrapper_heap_object(receiver.deref().base)
            {
                Protectors::invalidate_string_wrapper_to_primitive(isolate);
            }
        } else if name.deref().base.base.eq(roots.value_of_string().base.base.base) {
            if !Protectors::is_string_wrapper_to_primitive_intact(isolate) {
                return;
            }
            if isolate.is_in_creation_context(receiver.deref(), ContextField::INITIAL_STRING_PROTOTYPE_INDEX as u32)
                || is_string_wrapper_heap_object(receiver.deref().base)
            {
                Protectors::invalidate_string_wrapper_to_primitive(isolate);
            }
        }
    }

    pub unsafe fn prepare_for_data_property(&self, value: DirectHandle<Object, Handle<Object>>) {
        check!(AllowJSObjectModification::is_allowed(self.isolate), c"AllowJSObjectModification::IsAllowed(isolate_)");
        rt::dcheck!(matches!(self.state, LookupIteratorState::DATA | LookupIteratorState::ACCESSOR));
        rt::dcheck!(self.holder_is_receiver_or_hidden_prototype());
        // DCHECK(!is_wasm_object(*receiver));
        let holder = self.get_holder::<JSReceiver, Handle_2<JSReceiver>>();
        // We are not interested in tracking constness of a JSProxy's direct
        // properties.
        // DCHECK_IMPLIES(is_js_proxy(*holder), name()->is_any_private());
        if is_js_proxy_heap_object(holder.deref().base) {
            return;
        }
        if self.is_element_with_object(holder.deref()) {
            let holder_obj = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(holder);
            let kind = holder_obj.get_elements_kind();
            let mut to = Object::optimal_elements_kind(value.deref_object());
            if is_holey_elements_kind(kind) {
                to = get_holey_elements_kind(to);
            }
            to = get_more_general_elements_kind(kind, to);
            if kind != to {
                JSObject::transition_elements_kind(self.isolate(), holder_obj, to);
            }
            // Copy the backing store if it is copy-on-write.
            if is_smi_or_object_elements_kind(to) || is_sealed_elements_kind(to) || is_nonextensible_elements_kind(to) {
                JSObject::ensure_writable_fast_elements(self.isolate(), holder_obj);
            }
            return;
        }
        if is_js_global_object_heap_object(holder.deref().base) {
            let dictionary = <DirectHandle<GlobalDictionary>>::with_object(
                cast::<JSGlobalObject, JSReceiver, _, Tagged<JSGlobalObject>>(holder.deref())
                    .global_dictionary(ACQUIRE_LOAD),
                self.isolate(),
            );
            let cell =
                <DirectHandle<PropertyCell>>::with_object(dictionary.cell_at(self.dictionary_entry()), self.isolate());
            self.m().property_details = cell.property_details();
            PropertyCell::prepare_for_and_set_value(
                self.isolate(),
                dictionary,
                self.dictionary_entry(),
                value,
                self.property_details,
            );
            return;
        }
        let mut new_constness = PropertyConstness::Const;
        if matches!(self.constness(), PropertyConstness::Const) {
            rt::dcheck!(matches!(self.property_details.kind(), PropertyKind::Data));
            // Check that current value matches new value otherwise we should make
            // the property mutable.
            if holder.has_fast_properties() {
                if !self.can_stay_const(value.deref_object()) {
                    new_constness = PropertyConstness::Mutable;
                }
            }
        }
        if !holder.has_fast_properties() {
            return;
        }
        let holder_obj = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(holder);
        let old_map = Handle_2::with_object(holder.map(), self.isolate);
        let mut new_map = Map::update(self.isolate, DirectHandle::from_handle(old_map));
        if !new_map.is_dictionary_map() {
            // fast -> fast
            new_map =
                Map::prepare_for_data_property(self.isolate(), new_map, self.descriptor_number(), new_constness, value);
            if old_map.base.is_identical_to(new_map) {
                // Update the property details if the representation was None.
                if self.constness() != new_constness || self.representation().is_none() {
                    self.m().property_details = new_map.instance_descriptors().get_details(self.descriptor_number());
                }
                return;
            }
        }
        // We should only get here if the new_map is different from the old map,
        // otherwise we would have fallen through to the is_identical_to check above.
        // DCHECK_NE(*old_map, *new_map);
        JSObject::migrate_to_map(self.isolate, holder_obj, new_map, 0);
        self.reload_property_information::<false>();
        // If we transitioned from fast to slow and the property changed from kConst
        // to kMutable, then this change in the constness is indicated by neither the
        // old or the new map. We need to update the constness ourselves.
        // DCHECK(!old_map->is_dictionary_map());
    }

    pub unsafe fn reconfigure_data_property(
        &self,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) {
        check!(AllowJSObjectModification::is_allowed(self.isolate), c"AllowJSObjectModification::IsAllowed(isolate_)");
        rt::dcheck!(matches!(self.state, LookupIteratorState::DATA | LookupIteratorState::ACCESSOR));
        rt::dcheck!(self.holder_is_receiver_or_hidden_prototype());
        let holder = self.get_holder::<JSReceiver, Handle_2<JSReceiver>>();
        if is_wasm_object_heap_object(holder.deref().base) {
            unreachable!();
        }
        // Property details can never change for private properties.
        if is_js_proxy_heap_object(holder.deref().base) {
            // DCHECK(name()->is_any_private());
            return;
        }
        let holder_obj = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(holder);
        if self.is_element_with_object(holder.deref()) {
            // DCHECK(!holder_obj->has_typed_array_or_rab_gsab_typed_array_elements());
            // DCHECK(attributes != NONE || !holder_obj->has_fast_elements());
            let elements = <DirectHandle<FixedArrayBase>>::with_object(holder_obj.elements(), self.isolate());
            holder_obj.get_elements_accessor().reconfigure(
                self.isolate,
                holder_obj,
                elements,
                self.number,
                value,
                attributes,
            );
            self.reload_property_information::<true>();
        } else if holder_obj.has_fast_properties() {
            let old_map = <DirectHandle<Map>>::with_object(holder_obj.map(), self.isolate);
            // Force mutable to avoid changing constant value by reconfiguring
            // Data -> Accessor -> Data.
            let mut new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
                self.isolate,
                old_map,
                self.descriptor_number(),
                PropertyKind::Data,
                attributes,
                PropertyConstness::Mutable,
            ));
            if !new_map.is_dictionary_map() {
                // Make sure that the data property has a compatible representation.
                // TODO(leszeks): Do this as part of reconfigure_existing_property.
                new_map = Map::prepare_for_data_property(
                    self.isolate(),
                    new_map,
                    self.descriptor_number(),
                    PropertyConstness::Mutable,
                    value,
                );
            }
            JSObject::migrate_to_map(self.isolate, holder_obj, new_map, 0);
            self.reload_property_information::<false>();
        }
        if !self.is_element_with_object(holder.deref()) && !holder_obj.has_fast_properties() {
            if holder_obj.map().is_prototype_map()
                && (((self.property_details.attributes() & READ_ONLY) == 0 && (attributes & READ_ONLY) != 0)
                    || (self.property_details.attributes() & DONT_ENUM) != (attributes & DONT_ENUM))
            {
                // Invalidate prototype validity cell when a property is reconfigured
                // from writable to read-only as this may invalidate transitioning store
                // IC handlers.
                // Invalidate prototype validity cell when a property changes
                // enumerability to clear the prototype chain enum cache.
                JSObject::invalidate_prototype_chains(holder.map());
            }
            if is_js_global_object_heap_object(holder_obj.deref().base) {
                let mut details =
                    PropertyDetails::with_kind(PropertyKind::Data, attributes, PropertyCellType::Mutable, 0);
                let dictionary = <DirectHandle<GlobalDictionary>>::with_object(
                    cast::<JSGlobalObject, JSObject, _, Tagged<JSGlobalObject>>(holder_obj.deref())
                        .global_dictionary(ACQUIRE_LOAD),
                    self.isolate(),
                );
                let cell = <DirectHandle<PropertyCell>>::from_handle(PropertyCell::prepare_for_and_set_value(
                    self.isolate(),
                    dictionary,
                    self.dictionary_entry(),
                    value,
                    details,
                ));
                self.m().property_details = cell.property_details();
            // DCHECK_EQ(cell->value(), *value);
            } else {
                let mut details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Data,
                    attributes,
                    PropertyConstness::Mutable,
                    0,
                );
                let dictionary =
                    <DirectHandle<NameDictionary>>::with_object(holder_obj.property_dictionary(), self.isolate());
                let original_details = dictionary.details_at_name_dictionary(self.dictionary_entry());
                let enumeration_index = original_details.dictionary_index();
                rt::dcheck!(enumeration_index > 0);
                details = details.set_index(enumeration_index);
                dictionary.set_entry::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }, { HAS_DETAILS }, BaseDictionaryShape<DirectHandle<Name>>, NameDictionaryShape, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_DETAILS_INDEX }>(self.dictionary_entry(), TaggedObject::from_tagged_impl(self.name().deref().base.base), value.deref_object(), details);
                self.m().property_details = details;
            }
            self.m().state = LookupIteratorState::DATA;
        }
        self.write_data_value(value, true);
    }

    /// Can only be called when the receiver is a JSObject, or when the name is a
    /// private field, otherwise JSProxy has to be handled via a trap.
    /// Adding properties to primitive values is not observable.
    pub unsafe fn prepare_transition_to_data_property(
        &self,
        receiver: DirectHandleJSObject,
        value: DirectHandle<Object, Handle<Object>>,
        mut attributes: PropertyAttributes,
        store_origin: StoreOrigin,
    ) {
        // DCHECK_IMPLIES(is_js_proxy(*receiver), name_for_transition()->is_any_private());
        // DCHECK_IMPLIES(!receiver.is_identical_to(get_store_target<JSReceiver>()),
        //     name_for_transition()->is_any_private_name());
        // DCHECK(!is_wasm_object(*receiver));
        if matches!(self.state, LookupIteratorState::TRANSITION) {
            return;
        }
        if !self.is_element() && self.name_for_transition().is_any_private() {
            attributes = attributes | DONT_ENUM;
        }
        rt::dcheck!(
            !matches!(self.state, LookupIteratorState::ACCESSOR)
                || is_accessor_info(Self::get_accessors(self.p().raw()).deref_object())
        );
        rt::dcheck!(!matches!(self.state, LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND));
        rt::dcheck!(
            matches!(self.state, LookupIteratorState::NOT_FOUND) || !self.holder_is_receiver_or_hidden_prototype()
        );
        let mut map = <DirectHandle<Map>>::with_object(receiver.arrow().arrow().base.map(), self.isolate);
        // Migrate to the newest map before storing the property.
        map = Map::update(self.isolate(), map);
        // Dictionary maps can always have additional data properties.
        if map.is_dictionary_map() {
            self.m().state = LookupIteratorState::TRANSITION;
            if is_js_global_object_map(map.deref()) {
                rt::dcheck!(!is_the_hole_object(value.deref_object()));
                // Don't set enumeration index (it will be set during value store).
                self.m().property_details = PropertyDetails::with_kind(
                    PropertyKind::Data,
                    attributes,
                    PropertyCell::initial_type(self.isolate, value.deref_object()),
                    0,
                );
                self.m().transition =
                    DirectHandleMap::from_handle_property_cell(self.isolate.factory().new_property_cell(
                        self.name_for_transition(),
                        self.property_details,
                        value,
                        AllocationType::Old,
                    ));
                self.m().has_property = true;
            } else {
                // Don't set enumeration index (it will be set during value store).
                self.m().property_details = PropertyDetails::with_kind_and_constness(
                    PropertyKind::Data,
                    attributes,
                    PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                    0,
                );
                self.m().transition = DirectHandleMap::from_direct_handle_map(map);
            }
            return;
        }
        let transition = Map::transition_to_data_property(
            self.isolate,
            map,
            self.name_for_transition(),
            value,
            attributes,
            PropertyConstness::Const,
            store_origin,
        );
        self.m().state = LookupIteratorState::TRANSITION;
        self.m().transition = DirectHandleMap::from_direct_handle_map(transition);
        if transition.is_dictionary_map() {
            // DCHECK(!is_js_global_object_map(*transition));
            // Don't set enumeration index (it will be set during value store).
            self.m().property_details = PropertyDetails::with_kind_and_constness(
                PropertyKind::Data,
                attributes,
                PropertyDetails::CONST_IF_DICT_CONSTNESS_TRACKING,
                0,
            );
        } else {
            self.m().property_details = transition.get_last_descriptor_details();
            self.m().has_property = true;
        }
    }

    pub unsafe fn apply_transition_to_data_property(
        &self,
        receiver: DirectHandleJSObject,
        should_throw: Maybe<ShouldThrow>,
    ) -> Maybe<bool> {
        check!(AllowJSObjectModification::is_allowed(self.isolate), c"AllowJSObjectModification::IsAllowed(isolate_)");
        rt::dcheck!(matches!(self.state, LookupIteratorState::TRANSITION));
        // DCHECK_IMPLIES(!receiver.is_identical_to(get_store_target<JSReceiver>()), name()->is_any_private_name());
        self.m().holder = <DirectHandle<JSReceiver>>::from_direct_handle_js_object_union(receiver);
        if is_js_global_object_heap_object(receiver.deref_2().base) {
            JSObject::invalidate_prototype_chains(receiver.arrow().arrow().base.map());
            // Install a property cell.
            let global = cast::<JSGlobalObject, Union<JSObject, JSProxy>, _, DirectHandle<JSGlobalObject>>(receiver);
            rt::dcheck!(!JSReceiver::has_fast_properties(&global));
            let mut dictionary =
                <DirectHandle<GlobalDictionary>>::with_object(global.global_dictionary(ACQUIRE_LOAD), self.isolate);
            if !BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::add::<
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
                GlobalDictionaryShape,
                GlobalDictionaryShape,
                (),
                0,
                0,
                0,
                { MAX_CAPACITY_2 },
            >(
                self.isolate,
                dictionary,
                self.name(),
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_property_cell(self.transition_cell()),
                self.property_details,
                self.number.p(),
            )
            .to(dictionary.p())
            {
                return nothing::<bool>();
            }
            global.set_global_dictionary(dictionary.deref(), RELEASE_STORE, WriteBarrierMode::UPDATE_WRITE_BARRIER);
            // Reload details containing proper enumeration index value.
            self.m().property_details = self.transition_cell().property_details();
            self.m().has_property = true;
            self.m().state = LookupIteratorState::DATA;
            return just(true);
        }
        let transition = self.transition_map();
        let simple_transition = transition.get_back_pointer().base.eq(receiver.arrow().arrow().base.map().base.base);
        if matches!(self.configuration, LookupIteratorConfiguration::DEFAULT)
            && !transition.is_dictionary_map()
            && !transition.is_prototype_map()
            && !transition.is_prototype_validity_cell_valid()
        {
            // Only LookupIterator instances with DEFAULT (full prototype chain)
            // configuration can produce valid transition handler maps.
            // Note that it doesn't make sense to prepare a fast property transition
            // handler for prototype maps because they are not going to be reused
            // anyway.
            let validity_cell = DirectHandleSmiCell::from_handle(Map::get_or_create_prototype_chain_validity_cell(
                transition,
                self.isolate(),
                Ptr::null(),
            ));
            transition.set_prototype_validity_cell(
                validity_cell.deref(),
                RELAXED_STORE,
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        if !is_js_proxy_heap_object(receiver.deref_2().base) {
            JSObject::migrate_to_map(
                self.isolate,
                cast::<JSObject, Union<JSObject, JSProxy>, _, _>(receiver),
                transition,
                0,
            );
        }
        if simple_transition {
            self.m().number = transition.last_added();
            self.m().property_details = transition.get_last_descriptor_details();
            self.m().state = LookupIteratorState::DATA;
        } else if receiver.arrow().arrow().base.map().is_dictionary_map() {
            if receiver.arrow().arrow().base.map().is_prototype_map()
                && is_js_object_heap_object(receiver.deref_2().base)
            {
                JSObject::invalidate_prototype_chains(receiver.arrow().arrow().base.map());
            }
            let mut dictionary = <DirectHandle<NameDictionary>>::with_object(
                cast::<JSReceiver, Union<JSObject, JSProxy>, _, DirectHandle<JSReceiver>>(receiver)
                    .property_dictionary(),
                self.isolate,
            );
            if !BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                BaseShape<DirectHandle<Name>>,
                BaseDictionaryShape<DirectHandle<Name>>,
                NameDictionaryShape,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                { NameDictionary::ENTRY_DETAILS_INDEX },
                { MAX_CAPACITY },
            >(
                self.isolate(),
                dictionary,
                self.name(),
                DirectHandle::<Object, Handle<Object>>::from_handle_uninitialized_hole(
                    self.isolate.factory().uninitialized_value(),
                ),
                self.property_details,
                self.number.p(),
            )
            .to(dictionary.p())
            {
                return nothing::<bool>();
            }
            cast::<JSReceiver, Union<JSObject, JSProxy>, _, DirectHandle<JSReceiver>>(receiver)
                .set_properties(TaggedUnion::from_tagged(dictionary.deref()));
            // TODO(pthier): Add flags to swiss dictionaries.
            if self.name().is_interesting(self.isolate()) {
                dictionary.set_may_have_interesting_properties(true);
            }
            // Reload details containing proper enumeration index value.
            self.m().property_details = dictionary.details_at_name_dictionary(self.number);
            self.m().has_property = true;
            self.m().state = LookupIteratorState::DATA;
        } else {
            self.reload_property_information::<false>();
        }
        just(true)
    }

    pub unsafe fn delete(&self) {
        check!(AllowJSObjectModification::is_allowed(self.isolate), c"AllowJSObjectModification::IsAllowed(isolate_)");
        let holder = cast::<JSReceiver, JSReceiver, _, DirectHandle<JSReceiver>>(self.holder);
        if self.is_element_with_object(holder.deref()) {
            let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(holder);
            let accessor = object.get_elements_accessor();
            accessor.delete_with_isolate(self.isolate, object, self.number);
        } else {
            // DCHECK(!name()->is_any_private_name());
            let is_prototype_map = holder.map().is_prototype_map();
            let mode: PropertyNormalizationMode = if is_prototype_map {
                PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES
            } else {
                PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES
            };
            if holder.has_fast_properties() {
                JSObject::normalize_properties(
                    self.isolate,
                    cast::<JSObject, JSReceiver, _, _>(holder),
                    mode,
                    0,
                    c"DeletingProperty".p(),
                );
                self.reload_property_information::<false>();
            }
            JSReceiver::delete_normalized_property(holder, self.dictionary_entry());
            if is_js_object_heap_object(holder.deref().base) {
                JSObject::reoptimize_if_prototype(cast::<JSObject, JSReceiver, _, _>(holder));
            }
        }
        self.m().state = LookupIteratorState::NOT_FOUND;
    }

    pub unsafe fn transition_to_accessor_property(
        &self,
        getter: DirectHandle<Object, Handle<Object>>,
        setter: DirectHandle<Object, Handle<Object>>,
        mut attributes: PropertyAttributes,
    ) -> Maybe<bool> {
        rt::dcheck!(!is_null_object(getter.deref_object()) || !is_null_object(setter.deref_object()));
        // Can only be called when the receiver is a JSObject. JSProxy has to be
        // handled via a trap. Adding properties to primitive values is not
        // observable.
        let receiver = self.get_store_target::<JSObject, Handle_2<JSObject>>();
        if !self.is_element() && self.name().is_any_private() {
            attributes = attributes | DONT_ENUM;
        }
        if !self.is_element_with_object(Tagged::from_tagged(receiver.deref())) && !receiver.map().is_dictionary_map() {
            let old_map = <DirectHandle<Map>>::with_object(receiver.map(), self.isolate);
            if !self.holder.is_identical_to_direct_handle(receiver) {
                self.m().holder = <DirectHandle<JSReceiver>>::from_direct_handle_js_object(receiver);
                self.m().state = LookupIteratorState::NOT_FOUND;
            } else if matches!(self.state, LookupIteratorState::INTERCEPTOR) {
                self.lookup_in_regular_holder_no_is_element(old_map.deref(), self.holder.deref());
            }
            // The case of is_found() && number.is_not_found() can occur for
            // interceptors.
            rt::dcheck!(!!self.is_found() || self.number.is_not_found());
            let new_map = Map::transition_to_accessor_property(
                self.isolate,
                old_map,
                self.name,
                self.number,
                getter,
                setter,
                attributes,
            );
            let simple_transition = new_map.get_back_pointer().base.eq(receiver.map().base.base);
            JSObject::migrate_to_map(self.isolate, receiver, new_map, 0);
            if simple_transition {
                self.m().number = new_map.last_added();
                self.m().property_details = new_map.get_last_descriptor_details();
                self.m().state = LookupIteratorState::ACCESSOR;
                return just(true);
            }
            self.reload_property_information::<false>();
            if !new_map.is_dictionary_map() {
                return just(true);
            }
        }
        let mut pair = <DirectHandle<AccessorPair>>::new();
        if matches!(self.state(), LookupIteratorState::ACCESSOR)
            && try_cast_direct_handle::<
                _,
                _,
                _,
                _,
                TaggedObject,
                CastTraitsImpl<AccessorPair>,
                CastTraitsAccessorPair,
                CastTraitsAccessorPair,
                (),
                _,
                _,
            >(Self::get_accessors(self.p().raw()), pair.p())
        {
            // If the component and attributes are identical, nothing has to be done.
            if pair.arrow().arrow().arrow().equals(getter.deref_object(), setter.deref_object()) {
                if self.property_details().attributes() == attributes {
                    if !self.is_element_with_object(Tagged::from_tagged(receiver.deref())) {
                        JSObject::reoptimize_if_prototype(receiver);
                    }
                    return just(true);
                }
            } else {
                pair = AccessorPair::copy(self.isolate(), pair);
                pair.set_components(getter.deref_object(), setter.deref_object());
            }
        } else {
            pair = <DirectHandle<AccessorPair>>::from_handle(self.factory().new_accessor_pair());
            pair.set_components(getter.deref_object(), setter.deref_object());
        }
        let result = self.transition_to_accessor_pair(
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair),
            attributes,
        );
        result
    }

    pub unsafe fn transition_to_accessor_pair(
        &self,
        pair: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> Maybe<bool> {
        let receiver = self.get_store_target::<JSObject, Handle_2<JSObject>>();
        self.m().holder = <DirectHandle<JSReceiver>>::from_direct_handle_js_object(receiver);
        let details = PropertyDetails::with_kind(PropertyKind::Accessor, attributes, PropertyCellType::Mutable, 0);
        if self.is_element_with_object(Tagged::from_tagged(receiver.deref())) {
            // TODO(verwaest): Move code into the element accessor.
            self.isolate.count_usage(UseCounterFeature::IndexAccessor);
            let mut dictionary = JSObject::normalize_elements(self.isolate, receiver);
            dictionary = NumberDictionary::set_direct_handle(
                self.isolate,
                dictionary,
                self.array_index(),
                pair,
                receiver,
                details,
            );
            receiver.require_slow_elements(dictionary.deref());
            if receiver.has_slow_arguments_elements() {
                let parameter_map = cast::<SloppyArgumentsElements, FixedArrayBase, _, Tagged<SloppyArgumentsElements>>(
                    receiver.elements(),
                );
                let length = *Ptr::to(&mut parameter_map.ulength()).value_move();
                if self.number.is_found() && self.number.as_uint32() < length {
                    parameter_map.set_mapped_entries(
                        self.number.as_int() as u32,
                        TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate).the_hole_value()),
                    );
                }
                parameter_map.set_arguments(
                    TaggedUnion::from_tagged(dictionary.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                receiver.set_elements(Tagged::from_tagged(dictionary.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
            self.reload_property_information::<true>();
        } else {
            let mut mode = PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES;
            if receiver.map().is_prototype_map() {
                JSObject::invalidate_prototype_chains(receiver.map());
                mode = PropertyNormalizationMode::KEEP_INOBJECT_PROPERTIES;
            }
            // Normalize object to make this operation simple.
            JSObject::normalize_properties(self.isolate, receiver, mode, 0, c"TransitionToAccessorPair".p());
            maybe_return!(JSObject::set_normalized_property(receiver, self.name, pair, details), nothing::<bool>());
            JSObject::reoptimize_if_prototype(receiver);
            self.reload_property_information::<false>();
        }
        just(true)
    }

    /// Returns holder object suitable for Api callbacks - in case the holder is
    /// JSGlobalObject returns respective JSGlobalProxy.
    // DCHECK(state == INTERCEPTOR || state == ACCESSOR || state == ACCESS_CHECK);
    pub unsafe fn get_holder_for_api(&self) -> Tagged<JSObject> {
        get_holder_for_api(cast::<JSObject, JSReceiver, _, _>(self.holder.deref()))
    }

    pub unsafe fn holder_is_receiver(&self) -> bool {
        rt::dcheck!(!matches!(self.state, LookupIteratorState::STRING_LOOKUP_START_OBJECT));
        rt::dcheck!(
            self.has_property
                || matches!(
                    self.state,
                    LookupIteratorState::INTERCEPTOR
                        | LookupIteratorState::JSPROXY
                        | LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                        | LookupIteratorState::MODULE_NAMESPACE
                )
        );
        // Optimization that only works if configuration is not mutable.
        if !self.check_prototype_chain() {
            return true;
        }
        self.receiver.deref().eq(self.holder.deref().base.base)
    }

    pub unsafe fn holder_is_receiver_or_hidden_prototype(&self) -> bool {
        rt::dcheck!(!matches!(self.state, LookupIteratorState::STRING_LOOKUP_START_OBJECT));
        rt::dcheck!(
            self.has_property
                || matches!(
                    self.state,
                    LookupIteratorState::INTERCEPTOR
                        | LookupIteratorState::JSPROXY
                        | LookupIteratorState::MODULE_NAMESPACE
                )
        );
        // Optimization that only works if configuration is not mutable.
        if !self.check_prototype_chain() {
            return true;
        }
        if self.receiver.deref().eq(self.holder.deref().base.base) {
            return true;
        }
        if !is_js_global_proxy(self.receiver.deref().base) {
            return false;
        }
        cast::<JSGlobalProxy, JSAny, _, DirectHandle<JSGlobalProxy>>(self.receiver).map().prototype().base.base.eq(self
            .holder
            .deref()
            .base
            .base)
    }

    pub unsafe fn fetch_value(&self, allow_allocation: AllowAllocation) -> DirectHandle<Object, Handle<Object>> {
        rt::dcheck!(!matches!(self.state, LookupIteratorState::STRING_LOOKUP_START_OBJECT));
        // DCHECK(!is_wasm_object(*holder));
        let result: TaggedObject = if self.is_element_with_object(self.holder.deref()) {
            let holder = self.get_holder::<JSObject, Handle_2<JSObject>>();
            let accessor = holder.get_elements_accessor();
            return DirectHandle::from_handle(accessor.get(self.isolate, holder, self.number));
        } else if is_js_global_object_heap_object(self.holder.deref().base) {
            let holder = self.get_holder::<JSGlobalObject, Handle_2<JSGlobalObject>>();
            holder.global_dictionary(ACQUIRE_LOAD).value_at(self.dictionary_entry())
        } else if !self.holder.has_fast_properties() {
            self.holder.property_dictionary().value_at(self.dictionary_entry())
        } else if matches!(self.property_details.location(), PropertyLocation::Field) {
            rt::dcheck!(matches!(self.property_details.kind(), PropertyKind::Data));
            let holder = self.get_holder::<JSObject, Handle_2<JSObject>>();
            let field_index = FieldIndex::for_details(holder.map(), self.property_details);
            if !*allow_allocation.to_ref() && field_index.is_double() {
                return DirectHandle::from_handle_undefined(self.isolate.factory().undefined_value());
            }
            return DirectHandle::from_handle_js_any(JSObject::fast_property_at(
                self.isolate,
                holder,
                self.property_details.representation(),
                field_index,
            ));
        } else {
            self.holder.map().instance_descriptors().get_strong_value(self.descriptor_number())
        };
        direct_handle_tagged(result, self.isolate)
    }

    pub unsafe fn fetch_value_raw(p0: *const Self, p1: AllowAllocation) -> DirectHandle<Object, Handle<Object>> {
        (*p0).fetch_value(p1)
    }

    pub unsafe fn can_stay_const(&self, value: TaggedObject) -> bool {
        // DCHECK(!holder.is_null());
        // DCHECK(!is_element(*holder));
        // DCHECK(holder->has_fast_properties());
        rt::dcheck!(matches!(self.property_details.location(), PropertyLocation::Field));
        rt::dcheck!(matches!(self.property_details.constness(), PropertyConstness::Const));
        if is_uninitialized_hole_object(value) {
            // Storing uninitialized value means that we are preparing for a computed
            // property value in an object literal. The initializing store will follow
            // and it will properly update constness based on the actual value.
            return true;
        }
        let holder = self.get_holder::<JSObject, Handle_2<JSObject>>();
        let field_index = FieldIndex::for_details(holder.map(), self.property_details);
        if self.property_details.representation().is_double() {
            if !is_number(value) {
                return false;
            }
            let current_value = holder.raw_fast_property_at(field_index).base;
            // Only allow initializing stores to uninitialized heap numbers
            // to stay constant.
            if is_uninitialized_heap_number(current_value) {
                return true;
            }
            rt::dcheck!(is_heap_number(current_value));
            return false;
        }
        let current_value = holder.raw_fast_property_at(field_index).base;
        is_uninitialized_hole_object(current_value)
    }

    pub unsafe fn dict_can_stay_const(&self, value: TaggedObject) -> bool {
        // DCHECK(!holder.is_null());
        // DCHECK(!is_element(*holder));
        // DCHECK(!holder->has_fast_properties());
        // DCHECK(!is_js_global_object(*holder));
        // DCHECK(!is_js_proxy(*holder));
        rt::dcheck!(matches!(self.property_details.constness(), PropertyConstness::Const));
        if is_uninitialized_hole_object(value) {
            // Storing uninitialized value means that we are preparing for a computed
            // property value in an object literal. The initializing store will follow
            // and it will properly update constness based on the actual value.
            return true;
        }
        let holder = self.get_holder::<JSReceiver, Handle_2<JSReceiver>>();
        let dict = holder.property_dictionary();
        let current_value = dict.value_at(self.dictionary_entry());
        is_uninitialized_hole_object(current_value)
    }

    // DCHECK(has_property);
    // DCHECK(holder->has_fast_properties());
    // DCHECK_EQ(PropertyLocation::kField, property_details.location());
    // DCHECK_EQ(PropertyKind::Data, property_details.kind());
    pub unsafe fn get_field_descriptor_index(&self) -> InternalIndex { self.descriptor_number() }

    // DCHECK(has_property);
    // DCHECK(holder->has_fast_properties());
    // DCHECK_EQ(PropertyLocation::Descriptor, property_details.location());
    // DCHECK_EQ(PropertyKind::Accessor, property_details.kind());
    pub unsafe fn get_accessor_index(&self) -> InternalIndex { self.descriptor_number() }

    // DCHECK(has_property);
    // DCHECK(!holder.is_null());
    // DCHECK(holder->has_fast_properties());
    // DCHECK_EQ(PropertyLocation::kField, property_details.location());
    // DCHECK(!is_element(*holder));
    pub unsafe fn get_field_index(&self) -> FieldIndex {
        FieldIndex::for_details(self.holder.map(), self.property_details)
    }

    pub unsafe fn get_property_cell(&self) -> DirectHandle<PropertyCell> {
        // DCHECK(!holder.is_null());
        // DCHECK(!is_element(*holder));
        let holder = self.get_holder::<JSGlobalObject, Handle_2<JSGlobalObject>>();
        direct_handle_tagged(holder.global_dictionary(ACQUIRE_LOAD).cell_at(self.dictionary_entry()), self.isolate)
    }

    pub unsafe fn get_accessors(this: *const Self) -> DirectHandle<Object, Handle<Object>> {
        fetch(this, rt::bit_cast::<bool, AllowAllocation>(true))
    }

    pub unsafe fn get_string_property_value(&self, allow_allocation: AllowAllocation) -> Handle<Object> {
        rt::dcheck!(matches!(self.state, LookupIteratorState::STRING_LOOKUP_START_OBJECT));
        if self.is_element() {
            let string = cast::<String, JSAny, _, DirectHandle<String>>(self.lookup_start_object);
            // The state guarantees that it's an access within bounds.
            // DCHECK_LT(index, string->length());
            return Handle::from_handle(
                self.isolate.factory().lookup_single_character_string_from_code(
                    String::flatten_isolate_string_direct_handle(self.isolate, string, AllocationType::Young)
                        .get(self.index as u32),
                ),
            );
        }
        // The state guarantees that it's a lookup of "length" property.
        // DCHECK_EQ(*name, ReadOnlyRoots(isolate).length_string());
        let length = cast::<String, JSAny, _, Tagged<String>>(self.lookup_start_object.deref()).length();
        const { assert!(String::MAX_LENGTH < Smi::MAX_VALUE as u32) };
        Handle::from_handle_smi(handle(Smi::from_int(length as i32), self.isolate))
    }

    pub unsafe fn get_data_value(this: *const Self, allow_allocation: AllowAllocation) -> Handle<Object> {
        rt::bit_cast(fetch(this, allow_allocation))
    }

    pub unsafe fn write_data_value(&self, value: DirectHandle<Object, Handle<Object>>, initializing_store: bool) {
        rt::dcheck!(matches!(self.state, LookupIteratorState::DATA));
        // WriteDataValueToWasmObject() must be used instead for writing to
        // WasmObjects.
        // DCHECK(!is_wasm_object(*holder));
        let holder = self.get_holder::<JSReceiver, Handle_2<JSReceiver>>();
        if self.is_element_with_object(holder.deref()) {
            let object = cast::<JSObject, JSReceiver, _, DirectHandle<JSObject>>(holder);
            let accessor = object.get_elements_accessor();
            accessor.set(object, self.number, value.deref_object());
        } else if holder.has_fast_properties() {
            // DCHECK(is_js_object(*holder));
            if matches!(self.property_details.location(), PropertyLocation::Field) {
                // Check that in case of PropertyConstness::kConst field the existing
                // value is equal to |value| or uninitialized.
                rt::dcheck!(
                    !(!initializing_store && matches!(self.property_details.constness(), PropertyConstness::Const))
                        || self.can_stay_const(value.deref_object())
                );
                cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(holder.deref()).write_to_field(
                    self.descriptor_number(),
                    self.property_details,
                    value.deref_object(),
                );
                // DCHECK_EQ(PropertyLocation::Descriptor, property_details.location());
                // DCHECK_EQ(PropertyConstness::kConst, property_details.constness());
            }
        } else if !is_js_global_object_heap_object(holder.deref().base) {
            // DCHECK_IMPLIES(is_js_proxy(*holder), name()->is_any_private());
            // Check similar to fast mode case above.
            // DCHECK_IMPLIES(V8_DICT_PROPERTY_CONST_TRACKING_BOOL && !initializing_store && property_details.constness()
            //     == PropertyConstness::kConst, is_js_proxy(*holder) || dict_can_stay_const(*value));
            let dictionary = holder.property_dictionary();
            dictionary.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(self.dictionary_entry(), value.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    pub unsafe fn skip_interceptor_no_is_element(&self, holder: Tagged<JSObject>) -> bool {
        let info = self.get_interceptor_with_holder_no_is_element(holder);
        if is_symbol_heap_object(self.name.deref().base) && !info.can_intercept_symbols() {
            return true;
        }
        if info.non_masking() {
            let on = self.interceptor_state;
            match on {
                InterceptorState::Uninitialized
                | InterceptorState::SkipNonMaskingOwnProperty
                | InterceptorState::SkipNonMasking => {
                    if on == InterceptorState::Uninitialized {
                        self.m().interceptor_state = InterceptorState::SkipNonMasking;
                    }
                    return true;
                }
                InterceptorState::ProcessNonMasking => return false,
            }
        }
        matches!(self.interceptor_state, InterceptorState::ProcessNonMasking)
    }

    pub unsafe fn skip_interceptor_is_element(&self, holder: Tagged<JSObject>) -> bool {
        let info = self.get_interceptor_with_holder_is_element(holder);
        if info.non_masking() {
            let on = self.interceptor_state;
            match on {
                InterceptorState::Uninitialized
                | InterceptorState::SkipNonMaskingOwnProperty
                | InterceptorState::SkipNonMasking => {
                    if on == InterceptorState::Uninitialized {
                        self.m().interceptor_state = InterceptorState::SkipNonMasking;
                    }
                    return true;
                }
                InterceptorState::ProcessNonMasking => return false,
            }
        }
        matches!(self.interceptor_state, InterceptorState::ProcessNonMasking)
    }

    #[inline]
    pub unsafe fn next_holder(&self, map: Tagged<Map>) -> Tagged<JSReceiver> {
        if map.prototype().base.base.eq(ReadOnlyRoots::from_isolate(self.isolate).null_value().base.base.base) {
            return Tagged::new();
        }
        let check_prototype_chain = self.check_prototype_chain()
            || matches!(self.interceptor_state, InterceptorState::SkipNonMaskingOwnProperty);
        if !check_prototype_chain && !is_js_global_proxy_map(map) {
            return Tagged::new();
        }
        cast::<JSReceiver, JSPrototype, _, _>(map.prototype())
    }

    pub unsafe fn not_found_with_holder(&self, holder: Tagged<JSReceiver>) -> LookupIteratorState {
        if !is_js_typed_array_heap_object(holder.base) {
            return LookupIteratorState::NOT_FOUND;
        }
        if self.is_element() {
            return LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND;
        }
        if !is_string_heap_object(self.name.deref().base) {
            return LookupIteratorState::NOT_FOUND;
        }
        if is_special_index(cast::<String, Name, _, _>(self.name.deref())) {
            LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
        } else {
            LookupIteratorState::NOT_FOUND
        }
    }
}

pub unsafe fn has_interceptor_no_is_element(map: Tagged<Map>, index: usize) -> bool { map.has_named_interceptor() }

pub unsafe fn has_interceptor_is_element(map: Tagged<Map>, index: usize) -> bool {
    if index > JSObject::MAX_ELEMENT_INDEX as usize {
        // There is currently no way to install interceptors on an object with
        // typed array elements.
        // DCHECK(!map->has_typed_array_or_rab_gsab_typed_array_elements());
        return map.has_named_interceptor();
    }
    map.has_indexed_interceptor()
}

impl LookupIterator {
    pub unsafe fn lookup_in_special_holder_no_is_element(
        &self,
        map: Tagged<Map>,
        holder: Tagged<JSReceiver>,
    ) -> LookupIteratorState {
        let on = self.state;
        match on {
            LookupIteratorState::NOT_FOUND
            | LookupIteratorState::ACCESS_CHECK
            | LookupIteratorState::INTERCEPTOR
            | LookupIteratorState::MODULE_NAMESPACE => {
                'case: {
                    'case2: {
                        'case3: {
                            match on {
                                LookupIteratorState::NOT_FOUND => {}
                                LookupIteratorState::ACCESS_CHECK => break 'case3,
                                LookupIteratorState::INTERCEPTOR => break 'case2,
                                _ => break 'case,
                            }
                            if is_js_proxy_map(map) {
                                if !self.name.is_any_private() {
                                    return LookupIteratorState::JSPROXY;
                                }
                            }
                            if is_js_module_namespace_map(map) {
                                if !self.name.is_any_private() {
                                    return LookupIteratorState::MODULE_NAMESPACE;
                                }
                            }
                            if is_any_wasm_object_map(map) {
                                return LookupIteratorState::WASM_OBJECT;
                            }
                            if map.is_access_check_needed() {
                                if !self.name.is_private_internal() {
                                    return LookupIteratorState::ACCESS_CHECK;
                                }
                            }
                        }
                        if self.check_interceptor()
                            && has_interceptor_no_is_element(map, self.index)
                            && !self.skip_interceptor_no_is_element(cast::<JSObject, JSReceiver, _, _>(holder))
                        {
                            if !self.name.is_any_private() {
                                return LookupIteratorState::INTERCEPTOR;
                            }
                        }
                    }
                    if is_js_global_object_map(map) && !self.is_js_array_element(false) {
                        let dict = cast::<JSGlobalObject, JSReceiver, _, Tagged<JSGlobalObject>>(holder)
                            .global_dictionary(ACQUIRE_LOAD);
                        self.m().number = dict.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, GlobalDictionaryShape, BaseNameDictionaryShape>(self.isolate(), self.name);
                        if self.number.is_not_found() {
                            return LookupIteratorState::NOT_FOUND;
                        }
                        let cell = dict.cell_at(self.number);
                        if is_property_cell_hole_object(cell.value()) {
                            return LookupIteratorState::NOT_FOUND;
                        }
                        self.m().property_details = cell.property_details();
                        self.m().has_property = true;
                        match self.property_details.kind() {
                            PropertyKind::Data => return LookupIteratorState::DATA,
                            PropertyKind::Accessor => return LookupIteratorState::ACCESSOR,
                        }
                    }
                }
                self.lookup_in_regular_holder_no_is_element(map, holder)
            }
            LookupIteratorState::ACCESSOR | LookupIteratorState::DATA | LookupIteratorState::WASM_OBJECT => {
                LookupIteratorState::NOT_FOUND
            }
            LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
            | LookupIteratorState::JSPROXY
            | LookupIteratorState::TRANSITION
            | LookupIteratorState::STRING_LOOKUP_START_OBJECT => unreachable!(),
        }
    }

    pub unsafe fn lookup_in_special_holder_is_element(
        &self,
        map: Tagged<Map>,
        holder: Tagged<JSReceiver>,
    ) -> LookupIteratorState {
        let on = self.state;
        match on {
            LookupIteratorState::NOT_FOUND
            | LookupIteratorState::ACCESS_CHECK
            | LookupIteratorState::INTERCEPTOR
            | LookupIteratorState::MODULE_NAMESPACE => {
                'case: {
                    'case2: {
                        'case3: {
                            match on {
                                LookupIteratorState::NOT_FOUND => {}
                                LookupIteratorState::ACCESS_CHECK => break 'case3,
                                LookupIteratorState::INTERCEPTOR => break 'case2,
                                _ => break 'case,
                            }
                            if is_js_proxy_map(map) {
                                return LookupIteratorState::JSPROXY;
                            }
                            if is_js_module_namespace_map(map) {
                                return LookupIteratorState::MODULE_NAMESPACE;
                            }
                            if is_any_wasm_object_map(map) {
                                return LookupIteratorState::WASM_OBJECT;
                            }
                            if map.is_access_check_needed() {
                                return LookupIteratorState::ACCESS_CHECK;
                            }
                        }
                        if self.check_interceptor()
                            && has_interceptor_is_element(map, self.index)
                            && !self.skip_interceptor_is_element(cast::<JSObject, JSReceiver, _, _>(holder))
                        {
                            return LookupIteratorState::INTERCEPTOR;
                        }
                    }
                    if is_js_global_object_map(map) && !self.is_js_array_element(true) {
                        let dict = cast::<JSGlobalObject, JSReceiver, _, Tagged<JSGlobalObject>>(holder)
                            .global_dictionary(ACQUIRE_LOAD);
                        self.m().number = dict.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX }, { GlobalDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, GlobalDictionaryShape, BaseNameDictionaryShape>(self.isolate(), self.name);
                        if self.number.is_not_found() {
                            return LookupIteratorState::NOT_FOUND;
                        }
                        let cell = dict.cell_at(self.number);
                        if is_property_cell_hole_object(cell.value()) {
                            return LookupIteratorState::NOT_FOUND;
                        }
                        self.m().property_details = cell.property_details();
                        self.m().has_property = true;
                        match self.property_details.kind() {
                            PropertyKind::Data => return LookupIteratorState::DATA,
                            PropertyKind::Accessor => return LookupIteratorState::ACCESSOR,
                        }
                    }
                }
                self.lookup_in_regular_holder_is_element(map, holder)
            }
            LookupIteratorState::ACCESSOR | LookupIteratorState::DATA | LookupIteratorState::WASM_OBJECT => {
                LookupIteratorState::NOT_FOUND
            }
            LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
            | LookupIteratorState::JSPROXY
            | LookupIteratorState::TRANSITION
            | LookupIteratorState::STRING_LOOKUP_START_OBJECT => unreachable!(),
        }
    }
}

rt::forward!(LookupIterator as LookupInSpecialHolder<false>: lookup_in_special_holder(&self, map: Tagged<Map>, holder: Tagged<JSReceiver>) -> LookupIteratorState = Self::lookup_in_special_holder_no_is_element);
rt::forward!(LookupIterator as LookupInSpecialHolder<true>: lookup_in_special_holder(&self, map: Tagged<Map>, holder: Tagged<JSReceiver>) -> LookupIteratorState = Self::lookup_in_special_holder_is_element);

impl LookupIterator {
    pub unsafe fn lookup_in_regular_holder_no_is_element(
        &self,
        map: Tagged<Map>,
        holder: Tagged<JSReceiver>,
    ) -> LookupIteratorState {
        // DCHECK(!is_wasm_object(holder));
        if !map.is_dictionary_map() {
            let descriptors = map.instance_descriptors();
            self.m().number = descriptors.search_with_cache(self.isolate, self.name.deref(), map);
            if self.number.is_not_found() {
                return self.not_found_with_holder(holder);
            }
            self.m().property_details = descriptors.get_details(self.number);
        } else {
            // DCHECK_IMPLIES(is_js_proxy(holder), name()->is_any_private());
            let dict = holder.property_dictionary();
            self.m().number = dict.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(self.isolate(), self.name);
            if self.number.is_not_found() {
                return self.not_found_with_holder(holder);
            }
            self.m().property_details = dict.details_at_name_dictionary(self.number);
        }
        self.m().has_property = true;
        match self.property_details.kind() {
            PropertyKind::Data => LookupIteratorState::DATA,
            PropertyKind::Accessor => LookupIteratorState::ACCESSOR,
        }
    }

    pub unsafe fn lookup_in_regular_holder_is_element(
        &self,
        map: Tagged<Map>,
        holder: Tagged<JSReceiver>,
    ) -> LookupIteratorState {
        // DCHECK(!is_wasm_object(holder));
        if self.is_element_with_object(holder) {
            let js_object = cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(holder);
            let accessor = js_object.get_elements_accessor();
            let backing_store = js_object.elements();
            self.m().number = accessor.get_entry_for_index(self.isolate, js_object, backing_store, self.index);
            if self.number.is_not_found() {
                return if is_js_typed_array_heap_object(holder.base) {
                    LookupIteratorState::TYPED_ARRAY_INDEX_NOT_FOUND
                } else {
                    LookupIteratorState::NOT_FOUND
                };
            }
            self.m().property_details = accessor.get_details(js_object, self.number);
            if map.has_frozen_elements() {
                self.m().property_details = self.property_details.copy_add_attributes(FROZEN);
            } else if map.has_sealed_elements() {
                self.m().property_details = self.property_details.copy_add_attributes(SEALED);
            }
        } else if !map.is_dictionary_map() {
            let descriptors = map.instance_descriptors();
            self.m().number = descriptors.search_with_cache(self.isolate, self.name.deref(), map);
            if self.number.is_not_found() {
                return self.not_found_with_holder(holder);
            }
            self.m().property_details = descriptors.get_details(self.number);
        } else {
            // DCHECK_IMPLIES(is_js_proxy(holder), name()->is_any_private());
            let dict = holder.property_dictionary();
            self.m().number = dict.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(self.isolate(), self.name);
            if self.number.is_not_found() {
                return self.not_found_with_holder(holder);
            }
            self.m().property_details = dict.details_at_name_dictionary(self.number);
        }
        self.m().has_property = true;
        match self.property_details.kind() {
            PropertyKind::Data => LookupIteratorState::DATA,
            PropertyKind::Accessor => LookupIteratorState::ACCESSOR,
        }
    }
}

rt::forward!(LookupIterator as LookupInRegularHolder<false>: lookup_in_regular_holder(&self, map: Tagged<Map>, holder: Tagged<JSReceiver>) -> LookupIteratorState = Self::lookup_in_regular_holder_no_is_element);
rt::forward!(LookupIterator as LookupInRegularHolder<true>: lookup_in_regular_holder(&self, map: Tagged<Map>, holder: Tagged<JSReceiver>) -> LookupIteratorState = Self::lookup_in_regular_holder_is_element);

impl LookupIterator {
    /// Test whether the object has an internal marker property.
    /// This is a specialization of function LookupInRegularHolder above
    /// which is tailored to test whether an object has an internal marker
    /// property.
    pub unsafe fn has_internal_marker_property(
        isolate: Ptr<Isolate>,
        holder: Tagged<JSReceiver>,
        marker: DirectHandle<Symbol>,
    ) -> bool {
        let map = holder.map();
        if map.is_dictionary_map() {
            let dict = holder.property_dictionary();
            let entry = dict.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, <DirectHandle<Name>>::from_direct_handle_symbol(marker));
            entry.is_found()
        } else {
            let descriptors = map.instance_descriptors();
            let entry = descriptors.search_with_cache(isolate, Tagged::from_tagged(marker.deref()), map);
            entry.is_found()
        }
    }

    pub unsafe fn get_interceptor_for_failed_access_check(&self) -> DirectHandle<InterceptorInfo> {
        rt::dcheck!(matches!(self.state, LookupIteratorState::ACCESS_CHECK));
        // Skip the interceptors for private
        if self.is_any_private_name() {
            return DirectHandle::new();
        }
        let access_check_info = AccessCheckInfo::get(self.isolate, cast::<JSObject, JSReceiver, _, _>(self.holder));
        if !access_check_info.base.is_null() {
            // There is currently no way to create objects with typed array elements
            // and access checks.
            // DCHECK(!holder->map()->has_typed_array_or_rab_gsab_typed_array_elements());
            let interceptor = (if self.is_js_array_element(self.is_element()) {
                access_check_info.indexed_interceptor()
            } else {
                access_check_info.named_interceptor()
            })
            .base;
            if interceptor.ne(TaggedObject::new().base) {
                return direct_handle_tagged(
                    cast::<InterceptorInfo, Object, _, Tagged<InterceptorInfo>>(interceptor),
                    self.isolate,
                );
            }
        }
        DirectHandle::new()
    }

    /// Lookup a 'cached' private property for an accessor.
    /// If not found returns false and leaves the LookupIterator unmodified.
    // DCHECK_EQ(state(), LookupIterator::ACCESSOR);
    pub unsafe fn try_lookup_cached_property_with_accessor(&self, accessor: DirectHandle<AccessorPair>) -> bool {
        self.lookup_cached_property(accessor)
    }

    pub unsafe fn try_lookup_cached_property(&self) -> bool {
        if !matches!(self.state(), LookupIteratorState::ACCESSOR) {
            return false;
        }
        let accessor_pair = Self::get_accessors(self.p().raw());
        is_accessor_pair(accessor_pair.deref_object())
            && self.lookup_cached_property(cast::<AccessorPair, Object, _, _>(accessor_pair))
    }

    pub unsafe fn lookup_cached_property(&self, accessor_pair: DirectHandle<AccessorPair>) -> bool {
        if !self.holder_is_receiver_or_hidden_prototype() {
            return false;
        }
        if !self.lookup_start_object.is_identical_to_direct_handle(self.receiver)
            && !self.lookup_start_object.is_identical_to_direct_handle_2(self.holder)
        {
            return false;
        }
        rt::dcheck!(matches!(self.state(), LookupIteratorState::ACCESSOR));
        // DCHECK(IsAccessorPair(*accessor_pair));
        let getter = accessor_pair.getter();
        let maybe_name = FunctionTemplateInfo::try_get_cached_property_name(self.isolate(), getter);
        if !maybe_name.base.base.base.base.base.has_value() {
            return false;
        }
        if is_js_function(getter) {
            // If the getter was a JSFunction there's no guarantee that the holder
            // actually has a property with the cached name. In that case look it up to
            // make sure.
            rt::local!(
                it = Self::construct(
                    self.isolate,
                    DirectHandle::from_direct_handle_js_receiver(self.holder),
                    direct_handle_tagged(*maybe_name.value_mut(), self.isolate),
                    LookupIteratorConfiguration::DEFAULT
                )
            );
            if !matches!(it.state(), LookupIteratorState::DATA) {
                return false;
            }
            self.m().name = it.name();
        } else {
            self.m().name = direct_handle_tagged::<Name, _, Handle_2<Name>>(*maybe_name.value_mut(), self.isolate);
        }
        // We have found a cached property! Modify the iterator accordingly.
        self.restart();
        let _cmp = matches!(self.state(), LookupIteratorState::DATA);
        rt::check!(_cmp, v8_fatal, c"state() == LookupIterator::DATA");
        true
    }
}

impl ConcurrentLookupIterator {
    pub unsafe fn try_get_own_cow_element(
        isolate: Ptr<Isolate>,
        array_elements: Tagged<FixedArray>,
        elements_kind: ElementsKind,
        array_length: i32,
        index: usize,
    ) -> optional_3<TaggedObject> {
        let _cmp =
            cmp_eq_impl_lhs_map(array_elements.map(), ReadOnlyRoots::from_isolate(isolate).fixed_cow_array_map());
        rt::check!(_cmp, v8_fatal, c"array_elements->map() == ReadOnlyRoots(isolate).fixed_cow_array_map()");
        rt::dcheck!(is_fast_elements_kind(elements_kind) && is_smi_or_object_elements_kind(elements_kind));
        rt::dcheck!(array_length >= 0);
        //  ________________________________________
        // ( Check against both JSArray::length and )
        // ( FixedArray::length.                    )
        //  ----------------------------------------
        //         o   ^__^
        //          o  (oo)\_______
        //             (__)\       )\/\
        //                 ||----w |
        //                 ||     ||
        // The former is the source of truth, but due to concurrent reads it may not
        // match the given `array_elements`.
        if index >= array_length as usize {
            return optional_3::new();
        }
        if index >= *Ptr::to(&mut array_elements.ulength()).value_move() as usize {
            return optional_3::new();
        }
        let result = array_elements.get(index as u32);
        //  ______________________________________
        // ( Filter out holes irrespective of the )
        // ( elements kind.                       )
        //  --------------------------------------
        //         o   ^__^
        //          o  (..)\_______
        //             (__)\       )\/\
        //                 ||----w |
        //                 ||     ||
        // The elements kind may not be consistent with the given elements backing
        // store.
        if result.eq(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base) {
            return optional_3::new();
        }
        optional_3::from_value(result)
    }

    pub unsafe fn try_get_own_constant_element(
        result_out: Ptr<TaggedObject>,
        isolate: Ptr<Isolate>,
        local_isolate: Ptr<LocalIsolate>,
        holder: Tagged<JSObject>,
        elements: Tagged<FixedArrayBase>,
        elements_kind: ElementsKind,
        index: usize,
    ) -> ConcurrentLookupIteratorResult {
        rt::dcheck!(index <= JSObject::MAX_ELEMENT_INDEX as usize);
        // Own 'constant' elements (PropertyAttributes READ_ONLY|DONT_DELETE) occur in
        // three main cases:
        //
        // 1. Frozen elements: guaranteed constant.
        // 2. Dictionary elements: may be constant.
        // 3. String wrapper elements: guaranteed constant.

        // Interesting field reads below:
        //
        // - elements.length (immutable on FixedArrays).
        // - elements[i] (immutable if constant; be careful around dictionaries).
        // - holder.as_js_primitive_wrapper.value.as_string.length (immutable).
        // - holder.as_js_primitive_wrapper.value.as_string[i] (immutable).
        // - roots.single_character_string(charcode).

        if is_frozen_elements_kind(elements_kind) {
            if !is_fixed_array_heap_object(elements.base) {
                return ConcurrentLookupIteratorResult::GaveUp;
            }
            let elements_fixed_array = cast::<FixedArray, FixedArrayBase, _, Tagged<FixedArray>>(elements);
            if index >= *Ptr::to(&mut elements_fixed_array.ulength()).value_move() as usize {
                return ConcurrentLookupIteratorResult::GaveUp;
            }
            let result = elements_fixed_array.get(index as u32);
            if is_holey_elements_kind_for_read(elements_kind)
                && result.eq(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base)
            {
                return ConcurrentLookupIteratorResult::NotPresent;
            }
            *result_out.m() = result;
            ConcurrentLookupIteratorResult::Present
        } else if is_dictionary_elements_kind(elements_kind) {
            if !is_number_dictionary_heap_object(elements.base) {
                return ConcurrentLookupIteratorResult::GaveUp;
            }
            // TODO(jgruber, v8:7790): Add support. Dictionary elements require racy
            // NumberDictionary lookups. This should be okay in general (slot iteration
            // depends only on the dict's capacity), but 1. we'd need to update
            // NumberDictionary methods to do atomic reads, and 2. the dictionary
            // elements case isn't very important for callers of this function.
            ConcurrentLookupIteratorResult::GaveUp
        } else if is_string_wrapper_elements_kind(elements_kind) {
            // In this case we don't care about the actual `elements`. All in-bounds
            // reads are redirected to the wrapped String.

            let js_value = cast::<JSPrimitiveWrapper, JSObject, _, Tagged<JSPrimitiveWrapper>>(holder);
            let wrapped_string = cast::<String, JSAny, _, Tagged<String>>(js_value.value());
            Self::try_get_own_char(result_out.cast(), isolate, local_isolate, wrapped_string, index)
        } else {
            ConcurrentLookupIteratorResult::GaveUp
        }
    }

    pub unsafe fn try_get_own_char(
        result_out: Ptr<Tagged<String>>,
        isolate: Ptr<Isolate>,
        local_isolate: Ptr<LocalIsolate>,
        string: Tagged<String>,
        index: usize,
    ) -> ConcurrentLookupIteratorResult {
        // The access guard below protects string accesses related to internalized
        // strings.
        // TODO(jgruber): Support other string kinds.
        let string_map = string.map_with_tag(ACQUIRE_LOAD);
        let type_ = string_map.instance_type();
        if !(is_internalized_string(type_) || is_thin_string(type_)) {
            return ConcurrentLookupIteratorResult::GaveUp;
        }
        let length = string.length();
        if index >= length as usize {
            return ConcurrentLookupIteratorResult::GaveUp;
        }
        let charcode: u16 = {
            rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(local_isolate));
            string.get_with_access_guard(index as u32, access_guard)
        };
        if charcode > Latin1::MAX_CHAR {
            return ConcurrentLookupIteratorResult::GaveUp;
        }
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let value = Tagged::from_tagged_read_only(roots.single_character_string(charcode as i32));
        *result_out.m() = value;
        ConcurrentLookupIteratorResult::Present
    }

    pub unsafe fn try_get_property_cell(
        isolate: Ptr<Isolate>,
        local_isolate: Ptr<LocalIsolate>,
        holder: DirectHandle<JSGlobalObject>,
        name: DirectHandle<Name>,
        search_cached_property: SearchCachedProperty,
    ) -> optional_3<Tagged<PropertyCell>> {
        let holder_map = holder.map();
        if holder_map.is_access_check_needed() {
            return optional_3::new();
        }
        if holder_map.has_named_interceptor() {
            return optional_3::new();
        }
        let dict = holder.global_dictionary(ACQUIRE_LOAD);
        let mut maybe_cell = dict.try_find_property_cell_for_concurrent_lookup_iterator(isolate, name, RELAXED_LOAD);
        if !maybe_cell.base.base.base.base.base.has_value() {
            return optional_3::new();
        }
        let mut cell = *maybe_cell.value_mut();
        if matches!(cell.property_details_with_tag(ACQUIRE_LOAD).kind(), PropertyKind::Accessor) {
            if matches!(search_cached_property, SearchCachedProperty::No) {
                return optional_3::new();
            }
            let maybe_accessor_pair = cell.value_with_tag(ACQUIRE_LOAD);
            if !is_accessor_pair(maybe_accessor_pair) {
                return optional_3::new();
            }
            let maybe_cached_property_name = FunctionTemplateInfo::try_get_cached_property_name(
                isolate,
                cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(maybe_accessor_pair)
                    .getter_with_acquire_load_tag(ACQUIRE_LOAD),
            );
            if !maybe_cached_property_name.base.base.base.base.base.has_value() {
                return optional_3::new();
            }
            maybe_cell = dict.try_find_property_cell_for_concurrent_lookup_iterator(
                isolate,
                direct_handle_tagged_local_isolate(*maybe_cached_property_name.deref_mut_2(), local_isolate),
                RELAXED_LOAD,
            );
            if !maybe_cell.base.base.base.base.base.has_value() {
                return optional_3::new();
            }
            cell = *maybe_cell.value_mut();
            if !matches!(cell.property_details_with_tag(ACQUIRE_LOAD).kind(), PropertyKind::Data) {
                return optional_3::new();
            }
        }
        // DCHECK(maybe_cell.has_value());
        // DCHECK_EQ(cell->property_details(ACQUIRE_LOAD).kind(), PropertyKind::Data);
        optional_3::from_value(cell)
    }
}

const HASH: usize = core::mem::offset_of!(Name, raw_hash_field);

const STRING_LENGTH: usize = core::mem::offset_of!(String, length);

const SYMBOL_FLAGS: usize = core::mem::offset_of!(Symbol, flags);

const ARRAY_LENGTH: usize = core::mem::offset_of!(JSArray, length);

const CAPACITY: usize = FIRST + 4 * HashTableBase::CAPACITY_INDEX as usize;

const KEYS: usize = FIRST + 4 * HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX as usize;

/// Below them is a name's type and whether its hash is an index.
const HASH_SHIFT: u32 = 2;

/// Of a symbol's flags: a private symbol, name, method or brand.
const PRIVATE_SYMBOL: u32 = 3;

const CHECKED: () = assert!(
    core::mem::offset_of!(LookupIterator, has_property) == core::mem::offset_of!(LookupIterator, state) + 4
        && core::mem::offset_of!(LookupIterator, interceptor_state) == core::mem::offset_of!(LookupIterator, state) + 8
);

const CHECKED_2: () = assert!(LookupIteratorState::ACCESSOR as u32 + 1 == LookupIteratorState::DATA as u32);

const CHECKED_3: () = assert!(
    HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE == 3
        && HOLE_NAN_INT64 as u32 == (HOLE_NAN_INT64 >> 32) as u32
);

const CHECKED_4: () = assert!(
    ElementsKind::HOLEY_SMI_ELEMENTS as u32
        & ElementsKind::HOLEY_ELEMENTS as u32
        & ElementsKind::HOLEY_DOUBLE_ELEMENTS as u32
        & ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS as u32
        & ElementsKind::HOLEY_SEALED_ELEMENTS as u32
        & ElementsKind::HOLEY_FROZEN_ELEMENTS as u32
        & 1
        == 1
);

/// The end of a walk, and what `finish` writes for it.
#[derive(Clone, Copy)]
struct Walk {
    /// `state_` and above it `has_property_`, or CPP.
    state: u64,
    holder: usize,
    number: usize,
    details: u32,
}

/// C++ has to look.
const CPP: Walk = Walk { state: u64::MAX, holder: 0, number: 0, details: 0 };

/// `holder` has it.
#[inline(always)]
fn found(holder: usize, number: usize, details: u32) -> Walk {
    // An accessor's kind is 1, and its state is the one below that of data.
    Walk {
        state: (1 << 32 | LookupIteratorState::DATA as u64).wrapping_sub((details & 1) as u64),
        holder,
        number,
        details,
    }
}

/// Nobody has it, and `holder` was the last one.
#[inline(always)]
fn nobody(holder: usize) -> Walk {
    Walk { state: LookupIteratorState::NOT_FOUND as u64, holder, number: usize::MAX, details: 0 }
}

/// Detached ones have a type of their own.
#[inline(always)]
fn is_typed_array(kind: u32) -> bool {
    kind.wrapping_sub(instance_types::FIRST_JS_TYPED_ARRAY_TYPE as u32)
        <= instance_types::LAST_JS_TYPED_ARRAY_TYPE as u32 - instance_types::FIRST_JS_TYPED_ARRAY_TYPE as u32
}

/// The way of a name that is unique. `start` is a JSReceiver with this map, whose type is `kind`.
#[inline(always)]
unsafe fn walk_with_name(
    this: *mut LookupIterator,
    start: usize,
    name: usize,
    prototypes: bool,
    map: usize,
    kind: u32,
) -> Walk {
    let cage = start & CAGE;
    let key = name as u32;
    let (mut holder, mut map, mut kind) = (start, map, kind);
    loop {
        if kind <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32 {
            return CPP;
        }
        let bits = word(map, BIT_FIELD_3);
        if bits & IS_DICTIONARY_MAP == 0 {
            let count = (bits >> DESCRIPTORS_SHIFT & DESCRIPTORS_MASK) as usize;
            if count != 0 {
                let entries = cage.wrapping_add(word(map, DESCRIPTORS) as usize).wrapping_add(ENTRIES - TAG);
                let mut number;
                if count <= 8 && entries & 4095 <= 4096 - 8 * ENTRY {
                    number = search(entries, count, key);
                } else {
                    // `DescriptorArray::SearchWithCache`
                    let cache = Isolate::descriptor_lookup_cache_raw(rt::Pointer::address((*this).isolate));
                    let (source, unique) =
                        (rt::bit_cast::<usize, Tagged<Map>>(map), rt::bit_cast::<usize, Tagged<Name>>(name));
                    let cached = DescriptorLookupCache::lookup_raw(cache, source, unique);
                    // kNotFound is a very large number then.
                    number = cached as u32 as usize;
                    if cached == DescriptorLookupCache::ABSENT {
                        if !can_search(entries, count) {
                            return CPP;
                        }
                        number = search(entries, count, key);
                        DescriptorLookupCache::update_raw(
                            cache,
                            source,
                            unique,
                            if number < count { number as i32 } else { DescriptorArray::NOT_FOUND },
                        );
                    }
                }
                if number < count {
                    let details =
                        *(entries.wrapping_add(ENTRY.wrapping_mul(number)).wrapping_add(4) as *const i32) >> 1;
                    return found(holder, number, details as u32);
                }
            }
        } else {
            let properties = word(holder, PROPERTIES);
            // A Smi is a hash, and there are no properties.
            if properties & TAG as u32 != 0 {
                let dictionary = cage.wrapping_add(properties as usize);
                let mask = (word(dictionary, CAPACITY) >> 1).wrapping_sub(1);
                let mut number = word(name, HASH) >> HASH_SHIFT & mask;
                let mut step: u32 = 1;
                loop {
                    let entry = dictionary.wrapping_add(KEYS - TAG).wrapping_add(ENTRY.wrapping_mul(number as usize));
                    let there = *(entry as *const u32);
                    if there == key {
                        let details = *(entry.wrapping_add(8) as *const i32) >> 1;
                        return found(holder, number as usize, details as u32);
                    }
                    if there == crate::static_roots::UndefinedValue {
                        break;
                    }
                    number = number.wrapping_add(step) & mask;
                    step = step.wrapping_add(1);
                }
            }
        }
        // `LookupIterator::NotFound`: the name may be a number that isn't an index.
        if is_typed_array(kind)
            && word(cage.wrapping_add(word(name, 0) as usize), TYPE_AND_BITS) & 0xffff
                < instance_types::FIRST_NONSTRING_TYPE as u32
        {
            return CPP;
        }
        let next = word(map, PROTOTYPE);
        if !prototypes || next == crate::static_roots::NullValue {
            return nobody(holder);
        }
        holder = cage.wrapping_add(next as usize);
        map = cage.wrapping_add(word(holder, 0) as usize);
        kind = word(map, TYPE_AND_BITS) & 0xffff;
    }
}

/// The way of an index that isn't above JSObject::kMaxElementIndex. `bits` are the map's from its type on.
#[inline(always)]
unsafe fn walk_with_index(start: usize, index: usize, prototypes: bool, map: usize, bits: u32) -> Walk {
    let cage = start & CAGE;
    let (mut holder, mut map, mut bits) = (start, map, bits);
    let starts_with_array = bits & 0xffff == instance_types::JS_ARRAY_TYPE as u32;
    loop {
        let kind = bits >> KIND_SHIFT;
        if bits & 0xffff <= instance_types::LAST_SPECIAL_RECEIVER_TYPE as u32
            || kind > ElementsKind::HOLEY_FROZEN_ELEMENTS as u32
        {
            return CPP;
        }
        let elements = cage.wrapping_add(word(holder, ELEMENTS) as usize);
        let length = if bits & 0xffff == instance_types::JS_ARRAY_TYPE as u32 {
            word(holder, ARRAY_LENGTH) >> 1
        } else {
            word(elements, LENGTH)
        };
        if index < length as usize {
            let first = elements.wrapping_add(FIRST - TAG);
            let is_hole = if kind & 1 == 0 {
                false
            } else if kind == ElementsKind::HOLEY_DOUBLE_ELEMENTS as u32 {
                *(first.wrapping_add(index.wrapping_mul(8)) as *const u64) == HOLE_NAN_INT64 as u64
            } else {
                *(first.wrapping_add(index.wrapping_mul(4)) as *const u32) == crate::static_roots::TheHoleValue
            };
            if !is_hole {
                if starts_with_array && holder != start {
                    // It counts these.
                    return CPP;
                }
                let mut details = PropertyDetails::empty(PropertyCellType::NO_CELL);
                if kind >= ElementsKind::PACKED_SEALED_ELEMENTS as u32 {
                    details = details.copy_add_attributes(if kind >= ElementsKind::PACKED_FROZEN_ELEMENTS as u32 {
                        FROZEN
                    } else {
                        SEALED
                    });
                }
                return found(holder, index, rt::bit_cast::<PropertyDetails, u32>(details));
            }
        }
        let next = word(map, PROTOTYPE);
        if !prototypes || next == crate::static_roots::NullValue {
            return nobody(holder);
        }
        holder = cage.wrapping_add(next as usize);
        map = cage.wrapping_add(word(holder, 0) as usize);
        bits = word(map, TYPE_AND_BITS);
    }
}

/// What the constructor's arguments say.
#[inline(always)]
unsafe fn begin(
    this: *mut LookupIterator,
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny, Handle<JSAny>>,
    name: DirectHandle<Name>,
    index: usize,
    start: DirectHandle<JSAny, Handle<JSAny>>,
    configuration: LookupIteratorConfiguration,
) {
    (*this).configuration = configuration;
    (*this).interceptor_state = InterceptorState::Uninitialized;
    (*this).isolate = isolate.into();
    (*this).name = name;
    (*this).transition = core::mem::zeroed();
    (*this).receiver = receiver;
    (*this).lookup_start_object = start;
    (*this).index = index;
}

/// What a walk has found.
#[inline(always)]
unsafe fn end(this: *mut LookupIterator, state: u64, details: u32, number: usize, holder: DirectHandle<JSReceiver>) {
    ((&raw mut (*this).state) as *mut u64).write_unaligned(state);
    (*this).property_details = rt::bit_cast::<u32, PropertyDetails>(details);
    (*this).number = rt::bit_cast::<usize, InternalIndex>(number);
    (*this).holder = holder;
}

/// Nothing is found, and no holder known: so `Start` wants it.
#[inline(always)]
unsafe fn empty(this: *mut LookupIterator, state: u64) { end(this, state, 0, usize::MAX, core::mem::zeroed()); }

const STRING_START: u64 = 1 << 32 | LookupIteratorState::STRING_LOOKUP_START_OBJECT as u64;

const NOTHING: u64 = LookupIteratorState::NOT_FOUND as u64;

#[inline(always)]
unsafe fn finish(this: *mut LookupIterator, walk: Walk) {
    // The object from which the lookup starts has a handle already.
    let mut holder =
        rt::bit_cast::<DirectHandle<JSAny, Handle<JSAny>>, DirectHandle<JSReceiver>>((*this).lookup_start_object);
    if walk.holder != object_of(holder) {
        holder = <DirectHandle<JSReceiver>>::new_raw::<Tagged<JSReceiver>>(
            rt::bit_cast::<usize, Tagged<JSReceiver>>(walk.holder),
            rt::Pointer::address((*this).isolate),
        );
    }
    end(this, walk.state, walk.details, walk.number, holder);
    compare_with_cpp(this);
}

/// The lookup of `name_`, whose name is `name`.
#[inline(always)]
unsafe fn look_up_name(this: *mut LookupIterator, name: usize) {
    let start = object_of((*this).lookup_start_object);
    let prototypes = (*this).configuration as u32 & LookupIteratorConfiguration::PrototypeChain as u32 != 0;
    let (mut holder, mut map, mut kind) = (start, 0, 0);
    if start & TAG != 0 {
        map = object_at(start, 0);
        kind = word(map, TYPE_AND_BITS) & 0xffff;
    }
    if kind < instance_types::FIRST_JS_RECEIVER_TYPE as u32 {
        // Strings are the only non-JSReceiver objects with properties (only elements and 'length') directly on the wrapper.
        if kind < instance_types::FIRST_NONSTRING_TYPE as u32
            && start & TAG != 0
            && name as u32 == crate::static_roots::length_string
        {
            return empty(this, STRING_START);
        }
        if !prototypes {
            return empty(this, NOTHING);
        }
        holder = rt::bit_cast::<Tagged<JSReceiver>, usize>(LookupIterator::get_root_for_non_js_receiver_raw(this));
        map = object_at(holder, 0);
        kind = word(map, TYPE_AND_BITS) & 0xffff;
    }
    let walk = walk_with_name(this, holder, name, prototypes, map, kind);
    if walk.state != CPP.state {
        return finish(this, walk);
    }
    empty(this, NOTHING);
    LookupIterator::start_raw::<false>(this);
}

/// The same for `index_`.
#[inline(always)]
unsafe fn look_up_index(this: *mut LookupIterator, index: usize) {
    let start = object_of((*this).lookup_start_object);
    if start & TAG != 0 && index <= JSObject::MAX_ELEMENT_INDEX as usize {
        let map = object_at(start, 0);
        let bits = word(map, TYPE_AND_BITS);
        if bits & 0xffff >= instance_types::FIRST_JS_RECEIVER_TYPE as u32 {
            let walk = walk_with_index(
                start,
                index,
                (*this).configuration as u32 & LookupIteratorConfiguration::PrototypeChain as u32 != 0,
                map,
                bits,
            );
            if walk.state != CPP.state {
                return finish(this, walk);
            }
        } else if bits & 0xffff < instance_types::FIRST_NONSTRING_TYPE as u32
            && index < word(start, STRING_LENGTH) as usize
        {
            return empty(this, STRING_START);
        }
    }
    empty(this, NOTHING);
    LookupIterator::start_raw::<true>(this);
}

#[inline(always)]
unsafe fn compare_with_cpp(_this: *mut LookupIterator) {}

#[inline(never)]
unsafe fn with_name(
    this: *mut LookupIterator,
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny, Handle<JSAny>>,
    name: DirectHandle<Name>,
    start_handle: DirectHandle<JSAny, Handle<JSAny>>,
    configuration: LookupIteratorConfiguration,
) {
    let (mut name, mut configuration) = (name, configuration);
    let mut key = object_of(name);
    let kind = word(object_at(key, 0), TYPE_AND_BITS) & 0xffff;
    if kind >= kNotInternalizedTag {
        if kind < instance_types::FIRST_NONSTRING_TYPE as u32 {
            // `Factory::InternalizeName`
            name = rt::bit_cast(StringTable::lookup_string_raw(
                Isolate::string_table_raw(isolate),
                isolate,
                rt::bit_cast(name),
            ));
            key = object_of(name);
        } else if word(key, SYMBOL_FLAGS) & PRIVATE_SYMBOL != 0 {
            // `ComputeConfiguration`
            configuration = LookupIteratorConfiguration::OWN_SKIP_INTERCEPTOR;
        }
    }
    begin(this, isolate, receiver, name, LookupIterator::INVALID_INDEX, start_handle, configuration);
    look_up_name(this, key);
}

#[inline(never)]
unsafe fn with_index(
    this: *mut LookupIterator,
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny, Handle<JSAny>>,
    name: DirectHandle<Name>,
    index: usize,
    start_handle: DirectHandle<JSAny, Handle<JSAny>>,
    configuration: LookupIteratorConfiguration,
) {
    // Maintain the invariant that if name_ is present, it is internalized.
    let name = if !name.is_null() && type_of_name(name) >= kNotInternalizedTag { core::mem::zeroed() } else { name };
    begin(this, isolate, receiver, name, index, start_handle, configuration);
    look_up_index(this, index);
}

#[inline(always)]
unsafe fn type_of_name(name: DirectHandle<Name>) -> u32 { word(object_at(object_of(name), 0), TYPE_AND_BITS) & 0xffff }

/// An index that only typed arrays and arrays of WebAssembly can have. For all others it is a name.
#[cold]
#[inline(never)]
unsafe fn with_large_index(
    this: *mut LookupIterator,
    isolate: *mut Isolate,
    receiver: DirectHandle<JSAny, Handle<JSAny>>,
    name: DirectHandle<Name>,
    index: usize,
    start_handle: DirectHandle<JSAny, Handle<JSAny>>,
    configuration: LookupIteratorConfiguration,
) {
    let start = object_of(start_handle);
    let mut kind = 0;
    if start & TAG != 0 {
        kind = word(object_at(start, 0), TYPE_AND_BITS) & 0xffff;
    }
    let mut name = name;
    if !is_typed_array(kind) && kind != instance_types::WASM_ARRAY_TYPE as u32 {
        // We will need the key represented as an internalized string.
        if name.is_null() {
            name = rt::bit_cast(Factory::size_to_string_raw(Isolate::factory_raw(isolate), index, true));
        }
        if type_of_name(name) & (IS_NOT_STRING_MASK | IS_NOT_INTERNALIZED_MASK) == kNotInternalizedTag {
            name = rt::bit_cast(StringTable::lookup_string_raw(
                Isolate::string_table_raw(isolate),
                isolate,
                rt::bit_cast(name),
            ));
        }
    } else if !name.is_null() && type_of_name(name) >= kNotInternalizedTag {
        name = core::mem::zeroed();
    }
    begin(this, isolate, receiver, name, index, start_handle, configuration);
    empty(this, NOTHING);
    LookupIterator::start_raw::<true>(this);
}

/// `FetchValue`. That of C++ does what needs a call or memory: numbers in fields of doubles, elements in dictionaries and typed arrays, the global object.
#[inline(always)]
unsafe fn fetch(
    this: *const LookupIterator,
    allow_allocation: AllowAllocation,
) -> DirectHandle<Object, Handle<Object>> {
    let holder = object_of((*this).holder);
    let map = object_at(holder, 0);
    let number = (*this).number.raw_value();
    let value;
    if (*this).index != LookupIterator::INVALID_INDEX {
        let kind = word(map, TYPE_AND_BITS) >> KIND_SHIFT;
        if (*this).index > JSObject::MAX_ELEMENT_INDEX as usize
            || kind > ElementsKind::HOLEY_FROZEN_ELEMENTS as u32
            || kind & !1 == ElementsKind::PACKED_DOUBLE_ELEMENTS as u32
        {
            return LookupIterator::fetch_value_raw(this, allow_allocation);
        }
        value = word(object_at(holder, ELEMENTS), FIRST.wrapping_add(number.wrapping_mul(4)));
    } else if word(map, BIT_FIELD_3) & IS_DICTIONARY_MAP == 0 {
        let details = (*this).property_details;
        if details.location() == PropertyLocation::Field {
            if details.representation().is_double() {
                return LookupIterator::fetch_value_raw(this, allow_allocation);
            }
            let storage = if details.is_in_object() { holder } else { object_at(holder, PROPERTIES) };
            value = word(storage, (details.field_offset() as usize).wrapping_mul(4));
        } else {
            value = word(object_at(map, DESCRIPTORS), (ENTRIES + 8).wrapping_add(ENTRY.wrapping_mul(number)));
        }
    } else {
        if word(map, TYPE_AND_BITS) & 0xffff == instance_types::JS_GLOBAL_OBJECT_TYPE as u32 {
            return LookupIterator::fetch_value_raw(this, allow_allocation);
        }
        value = word(object_at(holder, PROPERTIES), (KEYS + 4).wrapping_add(ENTRY.wrapping_mul(number)));
    }
    DirectHandle::<Object, Handle<Object>>::new_raw::<TaggedObject>(
        rt::bit_cast::<usize, TaggedObject>((holder & CAGE).wrapping_add(value as usize)),
        rt::Pointer::address((*this).isolate),
    )
}
