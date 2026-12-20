// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-data-object-builder-inl.h, src/objects/js-data-object-builder.cc, src/objects/js-data-object-builder.h

use crate::lib::optional::optional;
use crate::lib::utility::exchange_2;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::base::vector::ConstVector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationAlignment, AllocationType, NewJSObjectType, TAGGED_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::json::json_parser::{
    JsonParser, MAY_HAVE_DUPLICATE_KEYS, MakeString, NamedPropertyIterator, NamedPropertyValueIterator,
};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::cast;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::{FieldIndex, FieldIndexEncoding};
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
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
use crate::src::objects::property_details::{NONE, PropertyConstness, Representation};
use crate::src::objects::string::{CompareCharsEqual, InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_literals::{ObjectBoilerplateDescriptionIterator, RevisitValueIterator};
use crate::src::utils::boxed_float::Float64;
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_heap_number, src::objects::property_details::PropertyKind,
    src::objects::property_details::PropertyLocation,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataObjectBuilder {
    pub isolate: *mut Isolate,
    pub elements_kind: ElementsKind,
    pub expected_property_count: i32,
    pub heap_number_mode: HeapNumberMode,
    pub may_have_duplicate_keys: bool,
    pub map: DirectHandle<Map>,
    pub current_property_index: i32,
    pub extra_heap_numbers_needed: u32,
    pub object: Handle<JSObject>,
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

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FoldedMutableHeapNumberAllocation {
    pub raw_bytes: Handle<ByteArray>,
}

impl FoldedMutableHeapNumberAllocation {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, count: u32) -> Self {
        let mut this = Self { raw_bytes: Handle::new() };
        if count == 0 {
            return this;
        }
        let size = count.wrapping_mul(size_of::<HeapNumber>() as u32);
        this.raw_bytes = FactoryBase::<Factory>::new_byte_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            size,
            AllocationType::Young,
            AllocationAlignment::TaggedAligned,
        );
        this
    }

    #[inline]
    pub unsafe fn raw_bytes(self) -> Handle<ByteArray> { self.raw_bytes }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FoldedMutableHeapNumberAllocator {
    pub isolate: *mut Isolate,
    pub roots: ReadOnlyRoots,
    pub raw_bytes: Handle<ByteArray>,
    pub mutable_double_address: usize,
}

impl FoldedMutableHeapNumberAllocator {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        allocation: *mut FoldedMutableHeapNumberAllocation,
        no_gc: DisallowGarbageCollection,
    ) -> Self {
        let mut this = Self {
            isolate,
            roots: ReadOnlyRoots::from_isolate(isolate),
            raw_bytes: Handle::new(),
            mutable_double_address: 0,
        };
        if (*allocation).raw_bytes().base.is_null() {
            return this;
        }
        this.raw_bytes = (*allocation).raw_bytes();
        this.mutable_double_address = <PrimitiveArrayBase<ByteArray, u8>>::begin(
            (*allocation).raw_bytes().arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>,
        ) as usize;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // Make all mutable HeapNumbers alive.
        if (*this).mutable_double_address == 0 {
            rt::dcheck!((*this).raw_bytes.base.is_null());
            return;
        }
        // We should have calculated the exact correct number of mutable heap
        // numbers for the double fields we've seen, however nested value
        // allocations could have transitioned those double field to tagged.
        let raw_bytes_end =
            PrimitiveArrayBase::end((*this).raw_bytes.arrow().arrow() as *mut PrimitiveArrayBase<ByteArray, u8>)
                as usize;
        if (*this).mutable_double_address < raw_bytes_end {
            Heap::create_filler_object_at(
                Isolate::heap_mut((*this).isolate),
                (*this).mutable_double_address,
                checked_cast_i32_usize(raw_bytes_end.wrapping_sub((*this).mutable_double_address)),
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            // DCHECK_EQ(mutable_double_address, raw_bytes_end);
        }
        // Before setting the length of mutable_double_buffer back to zero, we
        // must ensure that the sweeper is not running or has already swept the
        // object's page. Otherwise the GC can add the contents of
        // mutable_double_buffer to the free list.
        Heap::ensure_sweeping_completed_for_object(Isolate::heap_mut((*this).isolate), (*this).raw_bytes.deref().base);
        FixedArrayBase::set_length((*this).raw_bytes.arrow().arrow() as *mut FixedArrayBase, 0);
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, value: Float64) -> Tagged<HeapNumber> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_raw(&raw mut witness, this);
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::construct_float64(p, &raw const witness, value);
        Tagged::from_ptr(p)
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self) -> Tagged<UninitializedHeapNumber> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_raw(&raw mut witness, this);
        let p = HeapObject::operator_new(size_of::<UninitializedHeapNumber>(), &raw const witness)
            as *mut UninitializedHeapNumber;
        UninitializedHeapNumber::construct(p, &raw const witness);
        Tagged::from_ptr(p)
    }

    #[inline]
    pub unsafe fn allocate_raw(ret: *mut AllocationWitness, this: *mut Self) {
        // DCHECK_GE(mutable_double_address, reinterpret_cast<Address>(raw_bytes->begin()));
        let obj = HeapObject::from_address((*this).mutable_double_address);
        (*this).mutable_double_address = (*this).mutable_double_address.wrapping_add(size_of::<HeapNumber>());
        // DCHECK_LE(mutable_double_address, reinterpret_cast<Address>(raw_bytes->end()));
        *ret = AllocationWitness::with_write_barrier_mode(obj, (*this).roots, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

impl rt::Destroy for FoldedMutableHeapNumberAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FoldedMutableHeapNumberAllocator) { FoldedMutableHeapNumberAllocator::destroy(this) }
}

impl JSDataObjectBuilder {
    /// Builds and returns an object whose properties are based on a property
    /// iterator.
    #[inline(always)]
    pub unsafe fn build_from_iterator<T: Copy>(
        this: *mut Self,
        it: *mut NamedPropertyIterator<T>,
        maybe_elements: MaybeDirectHandle<FixedArrayBase>,
    ) -> Handle<JSObject>
    where
        *const u8: CompareCharsEqual<T>,
        *const u16: CompareCharsEqual<T>,
        JsonParser<T>: MakeString,
    {
        (*this).may_have_duplicate_keys = MAY_HAVE_DUPLICATE_KEYS;
        let mut failed_property_add_key = DirectHandle::<InternalizedString>::new();
        while !NamedPropertyIterator::done(it) {
            let mut property_key = DirectHandle::<InternalizedString>::new();
            if !Self::try_add_fast_property_for_value_vector(
                this,
                NamedPropertyIterator::get_key_chars(it),
                move |expected_key: Handle<InternalizedString>| {
                    NamedPropertyIterator::<T>::get_key(it, Handle::from_handle(expected_key))
                },
                move || NamedPropertyIterator::get_value(it, true),
                &raw mut property_key,
            ) {
                failed_property_add_key = property_key;
                break;
            }
            NamedPropertyIterator::advance(it);
        }
        let mut elements = DirectHandle::<FixedArrayBase>::new();
        if !maybe_elements.to_handle(&raw mut elements) {
            elements =
                DirectHandle::<FixedArrayBase>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                ));
        }
        let mut value_it = NamedPropertyIterator::revisit_values(it);
        Self::create_and_initialise_object(this, &raw mut value_it, elements);
        if !NamedPropertyIterator::done(it) {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = exchange_2(&raw mut failed_property_add_key, DirectHandle::<InternalizedString>::new());
            // DCHECK(!key.is_null());
            let value = Handle::<Object>::with_object_object(
                NamedPropertyValueIterator::get_next(&raw mut value_it),
                (*this).isolate,
            );
            Self::add_slow_property(this, key, value);
            NamedPropertyIterator::advance(it);
        }
        // Slow path: define remaining named properties.
        while !NamedPropertyIterator::done(it) {
            // DCHECK(failed_property_add_key.is_null());
            let key = DirectHandle::from_handle(NamedPropertyIterator::<T>::get_key(it, Handle::new()));
            let value = NamedPropertyIterator::get_value(it, false);
            Self::add_slow_property(this, key, value);
            NamedPropertyIterator::advance(it);
        }
        // DCHECK(!object.is_null());
        (*this).object
    }

    #[inline(always)]
    pub unsafe fn try_add_fast_property_for_value_vector<Char: Copy>(
        this: *mut Self,
        key_chars: ConstVector<Char>,
        get_key: impl Fn(Handle<InternalizedString>) -> Handle<InternalizedString> + Copy,
        get_value: impl Fn() -> Handle<Object> + Copy,
        out_key: *mut DirectHandle<InternalizedString>,
    ) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        // The fast path is only valid as long as we haven't allocated an object
        // yet.
        // DCHECK(object.is_null());
        let previous_map = (*this).map;
        let existing_map_found = Self::try_fast_transition_to_property_key_vector(this, key_chars, get_key, out_key);
        // Unconditionally get the value after getting the transition result.
        let value = DirectHandle::<Object>::from_handle(get_value());
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if Map::is_deprecated((*this).map.arrow().arrow().arrow())
                || !Self::try_generalize_field_to_value(this, value)
            {
                // TODO(leszeks): Try to stay on the fast path if we just deprecate
                // here.
                (*this).map = previous_map;
                return false;
            }
            Self::advance_to_next_property(this);
            return true;
        }
        Self::try_add_fast_property_transition_for_value(this, *out_key, value)
    }

    #[inline(always)]
    pub unsafe fn create_and_initialise_object<T: Copy>(
        this: *mut Self,
        value_it: *mut T,
        elements: DirectHandle<FixedArrayBase>,
    ) where
        T: GetNext,
    {
        let mut needs_migration = false;
        if Map::is_deprecated((*this).map.arrow().arrow().arrow()) {
            // We could get a deprecated map here if a GetKey/GetValue deprecated the
            // existing map. We ideally don't want to create deprecated objects and
            // then migrate them, so update the map first.
            let new_map = Map::update((*this).isolate, (*this).map);
            if (*this).current_property_index > 0 && Map::is_dictionary_map(new_map.arrow().arrow().arrow()) {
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
                (*this).map = new_map;
                Self::recalculate_extra_heap_numbers_needed(this);
            }
        }
        // We've created a map for the first `i` property stack values (which might
        // be all of them). We need to write these properties to a newly allocated
        // object.
        // DCHECK(object.is_null());
        if (*this).current_property_index < (*this).property_count_in_expected_final_map {
            // If we were on the expected map fast path all the way, but never reached
            // the expected final map itself, then finalize the map by rewinding to
            // the one whose property is the actual current property index.
            //
            // TODO(leszeks): Do we actually want to use the final map fast path when
            // we know that the current map _can't_ reach the final map? Will we even
            // hit this case given that we check for matching instance size?
            Self::rewind_expected_final_map_fast_path_to_before_current(this);
        }
        if Map::is_dictionary_map((*this).map.arrow().arrow().arrow()) {
            // It's only safe to emit a dictionary map when we've not set up any
            // properties, as the caller assumes it can set up the first N properties
            // as fast data properties.
            // DCHECK_EQ(current_property_index, 0);
            let object = Factory::new_slow_js_object_from_map_with_capacity(
                Isolate::factory((*this).isolate),
                (*this).map,
                (*this).expected_property_count,
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            );
            JSObject::set_elements(object.arrow().arrow(), elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            (*this).object = object;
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
        let mut hn_allocation =
            FoldedMutableHeapNumberAllocation::new((*this).isolate, (*this).extra_heap_numbers_needed);
        // Allocate the object then immediately start a no_gc scope -- again, this
        // is so the verifier doesn't see invalid double field state.
        let object = Factory::new_js_object_from_map(
            Isolate::factory((*this).isolate),
            (*this).map,
            AllocationType::Young,
            MaybeDirectHandle::from_direct_handle(DirectHandle::<AllocationSite>::null()),
            NewJSObjectType::NoEmbedderFieldsAndNoApiWrapper,
        );
        {
            let no_gc = DisallowGarbageCollection::new();
            let raw_object = object.deref();
            JSObject::set_elements(raw_object.arrow(), elements.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            let descriptors =
                Map::instance_descriptors(HeapObject::map(raw_object.arrow() as *const HeapObject).arrow());
            rt::scoped!(
                FoldedMutableHeapNumberAllocator,
                hn_allocator = FoldedMutableHeapNumberAllocator::new((*this).isolate, &raw mut hn_allocation, no_gc)
            );
            // Initialize the in-object properties up to the last added property.
            let mut current_property_offset = JSObject::get_in_object_property_offset(raw_object.arrow(), 0);
            let mut i: i32 = 0;
            while i < (*this).current_property_index {
                let descriptor_index = InternalIndex::new(i as usize);
                let mut value = <T as GetNext>::get_next(value_it);
                // See comment in register_field_needs_fresh_heap_number, we need to allocate
                // HeapNumbers for double representation fields when we can't make
                // existing HeapNumbers mutable, or when we only have a Smi value.
                if !matches!((*this).heap_number_mode, HeapNumberMode::HeapNumbersGuaranteedUniquelyOwned)
                    || is_smi_object(value)
                {
                    let details = DescriptorArray::get_details(descriptors.arrow(), descriptor_index);
                    if details.representation().is_double() {
                        if is_number(value) {
                            TaggedObject::assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::allocate(
                                    &raw mut hn_allocator,
                                    Float64::from_maybe_nan(Object::number_value_object(value)),
                                )
                                .base
                                .base,
                            );
                        } else {
                            // DCHECK(is_uninitialized_hole(value));
                            TaggedObject::assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::allocate_uninitialized(&raw mut hn_allocator)
                                    .base
                                    .base,
                            );
                        }
                    }
                }
                // DCHECK(FieldIndex::for_property_index(object->map(), i).is_inobject());
                // DCHECK_EQ(current_property_offset, FieldIndex::for_property_index(object->map(), i).offset());
                // DCHECK_EQ(current_property_offset, object->map()->get_in_object_property_offset(i));
                let index = FieldIndex::for_in_object_offset(current_property_offset, FieldIndexEncoding::Tagged);
                // Object is the most recent young allocation, so no write barrier
                // required.
                JSObject::raw_fast_inobject_property_at_put(
                    raw_object.arrow(),
                    index,
                    value,
                    WriteBarrierMode::SKIP_WRITE_BARRIER,
                );
                current_property_offset = current_property_offset.wrapping_add(TAGGED_SIZE);
                i += 1;
            }
            // DCHECK_EQ(current_property_offset, object->map()->get_in_object_property_offset(current_property_index));
        }
        if needs_migration {
            JSObject::migrate_to_map(
                (*this).isolate,
                DirectHandle::from_handle(object),
                Map::update((*this).isolate, (*this).map),
                0,
            );
        }
        (*this).object = object;
    }

    #[inline(always)]
    pub unsafe fn try_fast_transition_to_property_key_vector<Char: Copy>(
        this: *mut Self,
        key_chars: ConstVector<Char>,
        get_key: impl Fn(Handle<InternalizedString>) -> Handle<InternalizedString> + Copy,
        out_key: *mut DirectHandle<InternalizedString>,
    ) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        let mut expected_key = Handle::<InternalizedString>::new();
        let mut target_map = DirectHandle::<Map>::new();
        let descriptor_index = InternalIndex::new((*this).current_property_index as usize);
        if Self::is_on_expected_final_map_fast_path(this) {
            expected_key = handle::<InternalizedString, Tagged<InternalizedString>>(
                cast::<InternalizedString, Name, _, Tagged<InternalizedString>>(DescriptorArray::get_key(
                    Map::instance_descriptors((*this).expected_final_map.arrow().arrow().arrow()).arrow(),
                    descriptor_index,
                )),
                (*this).isolate,
            );
            target_map = (*this).expected_final_map;
        } else if !key_chars.data().is_null() {
            // The byte-compare transition fast path is only valid when `key_chars`
            // faithfully represent the decoded key. Callers that cannot provide valid
            // chars (the JSON parser passes an empty vector for escaped keys, whose raw
            // source bytes differ from the decoded key) fall through to the
            // decode-then-FindTransitionToField path below.
            let mut transitions = TransitionsAccessor::new((*this).isolate, (*this).map.deref(), false);
            let expected_transition = TransitionsAccessor::expected_transition(&raw mut transitions, key_chars);
            if !expected_transition.first.base.is_null() {
                // Directly read out the target while reading out the key, otherwise it
                // might die if `get_key` can allocate.
                target_map = DirectHandle::from_handle(expected_transition.second);
                *out_key = DirectHandle::from_handle(
                    cast::<InternalizedString, String, _, Handle<InternalizedString>>(expected_transition.first),
                );
                // We were successful and we are done.
                // DCHECK_EQ(target_map->instance_descriptors() ->get_details(descriptor_index) .location(),
                //     PropertyLocation::kField);
                (*this).map = target_map;
                return true;
            }
        }
        *out_key = DirectHandle::from_handle(get_key(expected_key));
        let key = DirectHandle::<String>::from_direct_handle_internalized_string(*out_key);
        if key.is_identical_to(expected_key) {
            // We were successful and we are done.
            // DCHECK_EQ(target_map->instance_descriptors() ->get_details(descriptor_index) .location(),
            //     PropertyLocation::kField);
            (*this).map = target_map;
            return true;
        }
        if Self::is_on_expected_final_map_fast_path(this) {
            // We were on the expected map fast path, but this missed that fast
            // path, so rewind the optimistic setting of the current map and disable
            // this fast path.
            Self::rewind_expected_final_map_fast_path_to_before_current(this);
            (*this).property_count_in_expected_final_map = 0;
        }
        let maybe_target = TransitionsAccessor::find_transition_to_field(
            &mut TransitionsAccessor::new((*this).isolate, (*this).map.deref(), false),
            key,
        );
        if !maybe_target.to_handle_direct_handle(&raw mut target_map) {
            return false;
        }
        (*this).map = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn build_from_iterator_object_boilerplate_description_iterator(
        this: *mut Self,
        it: *mut ObjectBoilerplateDescriptionIterator,
        maybe_elements: MaybeDirectHandle<FixedArrayBase>,
    ) -> Handle<JSObject> {
        (*this).may_have_duplicate_keys = ObjectBoilerplateDescriptionIterator::MAY_HAVE_DUPLICATE_KEYS;
        while !ObjectBoilerplateDescriptionIterator::done(it) {
            if !Self::try_add_fast_property_for_value(
                this,
                DirectHandle::from_handle(ObjectBoilerplateDescriptionIterator::get_key(it)),
                DirectHandle::from_handle(ObjectBoilerplateDescriptionIterator::get_value(it, true)),
            ) {
                break;
            }
            ObjectBoilerplateDescriptionIterator::advance(it);
        }
        let mut elements = DirectHandle::<FixedArrayBase>::new();
        if !maybe_elements.to_handle(&raw mut elements) {
            elements =
                DirectHandle::<FixedArrayBase>::from_handle_fixed_array(FactoryBase::<Factory>::empty_fixed_array(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                ));
        }
        let mut value_it = ObjectBoilerplateDescriptionIterator::revisit_values(it);
        Self::create_and_initialise_object(this, &raw mut value_it, elements);
        if !ObjectBoilerplateDescriptionIterator::done(it) {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = DirectHandle::from_handle(ObjectBoilerplateDescriptionIterator::get_key(it));
            let value = Handle::<Object>::with_object_object(
                RevisitValueIterator::get_next(&raw mut value_it),
                (*this).isolate,
            );
            Self::add_slow_property(this, key, value);
            ObjectBoilerplateDescriptionIterator::advance(it);
        }
        // Slow path: define remaining named properties.
        while !ObjectBoilerplateDescriptionIterator::done(it) {
            let key = DirectHandle::from_handle(ObjectBoilerplateDescriptionIterator::get_key(it));
            let value = ObjectBoilerplateDescriptionIterator::get_value(it, false);
            Self::add_slow_property(this, key, value);
            ObjectBoilerplateDescriptionIterator::advance(it);
        }
        // DCHECK(!object.is_null());
        (*this).object
    }

    #[inline(always)]
    pub unsafe fn try_add_fast_property_for_value(
        this: *mut Self,
        key: DirectHandle<InternalizedString>,
        value: DirectHandle<Object>,
    ) -> bool {
        if Map::is_deprecated((*this).map.arrow().arrow().arrow()) {
            // Normally previous try_add_fast_property_for_value wouldn't allow a deprecated
            // map to reach here. However, we could get a deprecated map here if the
            // property iterator's GetKey/GetValue calls deprecated the map (e.g.
            // through recursive object literal building).
            let new_map = Map::update((*this).isolate, (*this).map);
            // The migration target could be a dictionary map -- we can't rewind to a
            // previous map here like we do in the GetValueFunction version of this
            // function, or like in try_add_fast_property_transition_for_value, so we just
            // have to bail out and force create_and_initialise_object deal with it.
            if Map::is_dictionary_map(new_map.arrow().arrow().arrow()) {
                return false;
            }
            (*this).map = new_map;
            Self::recalculate_extra_heap_numbers_needed(this);
        }
        rt::dcheck!((*this).object.base.is_null());
        let previous_map = (*this).map;
        let existing_map_found = Self::try_fast_transition_to_property_key(this, key);
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if Map::is_deprecated((*this).map.arrow().arrow().arrow())
                || !Self::try_generalize_field_to_value(this, value)
            {
                // TODO(leszeks): Try to stay on the fast path if we just deprecate
                // here.
                (*this).map = previous_map;
                return false;
            }
            Self::advance_to_next_property(this);
            return true;
        }
        Self::try_add_fast_property_transition_for_value(this, key, value)
    }
}

pub trait GetNext: Sized {
    unsafe fn get_next(this: *mut Self) -> TaggedObject;
}

impl JSDataObjectBuilder {
    #[inline(always)]
    pub unsafe fn try_fast_transition_to_property_key(this: *mut Self, key: DirectHandle<InternalizedString>) -> bool {
        let mut expected_key = <Tagged<InternalizedString>>::new();
        let mut target_map = DirectHandle::<Map>::new();
        let descriptor_index = InternalIndex::new((*this).current_property_index as usize);
        if Self::is_on_expected_final_map_fast_path(this) {
            expected_key = cast::<InternalizedString, Name, _, Tagged<InternalizedString>>(DescriptorArray::get_key(
                Map::instance_descriptors((*this).expected_final_map.arrow().arrow().arrow()).arrow(),
                descriptor_index,
            ));
            target_map = (*this).expected_final_map;
        }
        if !expected_key.base.is_null()
            && String::equals(key.arrow().arrow().arrow() as *const String, Tagged::from_tagged(expected_key))
        {
            // DCHECK_EQ(target_map->instance_descriptors() ->get_details(descriptor_index) .location(),
            //     PropertyLocation::kField);
            (*this).map = target_map;
            return true;
        }
        if Self::is_on_expected_final_map_fast_path(this) {
            Self::rewind_expected_final_map_fast_path_to_before_current(this);
            (*this).property_count_in_expected_final_map = 0;
        }
        let maybe_target = TransitionsAccessor::find_transition_to_field(
            &mut TransitionsAccessor::new((*this).isolate, (*this).map.deref(), false),
            DirectHandle::from_direct_handle_internalized_string(key),
        );
        if !maybe_target.to_handle_direct_handle(&raw mut target_map) {
            return false;
        }
        (*this).map = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn try_add_fast_property_transition_for_value(
        this: *mut Self,
        key: DirectHandle<InternalizedString>,
        value: DirectHandle<Object>,
    ) -> bool {
        if (*this).may_have_duplicate_keys {
            let descriptors = Map::instance_descriptors((*this).map.arrow().arrow().arrow());
            let descriptor_number = DescriptorArray::search_with_cache(
                descriptors.arrow(),
                (*this).isolate,
                Tagged::from_tagged(key.deref()),
                (*this).map.deref(),
            );
            if descriptor_number.is_found() {
                return false;
            }
            // DCHECK(map->instance_descriptors() ->search_with_cache(isolate, *key, *map) .is_not_found());
        }
        if !TransitionsAccessor::can_have_more_transitions((*this).isolate, (*this).map) {
            return false;
        }
        let representation = Object::optimal_representation(value.deref_object());
        let type_ = Object::optimal_type(value.deref_object(), (*this).isolate, representation);
        let maybe_map = Map::copy_with_field(
            (*this).isolate,
            (*this).map,
            DirectHandle::from_direct_handle_internalized_string(key),
            type_,
            NONE,
            PropertyConstness::Const,
            representation,
            TransitionFlag::INSERT_TRANSITION,
        );
        let mut next_map = DirectHandle::<Map>::new();
        if !maybe_map.to_handle_direct_handle(&raw mut next_map) {
            return false;
        }
        if Map::is_dictionary_map(next_map.arrow().arrow().arrow()) {
            return false;
        }
        if Map::is_deprecated(next_map.arrow().arrow().arrow()) {
            next_map = Map::update((*this).isolate, next_map);
            // If the migration target is a dictionary map, bail out so that we still
            // have a fast map (otherwise we'd lose its keys, since we don't persist
            // them anywhere else).
            if Map::is_dictionary_map(next_map.arrow().arrow().arrow()) {
                return false;
            }
            (*this).map = next_map;
            Self::recalculate_extra_heap_numbers_needed(this);
        } else {
            (*this).map = next_map;
        }
        if representation.is_double() {
            Self::register_field_needs_fresh_heap_number_with_value(this, value);
        }
        Self::advance_to_next_property(this);
        true
    }

    #[inline(always)]
    pub unsafe fn try_generalize_field_to_value(this: *mut Self, value: DirectHandle<Object>) -> bool {
        // DCHECK_LT(current_property_index, map->number_of_own_descriptors());
        let descriptor_index = InternalIndex::new((*this).current_property_index as usize);
        let current_details = DescriptorArray::get_details(
            Map::instance_descriptors((*this).map.arrow().arrow().arrow()).arrow(),
            descriptor_index,
        );
        let expected_representation = current_details.representation();
        rt::dcheck!(matches!(current_details.kind(), PropertyKind::Data));
        rt::dcheck!(matches!(current_details.location(), PropertyLocation::Field));
        if !Object::fits_representation(value.deref_object(), expected_representation, true) {
            if is_uninitialized_hole_object(value.deref_object()) {
                if expected_representation.is_double() {
                    // Value is uninitialized, so we'll unconditionally need a new box for
                    // double fields.
                    Self::register_field_needs_fresh_heap_number(this);
                }
                return true;
            }
            let mut representation = Object::optimal_representation(value.deref_object());
            representation = Representation::generalize(&raw mut representation, expected_representation);
            if !expected_representation.can_be_in_place_changed_to(representation) {
                // Reconfigure the map for the value, deprecating if necessary. This
                // will only happen for double representation fields.
                if Self::is_on_expected_final_map_fast_path(this) {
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
                    Self::rewind_expected_final_map_fast_path_to_include_current(this);
                    (*this).property_count_in_expected_final_map = 0;
                }
                rt::local!(mu = MapUpdater::construct((*this).isolate, (*this).map));
                let new_map = MapUpdater::reconfigure_to_data_field(
                    mu,
                    descriptor_index,
                    current_details.attributes(),
                    current_details.constness(),
                    representation,
                    FieldType::any_with_isolate((*this).isolate),
                );
                // We only want to stay on the fast path if we got a fast map.
                if Map::is_dictionary_map(new_map.arrow().arrow()) {
                    return false;
                }
                (*this).map = DirectHandle::from_handle(new_map);
                if representation.is_double() {
                    Self::register_field_needs_fresh_heap_number_with_value(this, value);
                }
            } else {
                // Do the in-place reconfiguration.
                rt::dcheck!(!representation.is_double() || expected_representation.is_double());
                let value_type = Object::optimal_type(value.deref_object(), (*this).isolate, representation);
                MapUpdater::generalize_field_isolate(
                    (*this).isolate,
                    (*this).map,
                    descriptor_index,
                    current_details.constness(),
                    representation,
                    value_type,
                );
            }
        } else if expected_representation.is_heap_object()
            && !FieldType::now_contains(
                DescriptorArray::get_field_type(
                    Map::instance_descriptors((*this).map.arrow().arrow().arrow()).arrow(),
                    descriptor_index,
                ),
                value,
            )
        {
            let value_type = Object::optimal_type(value.deref_object(), (*this).isolate, expected_representation);
            MapUpdater::generalize_field_isolate(
                (*this).isolate,
                (*this).map,
                descriptor_index,
                current_details.constness(),
                expected_representation,
                value_type,
            );
        } else if expected_representation.is_double() {
            Self::register_field_needs_fresh_heap_number_with_value(this, value);
        }
        // DCHECK(FieldType::now_contains(map->instance_descriptors()->get_field_type(descriptor_index), value));
        true
    }

    #[inline(always)]
    // DCHECK_IMPLIES(property_count_in_expected_final_map > 0, !expected_final_map.is_null());
    pub unsafe fn is_on_expected_final_map_fast_path(this: *const Self) -> bool {
        (*this).current_property_index < (*this).property_count_in_expected_final_map
    }

    #[inline(always)]
    pub unsafe fn register_field_needs_fresh_heap_number(this: *mut Self) {
        (*this).extra_heap_numbers_needed = (*this).extra_heap_numbers_needed.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn register_field_needs_fresh_heap_number_with_value(this: *mut Self, value: DirectHandle<Object>) {
        // We need to allocate a new HeapNumber for double representation fields if
        // the HeapNumber values is not guaranteed to be uniquely owned by this
        // object (and therefore can't be made mutable), or if the value is a Smi
        // and there is no HeapNumber box for this value yet at all.
        if matches!((*this).heap_number_mode, HeapNumberMode::HeapNumbersGuaranteedUniquelyOwned)
            && !is_smi_object(value.deref_object())
        {
            rt::dcheck!(is_heap_number(value.deref_object()));
            return;
        }
        (*this).extra_heap_numbers_needed = (*this).extra_heap_numbers_needed.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn recalculate_extra_heap_numbers_needed(this: *mut Self) {
        (*this).extra_heap_numbers_needed = 0;
        let map_descriptors = Map::instance_descriptors((*this).map.arrow().arrow().arrow());
        let mut i: i32 = 0;
        while i < (*this).current_property_index {
            if DescriptorArray::get_details(map_descriptors.arrow(), InternalIndex::new(i as usize))
                .representation()
                .is_double()
            {
                Self::register_field_needs_fresh_heap_number(this);
            }
            i += 1;
        }
    }

    #[inline(always)]
    pub unsafe fn advance_to_next_property(this: *mut Self) {
        // DCHECK(!map->is_deprecated());
        (*this).current_property_index = (*this).current_property_index.wrapping_add(1);
    }

    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        elements_kind: ElementsKind,
        expected_named_properties: i32,
        expected_final_map: DirectHandle<Map>,
        heap_number_mode: HeapNumberMode,
    ) {
        (*this).isolate = isolate;
        (*this).elements_kind = elements_kind;
        (*this).expected_property_count = expected_named_properties;
        (*this).heap_number_mode = heap_number_mode;
        (*this).may_have_duplicate_keys = true;
        (*this).map = DirectHandle::new();
        (*this).current_property_index = 0;
        (*this).extra_heap_numbers_needed = 0;
        (*this).object = Handle::new();
        (*this).expected_final_map = expected_final_map;
        (*this).property_count_in_expected_final_map = 0;
        if !Self::try_initialize_map_from_expected_final_map(this) {
            Self::initialize_map_from_zero(this);
        }
    }

    pub unsafe fn add_slow_property(this: *mut Self, key: DirectHandle<InternalizedString>, value: Handle<Object>) {
        rt::dcheck!(!(*this).object.base.is_null());
        rt::local!(
            it = LookupIterator::construct_with_lookup_start_object(
                (*this).isolate,
                DirectHandle::<JSAny>::from_handle_js_object((*this).object),
                DirectHandle::<Name>::from_direct_handle_internalized_string(key),
                DirectHandle::<JSAny>::from_handle_js_object((*this).object),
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

    pub unsafe fn try_initialize_map_from_expected_final_map(this: *mut Self) -> bool {
        if (*this).expected_final_map.is_null() {
            return false;
        }
        if Map::elements_kind((*this).expected_final_map.arrow().arrow().arrow()) != (*this).elements_kind {
            return false;
        }
        let property_count_in_expected_final_map =
            Map::number_of_own_descriptors((*this).expected_final_map.arrow().arrow().arrow());
        if property_count_in_expected_final_map < (*this).expected_property_count {
            return false;
        }
        (*this).map = (*this).expected_final_map;
        (*this).property_count_in_expected_final_map = property_count_in_expected_final_map;
        true
    }

    pub unsafe fn initialize_map_from_zero(this: *mut Self) {
        // Must be called before any properties are registered.
        rt::dcheck!((*this).current_property_index == 0);
        (*this).map = DirectHandle::from_handle(Factory::object_literal_map_from_cache(
            Isolate::factory((*this).isolate),
            DirectHandle::from_handle(Isolate::native_context((*this).isolate)),
            (*this).expected_property_count,
        ));
        if matches!((*this).elements_kind, ElementsKind::DICTIONARY_ELEMENTS) {
            (*this).map =
                DirectHandle::from_handle(Map::as_elements_kind((*this).isolate, (*this).map, (*this).elements_kind));
            // DCHECK_EQ(map->elements_kind(), elements_kind);
        }
    }

    pub unsafe fn rewind_expected_final_map_fast_path_to_before_current(this: *mut Self) {
        rt::dcheck!((*this).property_count_in_expected_final_map > 0);
        if (*this).current_property_index == 0 {
            Self::initialize_map_from_zero(this);
            // DCHECK_EQ(0, map->number_of_own_descriptors());
        }
        if (*this).current_property_index == 0 {
            return;
        }
        // DCHECK_EQ(*map, *expected_final_map);
        (*this).map = DirectHandle::from_handle(handle::<Map, Tagged<Map>>(
            Map::find_field_owner(
                (*this).map.arrow().arrow().arrow(),
                InternalIndex::new((*this).current_property_index.wrapping_sub(1) as usize),
            ),
            (*this).isolate,
        ));
    }

    pub unsafe fn rewind_expected_final_map_fast_path_to_include_current(this: *mut Self) {
        // DCHECK_EQ(*map, *expected_final_map);
        (*this).map = DirectHandle::from_handle(handle::<Map, Tagged<Map>>(
            Map::find_field_owner(
                (*this).expected_final_map.arrow().arrow().arrow(),
                InternalIndex::new((*this).current_property_index as usize),
            ),
            (*this).isolate,
        ));
    }
}
