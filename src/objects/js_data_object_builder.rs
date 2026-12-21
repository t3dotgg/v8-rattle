// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-data-object-builder-inl.h, src/objects/js-data-object-builder.cc, src/objects/js-data-object-builder.h

use crate::lib::optional::optional_2;
use crate::lib::utility::exchange_2;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationAlignment, AllocationType, NewJSObjectType, TAGGED_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::json::json_parser::{
    JsonParser, MAY_HAVE_DUPLICATE_KEYS, MakeString, NamedPropertyIterator, NamedPropertyValueIterator,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::{FieldIndex, FieldIndexEncoding};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::{AccessorInfoHandling, JSObject};
use crate::src::objects::lookup::{LookupIterator, LookupIteratorConfiguration};
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::{EnforceDefineSemantics, Object, TransitionFlag, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_uninitialized_hole_object;
use crate::src::objects::property_details::{NONE, PropertyConstness};
use crate::src::objects::string::{CompareCharsEqual, InternalizedString, String};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_literals::{ObjectBoilerplateDescriptionIterator, RevisitValueIterator};
use crate::src::utils::boxed_float::Float64;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::fixed_primitive_array::PrimitiveArrayBase, src::objects::heap_object::is_heap_number,
    src::objects::property_details::PropertyKind, src::objects::property_details::PropertyLocation,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataObjectBuilder {
    pub isolate: Ptr<Isolate>,
    pub elements_kind: ElementsKind,
    pub expected_property_count: i32,
    pub heap_number_mode: HeapNumberMode,
    pub may_have_duplicate_keys: bool,
    pub map: DirectHandle<Map>,
    pub current_property_index: i32,
    pub extra_heap_numbers_needed: u32,
    pub object: Handle_2<JSObject>,
    pub expected_final_map: DirectHandle<Map>,
    pub property_count_in_expected_final_map: i32,
}

/// HeapNumberMode determines whether incoming HeapNumber values will be
/// guaranteed to be uniquely owned by this object, and therefore can be used
/// directly as mutable HeapNumbers for double representation fields.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapNumberMode {
    NormalHeapNumbers,
    HeapNumbersGuaranteedUniquelyOwned,
}

impl HeapNumberMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::HeapNumbersGuaranteedUniquelyOwned as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FoldedMutableHeapNumberAllocation {
    pub raw_bytes: Handle_2<ByteArray>,
}

impl FoldedMutableHeapNumberAllocation {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, count: u32) -> Self {
        let mut this = Self { raw_bytes: Handle_2::new() };
        if count == 0 {
            return this;
        }
        let size = count.wrapping_mul(size_of::<HeapNumber>() as u32);
        this.raw_bytes =
            isolate.factory().new_byte_array(size, AllocationType::Young, AllocationAlignment::TaggedAligned);
        this
    }

    #[inline]
    pub unsafe fn raw_bytes(self) -> Handle_2<ByteArray> { self.raw_bytes }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FoldedMutableHeapNumberAllocator {
    pub isolate: Ptr<Isolate>,
    pub roots: ReadOnlyRoots,
    pub raw_bytes: Handle_2<ByteArray>,
    pub mutable_double_address: usize,
}

impl FoldedMutableHeapNumberAllocator {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        allocation: Ptr<FoldedMutableHeapNumberAllocation>,
        no_gc: DisallowGarbageCollection,
    ) -> Self {
        let mut this = Self {
            isolate,
            roots: ReadOnlyRoots::from_isolate(isolate),
            raw_bytes: Handle_2::new(),
            mutable_double_address: 0,
        };
        if allocation.raw_bytes().base.is_null() {
            return this;
        }
        this.raw_bytes = allocation.raw_bytes();
        this.mutable_double_address = allocation.raw_bytes().begin().raw() as usize;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // Make all mutable HeapNumbers alive.
        if self.mutable_double_address == 0 {
            rt::dcheck!(self.raw_bytes.base.is_null());
            return;
        }
        // We should have calculated the exact correct number of mutable heap
        // numbers for the double fields we've seen, however nested value
        // allocations could have transitioned those double field to tagged.
        let raw_bytes_end = self.raw_bytes.end().raw() as usize;
        if self.mutable_double_address < raw_bytes_end {
            self.isolate.heap_mut().create_filler_object_at(
                self.mutable_double_address,
                checked_cast_i32_usize(raw_bytes_end.wrapping_sub(self.mutable_double_address)),
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            // DCHECK_EQ(mutable_double_address, raw_bytes_end);
        }
        // Before setting the length of mutable_double_buffer back to zero, we
        // must ensure that the sweeper is not running or has already swept the
        // object's page. Otherwise the GC can add the contents of
        // mutable_double_buffer to the free list.
        self.isolate.heap_mut().ensure_sweeping_completed_for_object(self.raw_bytes.deref().base);
        self.raw_bytes.set_length(0);
    }

    #[inline]
    pub unsafe fn allocate(&self, value: Float64) -> Tagged<HeapNumber> {
        rt::local!(AllocationWitness, mut witness = self.allocate_raw());
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), witness.p()).cast::<HeapNumber>();
        p.construct_float64(witness.p(), value);
        Tagged::from_ptr(p)
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self) -> Tagged<UninitializedHeapNumber> {
        rt::local!(AllocationWitness, mut witness = self.allocate_raw());
        let p = HeapObject::operator_new(size_of::<UninitializedHeapNumber>(), witness.p())
            .cast::<UninitializedHeapNumber>();
        p.construct(witness.p());
        Tagged::from_ptr(p)
    }

    #[inline]
    pub unsafe fn allocate_raw(&self, ret: Ptr<AllocationWitness>) {
        rt::dcheck!(
            self.mutable_double_address >= <PrimitiveArrayBase<ByteArray, u8>>::begin(&self.raw_bytes).raw() as usize
        );
        let obj = HeapObject::from_address(self.mutable_double_address);
        self.m().mutable_double_address = self.mutable_double_address.wrapping_add(size_of::<HeapNumber>());
        rt::dcheck!(
            self.mutable_double_address <= <PrimitiveArrayBase<ByteArray, u8>>::end(&self.raw_bytes).raw() as usize
        );
        *ret.m() = AllocationWitness::with_write_barrier_mode(obj, self.roots, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

impl rt::Destroy for FoldedMutableHeapNumberAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FoldedMutableHeapNumberAllocator) { FoldedMutableHeapNumberAllocator::destroy(&*this) }
}

impl JSDataObjectBuilder {
    /// Builds and returns an object whose properties are based on a property
    /// iterator.
    #[inline(always)]
    pub unsafe fn build_from_iterator<T: Copy>(
        &self,
        it: Ptr<NamedPropertyIterator<T>>,
        maybe_elements: MaybeDirectHandle<FixedArrayBase>,
    ) -> Handle_2<JSObject>
    where
        Ptr<u8>: CompareCharsEqual<T>,
        Ptr<u16>: CompareCharsEqual<T>,
        JsonParser<T>: MakeString,
    {
        self.m().may_have_duplicate_keys = MAY_HAVE_DUPLICATE_KEYS;
        let mut failed_property_add_key = <DirectHandle<InternalizedString>>::new();
        while !it.done() {
            let mut property_key = <DirectHandle<InternalizedString>>::new();
            if !self.try_add_fast_property_for_value_vector(
                it.get_key_chars(),
                move |expected_key: Handle_2<InternalizedString>| it.get_key(Handle_2::from_handle(expected_key)),
                move || it.get_value(true),
                property_key.p(),
            ) {
                failed_property_add_key = property_key;
                break;
            }
            it.advance();
        }
        let mut elements = <DirectHandle<FixedArrayBase>>::new();
        if !maybe_elements.to_handle(elements.p()) {
            elements =
                <DirectHandle<FixedArrayBase>>::from_handle_fixed_array(self.isolate.factory().empty_fixed_array());
        }
        let mut value_it = it.revisit_values();
        self.create_and_initialise_object_named_property_value_iterator(value_it.p(), elements);
        if !it.done() {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = exchange_2(failed_property_add_key.p(), <DirectHandle<InternalizedString>>::new());
            // DCHECK(!key.is_null());
            let value = Handle::<Object>::with_object_object(value_it.get_next(), self.isolate);
            self.add_slow_property(key, value);
            it.advance();
        }
        // Slow path: define remaining named properties.
        while !it.done() {
            // DCHECK(failed_property_add_key.is_null());
            let key = <DirectHandle<InternalizedString>>::from_handle(it.get_key(Handle_2::new()));
            let value = it.get_value(false);
            self.add_slow_property(key, value);
            it.advance();
        }
        // DCHECK(!object.is_null());
        self.object
    }

    #[inline(always)]
    pub unsafe fn try_add_fast_property_for_value_vector<Char: Copy>(
        &self,
        key_chars: Vector<Char>,
        get_key: impl Fn(Handle_2<InternalizedString>) -> Handle_2<InternalizedString> + Copy,
        get_value: impl Fn() -> Handle<Object> + Copy,
        out_key: Ptr<DirectHandle<InternalizedString>>,
    ) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // The fast path is only valid as long as we haven't allocated an object
        // yet.
        // DCHECK(object.is_null());
        let previous_map = self.map;
        let existing_map_found = self.try_fast_transition_to_property_key_vector(key_chars, get_key, out_key);
        // Unconditionally get the value after getting the transition result.
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(get_value());
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if self.map.is_deprecated() || !self.try_generalize_field_to_value(value) {
                // TODO(leszeks): Try to stay on the fast path if we just deprecate
                // here.
                self.m().map = previous_map;
                return false;
            }
            self.advance_to_next_property();
            return true;
        }
        self.try_add_fast_property_transition_for_value(*out_key, value)
    }

    #[inline(always)]
    pub unsafe fn try_fast_transition_to_property_key_vector<Char: Copy>(
        &self,
        key_chars: Vector<Char>,
        get_key: impl Fn(Handle_2<InternalizedString>) -> Handle_2<InternalizedString> + Copy,
        out_key: Ptr<DirectHandle<InternalizedString>>,
    ) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        let mut expected_key = Handle_2::<InternalizedString>::new();
        let mut target_map = <DirectHandle<Map>>::new();
        let descriptor_index = InternalIndex::new(self.current_property_index as usize);
        if self.is_on_expected_final_map_fast_path() {
            expected_key = handle::<_, Handle_2<InternalizedString>>(
                cast::<InternalizedString, Name, _, Tagged<InternalizedString>>(
                    self.expected_final_map.instance_descriptors().get_key(descriptor_index),
                ),
                self.isolate,
            );
            target_map = self.expected_final_map;
        } else if !key_chars.data().is_null() {
            // The byte-compare transition fast path is only valid when `key_chars`
            // faithfully represent the decoded key. Callers that cannot provide valid
            // chars (the JSON parser passes an empty vector for escaped keys, whose raw
            // source bytes differ from the decoded key) fall through to the
            // decode-then-FindTransitionToField path below.
            let transitions = TransitionsAccessor::new(self.isolate, self.map.deref(), false);
            let expected_transition = transitions.expected_transition(key_chars);
            if !expected_transition.first.base.is_null() {
                // Directly read out the target while reading out the key, otherwise it
                // might die if `get_key` can allocate.
                target_map = <DirectHandle<Map>>::from_handle(expected_transition.second);
                *out_key.m() =
                    DirectHandle::from_handle(cast::<InternalizedString, String, _, Handle_2<InternalizedString>>(
                        expected_transition.first,
                    ));
                // We were successful and we are done.
                // DCHECK_EQ(target_map->instance_descriptors() ->get_details(descriptor_index) .location(),
                //     PropertyLocation::kField);
                self.m().map = target_map;
                return true;
            }
        }
        *out_key.m() = <DirectHandle<InternalizedString>>::from_handle(get_key(expected_key));
        let key = <DirectHandle<String>>::from_direct_handle_internalized_string(*out_key);
        if key.is_identical_to(expected_key) {
            // We were successful and we are done.
            // DCHECK_EQ(target_map->instance_descriptors() ->get_details(descriptor_index) .location(),
            //     PropertyLocation::kField);
            self.m().map = target_map;
            return true;
        }
        if self.is_on_expected_final_map_fast_path() {
            // We were on the expected map fast path, but this missed that fast
            // path, so rewind the optimistic setting of the current map and disable
            // this fast path.
            self.rewind_expected_final_map_fast_path_to_before_current();
            self.m().property_count_in_expected_final_map = 0;
        }
        let maybe_target =
            Ptr::to(&mut TransitionsAccessor::new(self.isolate, self.map.deref(), false)).find_transition_to_field(key);
        if !maybe_target.to_handle_direct_handle(target_map.p()) {
            return false;
        }
        self.m().map = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn build_from_iterator_object_boilerplate_description_iterator(
        &self,
        it: Ptr<ObjectBoilerplateDescriptionIterator>,
        maybe_elements: MaybeDirectHandle<FixedArrayBase>,
    ) -> Handle_2<JSObject> {
        self.m().may_have_duplicate_keys = ObjectBoilerplateDescriptionIterator::MAY_HAVE_DUPLICATE_KEYS;
        while !it.done() {
            if !self.try_add_fast_property_for_value(
                DirectHandle::from_handle(it.get_key()),
                DirectHandle::from_handle(it.get_value(true)),
            ) {
                break;
            }
            it.advance();
        }
        let mut elements = <DirectHandle<FixedArrayBase>>::new();
        if !maybe_elements.to_handle(elements.p()) {
            elements =
                <DirectHandle<FixedArrayBase>>::from_handle_fixed_array(self.isolate.factory().empty_fixed_array());
        }
        let mut value_it = it.revisit_values();
        self.create_and_initialise_object_revisit_value_iterator(value_it.p(), elements);
        if !it.done() {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = <DirectHandle<InternalizedString>>::from_handle(it.get_key());
            let value = Handle::<Object>::with_object_object(value_it.get_next(), self.isolate);
            self.add_slow_property(key, value);
            it.advance();
        }
        // Slow path: define remaining named properties.
        while !it.done() {
            let key = <DirectHandle<InternalizedString>>::from_handle(it.get_key());
            let value = it.get_value(false);
            self.add_slow_property(key, value);
            it.advance();
        }
        // DCHECK(!object.is_null());
        self.object
    }

    #[inline(always)]
    pub unsafe fn try_add_fast_property_for_value(
        &self,
        key: DirectHandle<InternalizedString>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        if self.map.is_deprecated() {
            // Normally previous try_add_fast_property_for_value wouldn't allow a deprecated
            // map to reach here. However, we could get a deprecated map here if the
            // property iterator's GetKey/GetValue calls deprecated the map (e.g.
            // through recursive object literal building).
            let new_map = Map::update(self.isolate, self.map);
            // The migration target could be a dictionary map -- we can't rewind to a
            // previous map here like we do in the GetValueFunction version of this
            // function, or like in try_add_fast_property_transition_for_value, so we just
            // have to bail out and force create_and_initialise_object deal with it.
            if new_map.is_dictionary_map() {
                return false;
            }
            self.m().map = new_map;
            self.recalculate_extra_heap_numbers_needed();
        }
        rt::dcheck!(self.object.base.is_null());
        let previous_map = self.map;
        let existing_map_found = self.try_fast_transition_to_property_key(key);
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if self.map.is_deprecated() || !self.try_generalize_field_to_value(value) {
                // TODO(leszeks): Try to stay on the fast path if we just deprecate
                // here.
                self.m().map = previous_map;
                return false;
            }
            self.advance_to_next_property();
            return true;
        }
        self.try_add_fast_property_transition_for_value(key, value)
    }

    #[inline(always)]
    pub unsafe fn create_and_initialise_object_revisit_value_iterator(
        &self,
        value_it: Ptr<RevisitValueIterator>,
        elements: DirectHandle<FixedArrayBase>,
    ) {
        let mut needs_migration = false;
        if self.map.is_deprecated() {
            // We could get a deprecated map here if a GetKey/GetValue deprecated the
            // existing map. We ideally don't want to create deprecated objects and
            // then migrate them, so update the map first.
            let new_map = Map::update(self.isolate, self.map);
            if self.current_property_index > 0 && new_map.is_dictionary_map() {
                // In edge cases, the migration target might be a dictionary map. We can't
                // switch to a dictionary map when current_property_index > 0, because
                // we'll have already iterated over some keys and we don't persist them
                // anywhere but the map's descriptor array, so we have to use the
                // deprecated map after all and migrate the object once we're done
                // initializing it.
                //
                // TODO(leszeks): We _could_ immediately allocate a slow JSObject and
                // populate it by walking the deprecated map's descriptor array to recover
                // the keys -- this is probably overkill for this edge case though.
                needs_migration = true;
            } else {
                self.m().map = new_map;
                self.recalculate_extra_heap_numbers_needed();
            }
        }
        // We've created a map for the first `i` property stack values (which might
        // be all of them). We need to write these properties to a newly allocated
        // object.
        // DCHECK(object.is_null());
        if self.current_property_index < self.property_count_in_expected_final_map {
            // If we were on the expected map fast path all the way, but never reached
            // the expected final map itself, then finalize the map by rewinding to
            // the one whose property is the actual current property index.
            //
            // TODO(leszeks): Do we actually want to use the final map fast path when
            // we know that the current map _can't_ reach the final map? Will we even
            // hit this case given that we check for matching instance size?
            self.rewind_expected_final_map_fast_path_to_before_current();
        }
        if self.map.is_dictionary_map() {
            // It's only safe to emit a dictionary map when we've not set up any
            // properties, as the caller assumes it can set up the first N properties
            // as fast data properties.
            // DCHECK_EQ(current_property_index, 0);
            let object = self.isolate.factory().new_slow_js_object_from_map_with_capacity(
                self.map,
                self.expected_property_count,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            object.set_elements(elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            self.m().object = object;
            return;
        }
        // The map should have as many own descriptors as the number of properties
        // we've created so far...
        // DCHECK_EQ(current_property_index, map->number_of_own_descriptors());
        // ... and all of those properties should be in-object data properties.
        // DCHECK_EQ(current_property_index, map->get_in_object_properties() - map->unused_in_object_properties());
        // Create a folded mutable HeapNumber allocation area before allocating the
        // object -- this ensures that there is no allocation between the object
        // allocation and its initial fields being initialised, where the verifier
        // would see invalid double field state.
        let mut hn_allocation = FoldedMutableHeapNumberAllocation::new(self.isolate, self.extra_heap_numbers_needed);
        // Allocate the object then immediately start a no_gc scope -- again, this
        // is so the verifier doesn't see invalid double field state.
        let object = self.isolate.factory().new_js_object_from_map(
            self.map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper,
        );
        {
            let no_gc = DisallowGarbageCollection::new();
            let raw_object = object.deref();
            raw_object.set_elements(elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            let descriptors = raw_object.map().instance_descriptors();
            rt::scoped!(
                FoldedMutableHeapNumberAllocator,
                hn_allocator = FoldedMutableHeapNumberAllocator::new(self.isolate, hn_allocation.p(), no_gc)
            );
            // Initialize the in-object properties up to the last added property.
            let mut current_property_offset = raw_object.get_in_object_property_offset(0);
            let mut i: i32 = 0;
            while i < self.current_property_index {
                let descriptor_index = InternalIndex::new(i as usize);
                let value = value_it.get_next();
                // See comment in register_field_needs_fresh_heap_number, we need to allocate
                // HeapNumbers for double representation fields when we can't make
                // existing HeapNumbers mutable, or when we only have a Smi value.
                if !matches!(self.heap_number_mode, HeapNumberMode::HeapNumbersGuaranteedUniquelyOwned)
                    || is_smi_object(value)
                {
                    let details = descriptors.get_details(descriptor_index);
                    if details.representation().is_double() {
                        if is_number(value) {
                            value.assign(
                                hn_allocator
                                    .allocate(Float64::from_maybe_nan(Object::number_value_object(value)))
                                    .base
                                    .base,
                            );
                        } else {
                            // DCHECK(is_uninitialized_hole(value));
                            value.assign(hn_allocator.allocate_uninitialized().base.base);
                        }
                    }
                }
                // DCHECK(FieldIndex::for_property_index(object->map(), i).is_inobject());
                // DCHECK_EQ(current_property_offset, FieldIndex::for_property_index(object->map(), i).offset());
                // DCHECK_EQ(current_property_offset, object->map()->get_in_object_property_offset(i));
                let index = FieldIndex::for_in_object_offset(current_property_offset, FieldIndexEncoding::Tagged);
                // Object is the most recent young allocation, so no write barrier
                // required.
                raw_object.raw_fast_inobject_property_at_put(index, value, WriteBarrierMode::SKIP_WRITE_BARRIER);
                current_property_offset = current_property_offset.wrapping_add(TAGGED_SIZE);
                i += 1;
            }
            // DCHECK_EQ(current_property_offset, object->map()->get_in_object_property_offset(current_property_index));
        }
        if needs_migration {
            JSObject::migrate_to_map(
                self.isolate,
                DirectHandle::from_handle(object),
                Map::update(self.isolate, self.map),
                0,
            );
        }
        self.m().object = object;
    }

    #[inline(always)]
    pub unsafe fn create_and_initialise_object_named_property_value_iterator(
        &self,
        value_it: Ptr<NamedPropertyValueIterator>,
        elements: DirectHandle<FixedArrayBase>,
    ) {
        let mut needs_migration = false;
        if self.map.is_deprecated() {
            // We could get a deprecated map here if a GetKey/GetValue deprecated the
            // existing map. We ideally don't want to create deprecated objects and
            // then migrate them, so update the map first.
            let new_map = Map::update(self.isolate, self.map);
            if self.current_property_index > 0 && new_map.is_dictionary_map() {
                // In edge cases, the migration target might be a dictionary map. We can't
                // switch to a dictionary map when current_property_index > 0, because
                // we'll have already iterated over some keys and we don't persist them
                // anywhere but the map's descriptor array, so we have to use the
                // deprecated map after all and migrate the object once we're done
                // initializing it.
                //
                // TODO(leszeks): We _could_ immediately allocate a slow JSObject and
                // populate it by walking the deprecated map's descriptor array to recover
                // the keys -- this is probably overkill for this edge case though.
                needs_migration = true;
            } else {
                self.m().map = new_map;
                self.recalculate_extra_heap_numbers_needed();
            }
        }
        // We've created a map for the first `i` property stack values (which might
        // be all of them). We need to write these properties to a newly allocated
        // object.
        // DCHECK(object.is_null());
        if self.current_property_index < self.property_count_in_expected_final_map {
            // If we were on the expected map fast path all the way, but never reached
            // the expected final map itself, then finalize the map by rewinding to
            // the one whose property is the actual current property index.
            //
            // TODO(leszeks): Do we actually want to use the final map fast path when
            // we know that the current map _can't_ reach the final map? Will we even
            // hit this case given that we check for matching instance size?
            self.rewind_expected_final_map_fast_path_to_before_current();
        }
        if self.map.is_dictionary_map() {
            // It's only safe to emit a dictionary map when we've not set up any
            // properties, as the caller assumes it can set up the first N properties
            // as fast data properties.
            // DCHECK_EQ(current_property_index, 0);
            let object = self.isolate.factory().new_slow_js_object_from_map_with_capacity(
                self.map,
                self.expected_property_count,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            object.set_elements(elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            self.m().object = object;
            return;
        }
        // The map should have as many own descriptors as the number of properties
        // we've created so far...
        // DCHECK_EQ(current_property_index, map->number_of_own_descriptors());
        // ... and all of those properties should be in-object data properties.
        // DCHECK_EQ(current_property_index, map->get_in_object_properties() - map->unused_in_object_properties());
        // Create a folded mutable HeapNumber allocation area before allocating the
        // object -- this ensures that there is no allocation between the object
        // allocation and its initial fields being initialised, where the verifier
        // would see invalid double field state.
        let mut hn_allocation = FoldedMutableHeapNumberAllocation::new(self.isolate, self.extra_heap_numbers_needed);
        // Allocate the object then immediately start a no_gc scope -- again, this
        // is so the verifier doesn't see invalid double field state.
        let object = self.isolate.factory().new_js_object_from_map(
            self.map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(<DirectHandle<AllocationSite>>::null()),
            NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper,
        );
        {
            let no_gc = DisallowGarbageCollection::new();
            let raw_object = object.deref();
            raw_object.set_elements(elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            let descriptors = raw_object.map().instance_descriptors();
            rt::scoped!(
                FoldedMutableHeapNumberAllocator,
                hn_allocator = FoldedMutableHeapNumberAllocator::new(self.isolate, hn_allocation.p(), no_gc)
            );
            // Initialize the in-object properties up to the last added property.
            let mut current_property_offset = raw_object.get_in_object_property_offset(0);
            let mut i: i32 = 0;
            while i < self.current_property_index {
                let descriptor_index = InternalIndex::new(i as usize);
                let value = value_it.get_next();
                // See comment in register_field_needs_fresh_heap_number, we need to allocate
                // HeapNumbers for double representation fields when we can't make
                // existing HeapNumbers mutable, or when we only have a Smi value.
                if !matches!(self.heap_number_mode, HeapNumberMode::HeapNumbersGuaranteedUniquelyOwned)
                    || is_smi_object(value)
                {
                    let details = descriptors.get_details(descriptor_index);
                    if details.representation().is_double() {
                        if is_number(value) {
                            value.assign(
                                hn_allocator
                                    .allocate(Float64::from_maybe_nan(Object::number_value_object(value)))
                                    .base
                                    .base,
                            );
                        } else {
                            // DCHECK(is_uninitialized_hole(value));
                            value.assign(hn_allocator.allocate_uninitialized().base.base);
                        }
                    }
                }
                // DCHECK(FieldIndex::for_property_index(object->map(), i).is_inobject());
                // DCHECK_EQ(current_property_offset, FieldIndex::for_property_index(object->map(), i).offset());
                // DCHECK_EQ(current_property_offset, object->map()->get_in_object_property_offset(i));
                let index = FieldIndex::for_in_object_offset(current_property_offset, FieldIndexEncoding::Tagged);
                // Object is the most recent young allocation, so no write barrier
                // required.
                raw_object.raw_fast_inobject_property_at_put(index, value, WriteBarrierMode::SKIP_WRITE_BARRIER);
                current_property_offset = current_property_offset.wrapping_add(TAGGED_SIZE);
                i += 1;
            }
            // DCHECK_EQ(current_property_offset, object->map()->get_in_object_property_offset(current_property_index));
        }
        if needs_migration {
            JSObject::migrate_to_map(
                self.isolate,
                DirectHandle::from_handle(object),
                Map::update(self.isolate, self.map),
                0,
            );
        }
        self.m().object = object;
    }

    #[inline(always)]
    pub unsafe fn try_fast_transition_to_property_key(&self, key: DirectHandle<InternalizedString>) -> bool {
        let mut expected_key = <Tagged<InternalizedString>>::new();
        let mut target_map = <DirectHandle<Map>>::new();
        let descriptor_index = InternalIndex::new(self.current_property_index as usize);
        if self.is_on_expected_final_map_fast_path() {
            expected_key = cast::<InternalizedString, Name, _, Tagged<InternalizedString>>(
                self.expected_final_map.instance_descriptors().get_key(descriptor_index),
            );
            target_map = self.expected_final_map;
        }
        if !expected_key.base.is_null() && String::equals(&key, Tagged::from_tagged(expected_key)) {
            // DCHECK_EQ(target_map->instance_descriptors() ->get_details(descriptor_index) .location(),
            //     PropertyLocation::kField);
            self.m().map = target_map;
            return true;
        }
        if self.is_on_expected_final_map_fast_path() {
            self.rewind_expected_final_map_fast_path_to_before_current();
            self.m().property_count_in_expected_final_map = 0;
        }
        let maybe_target = Ptr::to(&mut TransitionsAccessor::new(self.isolate, self.map.deref(), false))
            .find_transition_to_field(DirectHandle::from_direct_handle_internalized_string(key));
        if !maybe_target.to_handle_direct_handle(target_map.p()) {
            return false;
        }
        self.m().map = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn try_add_fast_property_transition_for_value(
        &self,
        key: DirectHandle<InternalizedString>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> bool {
        if self.may_have_duplicate_keys {
            let descriptors = self.map.instance_descriptors();
            let descriptor_number =
                descriptors.search_with_cache(self.isolate, Tagged::from_tagged(key.deref()), self.map.deref());
            if descriptor_number.is_found() {
                return false;
            }
            // DCHECK(map->instance_descriptors() ->search_with_cache(isolate, *key, *map) .is_not_found());
        }
        if !TransitionsAccessor::can_have_more_transitions(self.isolate, self.map) {
            return false;
        }
        let representation = Object::optimal_representation(value.deref_object());
        let type_ = Object::optimal_type(value.deref_object(), self.isolate, representation);
        let maybe_map = Map::copy_with_field(
            self.isolate,
            self.map,
            DirectHandle::from_direct_handle_internalized_string(key),
            type_,
            NONE,
            PropertyConstness::Const,
            representation,
            TransitionFlag::INSERT_TRANSITION,
        );
        let mut next_map = <DirectHandle<Map>>::new();
        if !maybe_map.to_handle_direct_handle(next_map.p()) {
            return false;
        }
        if next_map.is_dictionary_map() {
            return false;
        }
        if next_map.is_deprecated() {
            next_map = Map::update(self.isolate, next_map);
            // If the migration target is a dictionary map, bail out so that we still
            // have a fast map (otherwise we'd lose its keys, since we don't persist
            // them anywhere else).
            if next_map.is_dictionary_map() {
                return false;
            }
            self.m().map = next_map;
            self.recalculate_extra_heap_numbers_needed();
        } else {
            self.m().map = next_map;
        }
        if representation.is_double() {
            self.register_field_needs_fresh_heap_number_with_value(value);
        }
        self.advance_to_next_property();
        true
    }

    #[inline(always)]
    pub unsafe fn try_generalize_field_to_value(&self, value: DirectHandle<Object, Handle<Object>>) -> bool {
        // DCHECK_LT(current_property_index, map->number_of_own_descriptors());
        let descriptor_index = InternalIndex::new(self.current_property_index as usize);
        let current_details = self.map.instance_descriptors().get_details(descriptor_index);
        let expected_representation = current_details.representation();
        rt::dcheck!(matches!(current_details.kind(), PropertyKind::Data));
        rt::dcheck!(matches!(current_details.location(), PropertyLocation::Field));
        if !Object::fits_representation(value.deref_object(), expected_representation, true) {
            if is_uninitialized_hole_object(value.deref_object()) {
                if expected_representation.is_double() {
                    // Value is uninitialized, so we'll unconditionally need a new box for
                    // double fields.
                    self.register_field_needs_fresh_heap_number();
                }
                return true;
            }
            let mut representation = Object::optimal_representation(value.deref_object());
            representation = representation.generalize(expected_representation);
            if !expected_representation.can_be_in_place_changed_to(representation) {
                // Reconfigure the map for the value, deprecating if necessary. This
                // will only happen for double representation fields.
                if self.is_on_expected_final_map_fast_path() {
                    // If we're on the fast path, we will have advanced the current map
                    // all the way to the final expected map. Make sure to rewind to the
                    // "real" current map if this happened.
                    //
                    // An alternative would be to deprecate the expected final map,
                    // migrate it to the new representation, and stay on the fast path.
                    // However, this would mean allocating all-new maps (with the new
                    // representation) all the way between the current map and the new
                    // expected final map; if we later fall off the fast path anyway, then
                    // all those newly allocated maps will end up unused.
                    self.rewind_expected_final_map_fast_path_to_include_current();
                    self.m().property_count_in_expected_final_map = 0;
                }
                rt::local!(mu = MapUpdater::construct(self.isolate, self.map));
                let new_map = mu.reconfigure_to_data_field(
                    descriptor_index,
                    current_details.attributes(),
                    current_details.constness(),
                    representation,
                    FieldType::any_with_isolate(self.isolate),
                );
                // We only want to stay on the fast path if we got a fast map.
                if new_map.is_dictionary_map() {
                    return false;
                }
                self.m().map = <DirectHandle<Map>>::from_handle(new_map);
                if representation.is_double() {
                    self.register_field_needs_fresh_heap_number_with_value(value);
                }
            } else {
                // Do the in-place reconfiguration.
                rt::dcheck!(!representation.is_double() || expected_representation.is_double());
                let value_type = Object::optimal_type(value.deref_object(), self.isolate, representation);
                MapUpdater::generalize_field_isolate(
                    self.isolate,
                    self.map,
                    descriptor_index,
                    current_details.constness(),
                    representation,
                    value_type,
                );
            }
        } else if expected_representation.is_heap_object()
            && !FieldType::now_contains(self.map.instance_descriptors().get_field_type(descriptor_index), value)
        {
            let value_type = Object::optimal_type(value.deref_object(), self.isolate, expected_representation);
            MapUpdater::generalize_field_isolate(
                self.isolate,
                self.map,
                descriptor_index,
                current_details.constness(),
                expected_representation,
                value_type,
            );
        } else if expected_representation.is_double() {
            self.register_field_needs_fresh_heap_number_with_value(value);
        }
        // DCHECK(FieldType::now_contains(map->instance_descriptors()->get_field_type(descriptor_index), value));
        true
    }

    #[inline(always)]
    // DCHECK_IMPLIES(property_count_in_expected_final_map > 0, !expected_final_map.is_null());
    pub unsafe fn is_on_expected_final_map_fast_path(&self) -> bool {
        self.current_property_index < self.property_count_in_expected_final_map
    }

    #[inline(always)]
    pub unsafe fn register_field_needs_fresh_heap_number(&self) {
        self.m().extra_heap_numbers_needed = self.extra_heap_numbers_needed.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn register_field_needs_fresh_heap_number_with_value(
        &self,
        value: DirectHandle<Object, Handle<Object>>,
    ) {
        // We need to allocate a new HeapNumber for double representation fields if
        // the HeapNumber values is not guaranteed to be uniquely owned by this
        // object (and therefore can't be made mutable), or if the value is a Smi
        // and there is no HeapNumber box for this value yet at all.
        if matches!(self.heap_number_mode, HeapNumberMode::HeapNumbersGuaranteedUniquelyOwned)
            && !is_smi_object(value.deref_object())
        {
            rt::dcheck!(is_heap_number(value.deref_object()));
            return;
        }
        self.m().extra_heap_numbers_needed = self.extra_heap_numbers_needed.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn recalculate_extra_heap_numbers_needed(&self) {
        self.m().extra_heap_numbers_needed = 0;
        let map_descriptors = self.map.instance_descriptors();
        let mut i: i32 = 0;
        while i < self.current_property_index {
            if map_descriptors.get_details(InternalIndex::new(i as usize)).representation().is_double() {
                self.register_field_needs_fresh_heap_number();
            }
            i += 1;
        }
    }

    #[inline(always)]
    pub unsafe fn advance_to_next_property(&self) {
        // DCHECK(!map->is_deprecated());
        self.m().current_property_index = self.current_property_index.wrapping_add(1);
    }

    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        elements_kind: ElementsKind,
        expected_named_properties: i32,
        expected_final_map: DirectHandle<Map>,
        heap_number_mode: HeapNumberMode,
    ) {
        self.m().isolate = isolate;
        self.m().elements_kind = elements_kind;
        self.m().expected_property_count = expected_named_properties;
        self.m().heap_number_mode = heap_number_mode;
        self.m().may_have_duplicate_keys = true;
        self.m().map = <DirectHandle<Map>>::new();
        self.m().current_property_index = 0;
        self.m().extra_heap_numbers_needed = 0;
        self.m().object = Handle_2::<JSObject>::new();
        self.m().expected_final_map = expected_final_map;
        self.m().property_count_in_expected_final_map = 0;
        if !self.try_initialize_map_from_expected_final_map() {
            self.initialize_map_from_zero();
        }
    }

    pub unsafe fn add_slow_property(&self, key: DirectHandle<InternalizedString>, value: Handle<Object>) {
        rt::dcheck!(!self.object.base.is_null());
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                self.isolate,
                DirectHandle::from_handle_js_object(self.object),
                DirectHandle::from_direct_handle_internalized_string(key),
                DirectHandle::from_handle_js_object(self.object),
                LookupIteratorConfiguration::OWN
            )
        );
        JSObject::define_own_property_ignore_attributes_object_handle(
            it,
            value,
            NONE,
            AccessorInfoHandling::DONT_FORCE_FIELD,
            EnforceDefineSemantics::Set,
        )
        .check();
    }

    pub unsafe fn try_initialize_map_from_expected_final_map(&self) -> bool {
        if self.expected_final_map.is_null() {
            return false;
        }
        if self.expected_final_map.elements_kind() != self.elements_kind {
            return false;
        }
        let property_count_in_expected_final_map = self.expected_final_map.number_of_own_descriptors();
        if property_count_in_expected_final_map < self.expected_property_count {
            return false;
        }
        self.m().map = self.expected_final_map;
        self.m().property_count_in_expected_final_map = property_count_in_expected_final_map;
        true
    }

    pub unsafe fn initialize_map_from_zero(&self) {
        // Must be called before any properties are registered.
        rt::dcheck!(self.current_property_index == 0);
        self.m().map = <DirectHandle<Map>>::from_handle(self.isolate.factory().object_literal_map_from_cache(
            DirectHandle::from_handle(self.isolate.native_context()),
            self.expected_property_count,
        ));
        if matches!(self.elements_kind, ElementsKind::DICTIONARY_ELEMENTS) {
            self.m().map =
                <DirectHandle<Map>>::from_handle(Map::as_elements_kind(self.isolate, self.map, self.elements_kind));
            // DCHECK_EQ(map->elements_kind(), elements_kind);
        }
    }

    pub unsafe fn rewind_expected_final_map_fast_path_to_before_current(&self) {
        rt::dcheck!(self.property_count_in_expected_final_map > 0);
        if self.current_property_index == 0 {
            self.initialize_map_from_zero();
            // DCHECK_EQ(0, map->number_of_own_descriptors());
        }
        if self.current_property_index == 0 {
            return;
        }
        // DCHECK_EQ(*map, *expected_final_map);
        self.m().map = <DirectHandle<Map>>::from_handle(handle::<_, Handle_2<Map>>(
            self.map.find_field_owner(InternalIndex::new(self.current_property_index.wrapping_sub(1) as usize)),
            self.isolate,
        ));
    }

    pub unsafe fn rewind_expected_final_map_fast_path_to_include_current(&self) {
        // DCHECK_EQ(*map, *expected_final_map);
        self.m().map = <DirectHandle<Map>>::from_handle(handle::<_, Handle_2<Map>>(
            self.expected_final_map.find_field_owner(InternalIndex::new(self.current_property_index as usize)),
            self.isolate,
        ));
    }
}
