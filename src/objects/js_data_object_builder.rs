// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-data-object-builder-inl.h, src/objects/js-data-object-builder.cc, src/objects/js-data-object-builder.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_usize;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::base::vector::{Vector_const_u16, Vector_const_u8};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{allocation_type, kTaggedAligned, kTaggedSize, new_js_object_type};
use crate::src::copies::lib::__optional::optional::optional_AllocationType;
use crate::src::copies::lib::__utility::exchange::exchange_78d3;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_AllocationSite, DirectHandle_FixedArrayBase, DirectHandle_InternalizedString, DirectHandle_JSAny,
    DirectHandle_JSObject, DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_String_, Handle_ByteArray, Handle_InternalizedString, Handle_JSObject, Handle_Object, Handle_String_,
    handle_InternalizedString, handle_Map,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_FixedArrayBase, kNullMaybeHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::json::json_parser::{
    JsonParser_u16_NamedPropertyIterator, JsonParser_u8_NamedPropertyIterator, NamedPropertyValueIterator,
};
use crate::src::objects::casting::{Cast_6014, Cast_InternalizedString_Name_Tagged};
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{DICTIONARY_ELEMENTS, ElementsKind};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_ByteArray_u8;
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    INSERT_TRANSITION, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, enforce_define_semantics,
};
use crate::src::objects::oddball_predicates::IsUninitializedHole;
use crate::src::objects::property_details::{NONE, Representation, property_constness};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_HeapNumber, Tagged_InternalizedString, Tagged_JSObject, Tagged_Name, Tagged_Object, Tagged_String_,
    Tagged_UninitializedHeapNumber,
};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_literals::{
    ObjectBoilerplateDescriptionIterator, ObjectBoilerplateDescriptionIterator_RevisitValueIterator,
};
use crate::src::utils::boxed_float::Float64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FoldedMutableHeapNumberAllocation {
    pub raw_bytes_: Handle_ByteArray,
}

impl FoldedMutableHeapNumberAllocation {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, count: u32) -> Self {
        let mut this = Self { raw_bytes_: Handle_ByteArray::new() };
        if count == 0 {
            return this;
        }
        let size: u32 = count.wrapping_mul(size_of::<HeapNumber>() as u32);
        this.raw_bytes_ = FactoryBase_Factory::NewByteArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            size,
            allocation_type::kYoung,
            kTaggedAligned,
        );
        this
    }

    #[inline]
    pub unsafe fn raw_bytes(self) -> Handle_ByteArray { self.raw_bytes_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FoldedMutableHeapNumberAllocator {
    pub isolate_: *mut Isolate,
    pub roots_: ReadOnlyRoots,
    pub raw_bytes_: Handle_ByteArray,
    pub mutable_double_address_: usize,
}

impl rt::Destroy for FoldedMutableHeapNumberAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut FoldedMutableHeapNumberAllocator) { FoldedMutableHeapNumberAllocator::dtor(this) }
}

impl FoldedMutableHeapNumberAllocator {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        allocation: *mut FoldedMutableHeapNumberAllocation,
        no_gc: DisallowGarbageCollection,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            roots_: ReadOnlyRoots::new_Isolate_ptr(isolate),
            raw_bytes_: Handle_ByteArray::new(),
            mutable_double_address_: 0,
        };
        if (*allocation).raw_bytes().base.is_null() {
            return this;
        }
        this.raw_bytes_ = (*allocation).raw_bytes();
        this.mutable_double_address_ = PrimitiveArrayBase_ByteArray_u8::begin(
            (*allocation).raw_bytes().op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
        ) as usize;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Make all mutable HeapNumbers alive.
        if (*this).mutable_double_address_ == 0 {
            return;
        }
        // We should have calculated the exact correct number of mutable heap
        // numbers for the double fields we've seen, however nested value
        // allocations could have transitioned those double field to tagged.
        let raw_bytes_end = PrimitiveArrayBase_ByteArray_u8::end(
            (*this).raw_bytes_.op_arrow().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8
        ) as usize;
        if (*this).mutable_double_address_ < raw_bytes_end {
            Heap::CreateFillerObjectAt(
                Isolate::heap((*this).isolate_),
                (*this).mutable_double_address_,
                checked_cast_i32_CheckOnFailure_usize(raw_bytes_end.wrapping_sub((*this).mutable_double_address_)),
                ClearFreedMemoryMode::new(false),
                optional_AllocationType::new(),
            );
        }
        // Before setting the length of mutable_double_buffer back to zero, we
        // must ensure that the sweeper is not running or has already swept the
        // object's page. Otherwise the GC can add the contents of
        // mutable_double_buffer to the free list.
        Heap::EnsureSweepingCompletedForObject(Isolate::heap((*this).isolate_), (*this).raw_bytes_.op_deref().base);
        FixedArrayBase::set_length(&raw mut (*(*this).raw_bytes_.op_arrow().op_arrow()).base.base, 0);
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, value: Float64) -> Tagged_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateRaw(&raw mut witness, this);
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor_Float64(p_1, &raw const witness, value);
        Tagged_HeapNumber::new_HeapNumber_ptr(p_1)
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self) -> Tagged_UninitializedHeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateRaw(&raw mut witness, this);
        let p_1 = HeapObject::op_new(size_of::<UninitializedHeapNumber>(), &raw const witness)
            as *mut UninitializedHeapNumber;
        UninitializedHeapNumber::ctor(p_1, &raw const witness);
        Tagged_UninitializedHeapNumber::new_UninitializedHeapNumber_ptr(p_1)
    }

    #[inline]
    pub unsafe fn AllocateRaw(ret: *mut AllocationWitness, this: *mut Self) {
        let obj = HeapObject::FromAddress((*this).mutable_double_address_);
        (*this).mutable_double_address_ = (*this).mutable_double_address_.wrapping_add(size_of::<HeapNumber>());
        *ret = AllocationWitness::new_WriteBarrierMode(obj, (*this).roots_, UPDATE_WRITE_BARRIER);
    }
}

impl JSDataObjectBuilder {
    #[inline(always)]
    pub unsafe fn internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_eae32(
        this: *mut Self,
        it: *mut JsonParser_u8_NamedPropertyIterator,
        maybe_elements: MaybeDirectHandle_FixedArrayBase,
    ) -> Handle_JSObject {
        (*this).may_have_duplicate_keys_ = JsonParser_u8_NamedPropertyIterator::kMayHaveDuplicateKeys;
        let mut failed_property_add_key = DirectHandle_InternalizedString::new();
        while !JsonParser_u8_NamedPropertyIterator::Done(it) {
            let mut property_key = DirectHandle_InternalizedString::new();
            if !Self::TryAddFastPropertyForValue_u8_Lambda_Lambda(
                this,
                JsonParser_u8_NamedPropertyIterator::GetKeyChars(it),
                &mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_2fe9e { it },
                &mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_ebbfa { it },
                &raw mut property_key,
            ) {
                failed_property_add_key = property_key;
                break;
            }
            JsonParser_u8_NamedPropertyIterator::Advance(it);
        }
        let mut elements = DirectHandle_FixedArrayBase::new();
        if !maybe_elements.ToHandle_FixedArrayBase(&raw mut elements) {
            elements = DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            ));
        }
        let mut value_it = JsonParser_u8_NamedPropertyIterator::RevisitValues(it);
        Self::CreateAndInitialiseObject_NamedPropertyValueIterator_ref(this, &raw mut value_it, elements);
        if !JsonParser_u8_NamedPropertyIterator::Done(it) {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = exchange_78d3(&raw mut failed_property_add_key, DirectHandle_InternalizedString::new());
            let value = Handle_Object::new_Tagged_Object_Isolate_ptr(
                NamedPropertyValueIterator::GetNext(&raw mut value_it),
                (*this).isolate_,
            );
            Self::AddSlowProperty(this, key, value);
            JsonParser_u8_NamedPropertyIterator::Advance(it);
        }
        // Slow path: define remaining named properties.
        while !JsonParser_u8_NamedPropertyIterator::Done(it) {
            let key = DirectHandle_InternalizedString::new_InternalizedString(
                JsonParser_u8_NamedPropertyIterator::GetKey(it, Handle_String_::new()),
            );
            let value = JsonParser_u8_NamedPropertyIterator::GetValue(it, false);
            Self::AddSlowProperty(this, key, value);
            JsonParser_u8_NamedPropertyIterator::Advance(it);
        }
        (*this).object_
    }

    #[inline(always)]
    pub unsafe fn internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_8d966(
        this: *mut Self,
        it: *mut JsonParser_u16_NamedPropertyIterator,
        maybe_elements: MaybeDirectHandle_FixedArrayBase,
    ) -> Handle_JSObject {
        (*this).may_have_duplicate_keys_ = JsonParser_u16_NamedPropertyIterator::kMayHaveDuplicateKeys;
        let mut failed_property_add_key = DirectHandle_InternalizedString::new();
        while !JsonParser_u16_NamedPropertyIterator::Done(it) {
            let mut property_key = DirectHandle_InternalizedString::new();
            if !Self::TryAddFastPropertyForValue_u16_Lambda_Lambda(
                this,
                JsonParser_u16_NamedPropertyIterator::GetKeyChars(it),
                &mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_1ac38 { it },
                &mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_b9804 { it },
                &raw mut property_key,
            ) {
                failed_property_add_key = property_key;
                break;
            }
            JsonParser_u16_NamedPropertyIterator::Advance(it);
        }
        let mut elements = DirectHandle_FixedArrayBase::new();
        if !maybe_elements.ToHandle_FixedArrayBase(&raw mut elements) {
            elements = DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            ));
        }
        let mut value_it = JsonParser_u16_NamedPropertyIterator::RevisitValues(it);
        Self::CreateAndInitialiseObject_NamedPropertyValueIterator_ref(this, &raw mut value_it, elements);
        if !JsonParser_u16_NamedPropertyIterator::Done(it) {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = exchange_78d3(&raw mut failed_property_add_key, DirectHandle_InternalizedString::new());
            let value = Handle_Object::new_Tagged_Object_Isolate_ptr(
                NamedPropertyValueIterator::GetNext(&raw mut value_it),
                (*this).isolate_,
            );
            Self::AddSlowProperty(this, key, value);
            JsonParser_u16_NamedPropertyIterator::Advance(it);
        }
        // Slow path: define remaining named properties.
        while !JsonParser_u16_NamedPropertyIterator::Done(it) {
            let key = DirectHandle_InternalizedString::new_InternalizedString(
                JsonParser_u16_NamedPropertyIterator::GetKey(it, Handle_String_::new()),
            );
            let value = JsonParser_u16_NamedPropertyIterator::GetValue(it, false);
            Self::AddSlowProperty(this, key, value);
            JsonParser_u16_NamedPropertyIterator::Advance(it);
        }
        (*this).object_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_2fe9e {
    pub it: *mut JsonParser_u8_NamedPropertyIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_1ac38 {
    pub it: *mut JsonParser_u16_NamedPropertyIterator,
}

impl internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_2fe9e {
    #[inline]
    pub unsafe fn call(this: *const Self, expected_key: Handle_InternalizedString) -> Handle_InternalizedString {
        JsonParser_u8_NamedPropertyIterator::GetKey((*this).it, Handle_String_::new_InternalizedString(expected_key))
    }
}

impl internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_1ac38 {
    #[inline]
    pub unsafe fn call(this: *const Self, expected_key: Handle_InternalizedString) -> Handle_InternalizedString {
        JsonParser_u16_NamedPropertyIterator::GetKey((*this).it, Handle_String_::new_InternalizedString(expected_key))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_ebbfa {
    pub it: *mut JsonParser_u8_NamedPropertyIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_b9804 {
    pub it: *mut JsonParser_u16_NamedPropertyIterator,
}

impl internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_ebbfa {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle_Object {
        JsonParser_u8_NamedPropertyIterator::GetValue((*this).it, true)
    }
}

impl internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_b9804 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle_Object {
        JsonParser_u16_NamedPropertyIterator::GetValue((*this).it, true)
    }
}

impl JSDataObjectBuilder {
    #[inline(always)]
    pub unsafe fn BuildFromIterator_8e13(
        this: *mut Self,
        it: *mut ObjectBoilerplateDescriptionIterator,
        maybe_elements: MaybeDirectHandle_FixedArrayBase,
    ) -> Handle_JSObject {
        (*this).may_have_duplicate_keys_ = ObjectBoilerplateDescriptionIterator::kMayHaveDuplicateKeys;
        while !ObjectBoilerplateDescriptionIterator::Done(it) {
            if !Self::TryAddFastPropertyForValue(
                this,
                DirectHandle_InternalizedString::new_InternalizedString(ObjectBoilerplateDescriptionIterator::GetKey(
                    it,
                )),
                DirectHandle_Object::new_Object(ObjectBoilerplateDescriptionIterator::GetValue(it, true)),
            ) {
                break;
            }
            ObjectBoilerplateDescriptionIterator::Advance(it);
        }
        let mut elements = DirectHandle_FixedArrayBase::new();
        if !maybe_elements.ToHandle_FixedArrayBase(&raw mut elements) {
            elements = DirectHandle_FixedArrayBase::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
                Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
            ));
        }
        let mut value_it = ObjectBoilerplateDescriptionIterator::RevisitValues(it);
        Self::CreateAndInitialiseObject_RevisitValueIterator_ref(this, &raw mut value_it, elements);
        if !ObjectBoilerplateDescriptionIterator::Done(it) {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = DirectHandle_InternalizedString::new_InternalizedString(
                ObjectBoilerplateDescriptionIterator::GetKey(it),
            );
            let value = Handle_Object::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescriptionIterator_RevisitValueIterator::GetNext(&raw mut value_it),
                (*this).isolate_,
            );
            Self::AddSlowProperty(this, key, value);
            ObjectBoilerplateDescriptionIterator::Advance(it);
        }
        // Slow path: define remaining named properties.
        while !ObjectBoilerplateDescriptionIterator::Done(it) {
            let key = DirectHandle_InternalizedString::new_InternalizedString(
                ObjectBoilerplateDescriptionIterator::GetKey(it),
            );
            let value = ObjectBoilerplateDescriptionIterator::GetValue(it, false);
            Self::AddSlowProperty(this, key, value);
            ObjectBoilerplateDescriptionIterator::Advance(it);
        }
        (*this).object_
    }

    #[inline(always)]
    pub unsafe fn TryAddFastPropertyForValue_u8_Lambda_Lambda(
        this: *mut Self,
        key_chars: Vector_const_u8,
        get_key: *mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_2fe9e,
        get_value: *mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_ebbfa,
        out_key: *mut DirectHandle_InternalizedString,
    ) -> bool {
        let previous_map = (*this).map_;
        let existing_map_found = Self::TryFastTransitionToPropertyKey_u8_Lambda_ref(this, key_chars, get_key, out_key);
        // Unconditionally get the value after getting the transition result.
        let value = DirectHandle_Object::new_Object(
            internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_ebbfa::call(get_value),
        );
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if Map::is_deprecated((*this).map_.op_arrow().op_arrow().op_arrow())
                || !Self::TryGeneralizeFieldToValue(this, value)
            {
                // TODO(leszeks): Try to stay on the fast path if we just deprecate
                // here.
                (*this).map_ = previous_map;
                return false;
            }
            Self::AdvanceToNextProperty(this);
            return true;
        }
        Self::TryAddFastPropertyTransitionForValue(this, *out_key, value)
    }

    #[inline(always)]
    pub unsafe fn TryAddFastPropertyForValue_u16_Lambda_Lambda(
        this: *mut Self,
        key_chars: Vector_const_u16,
        get_key: *mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_1ac38,
        get_value: *mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_b9804,
        out_key: *mut DirectHandle_InternalizedString,
    ) -> bool {
        let previous_map = (*this).map_;
        let existing_map_found = Self::TryFastTransitionToPropertyKey_u16_Lambda_ref(this, key_chars, get_key, out_key);
        // Unconditionally get the value after getting the transition result.
        let value = DirectHandle_Object::new_Object(
            internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_126_b9804::call(get_value),
        );
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if Map::is_deprecated((*this).map_.op_arrow().op_arrow().op_arrow())
                || !Self::TryGeneralizeFieldToValue(this, value)
            {
                // TODO(leszeks): Try to stay on the fast path if we just deprecate
                // here.
                (*this).map_ = previous_map;
                return false;
            }
            Self::AdvanceToNextProperty(this);
            return true;
        }
        Self::TryAddFastPropertyTransitionForValue(this, *out_key, value)
    }

    #[inline(always)]
    pub unsafe fn TryAddFastPropertyForValue(
        this: *mut Self,
        key: DirectHandle_InternalizedString,
        value: DirectHandle_Object,
    ) -> bool {
        if Map::is_deprecated((*this).map_.op_arrow().op_arrow().op_arrow()) {
            // Normally previous TryAddFastPropertyForValue wouldn't allow a deprecated
            // map to reach here. However, we could get a deprecated map here if the
            // property iterator's GetKey/GetValue calls deprecated the map (e.g.
            // through recursive object literal building).
            let new_map = Map::Update((*this).isolate_, (*this).map_);
            // The migration target could be a dictionary map -- we can't rewind to a
            // previous map here like we do in the GetValueFunction version of this
            // function, or like in TryAddFastPropertyTransitionForValue, so we just
            // have to bail out and force CreateAndInitialiseObject deal with it.
            if Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
                return false;
            }
            (*this).map_ = new_map;
            Self::RecalculateExtraHeapNumbersNeeded(this);
        }
        let previous_map = (*this).map_;
        let existing_map_found = Self::TryFastTransitionToPropertyKey(this, key);
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if Map::is_deprecated((*this).map_.op_arrow().op_arrow().op_arrow())
                || !Self::TryGeneralizeFieldToValue(this, value)
            {
                // TODO(leszeks): Try to stay on the fast path if we just deprecate
                // here.
                (*this).map_ = previous_map;
                return false;
            }
            Self::AdvanceToNextProperty(this);
            return true;
        }
        Self::TryAddFastPropertyTransitionForValue(this, key, value)
    }

    #[inline(always)]
    pub unsafe fn CreateAndInitialiseObject_RevisitValueIterator_ref(
        this: *mut Self,
        value_it: *mut ObjectBoilerplateDescriptionIterator_RevisitValueIterator,
        elements: DirectHandle_FixedArrayBase,
    ) {
        let mut needs_migration: bool = false;
        if Map::is_deprecated((*this).map_.op_arrow().op_arrow().op_arrow()) {
            // We could get a deprecated map here if a GetKey/GetValue deprecated the
            // existing map_. We ideally don't want to create deprecated objects and
            // then migrate them, so update the map first.
            let new_map = Map::Update((*this).isolate_, (*this).map_);
            if (*this).current_property_index_ > 0 && Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
                // In edge cases, the migration target might be a dictionary map. We can't
                // switch to a dictionary map when current_property_index_ > 0, because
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
                (*this).map_ = new_map;
                Self::RecalculateExtraHeapNumbersNeeded(this);
            }
        }
        if (*this).current_property_index_ < (*this).property_count_in_expected_final_map_ {
            // If we were on the expected map fast path all the way, but never reached
            // the expected final map itself, then finalize the map by rewinding to
            // the one whose property is the actual current property index.
            //
            // TODO(leszeks): Do we actually want to use the final map fast path when
            // we know that the current map _can't_ reach the final map? Will we even
            // hit this case given that we check for matching instance size?
            Self::RewindExpectedFinalMapFastPathToBeforeCurrent(this);
        }
        if Map::is_dictionary_map((*this).map_.op_arrow().op_arrow().op_arrow()) {
            let object = Factory::NewSlowJSObjectFromMap_i32(
                Isolate::factory((*this).isolate_),
                (*this).map_,
                (*this).expected_property_count_,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            JSObject::set_elements(object.op_arrow().op_arrow(), elements.op_deref(), UPDATE_WRITE_BARRIER);
            (*this).object_ = object;
            return;
        }
        // Create a folded mutable HeapNumber allocation area before allocating the
        // object -- this ensures that there is no allocation between the object
        // allocation and its initial fields being initialised, where the verifier
        // would see invalid double field state.
        let mut hn_allocation =
            FoldedMutableHeapNumberAllocation::new((*this).isolate_, (*this).extra_heap_numbers_needed_);
        // Allocate the object then immediately start a no_gc scope -- again, this
        // is so the verifier doesn't see invalid double field state.
        let object = Factory::NewJSObjectFromMap(
            Isolate::factory((*this).isolate_),
            (*this).map_,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
        );
        {
            let no_gc = DisallowGarbageCollection::new();
            let raw_object: Tagged_JSObject = object.op_deref();
            JSObject::set_elements(raw_object.op_arrow(), elements.op_deref(), UPDATE_WRITE_BARRIER);
            let descriptors =
                Map::instance_descriptors(HeapObject::map(&raw const (*raw_object.op_arrow()).base.base).op_arrow());
            let mut hn_allocator =
                FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
            let _hn_allocator = rt::guard(&raw mut hn_allocator);
            // Initialize the in-object properties up to the last added property.
            let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
            let mut i: i32 = 0;
            while i < (*this).current_property_index_ {
                let descriptor_index = InternalIndex::new(i as usize);
                let mut value = ObjectBoilerplateDescriptionIterator_RevisitValueIterator::GetNext(value_it);
                // See comment in RegisterFieldNeedsFreshHeapNumber, we need to allocate
                // HeapNumbers for double representation fields when we can't make
                // existing HeapNumbers mutable, or when we only have a Smi value.
                if (*this).heap_number_mode_ as i32 != Self::kHeapNumbersGuaranteedUniquelyOwned as i32
                    || IsSmi_Tagged_Object(value)
                {
                    let details = DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor_index);
                    if details.representation().IsDouble() {
                        if IsNumber(value) {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::Allocate(
                                    &raw mut hn_allocator,
                                    Float64::FromMaybeNaN(Object::NumberValue_Tagged_Object(value)),
                                )
                                .base
                                .base,
                            );
                        } else {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::AllocateUninitialized(&raw mut hn_allocator)
                                    .base
                                    .base,
                            );
                        }
                    }
                }
                let index = FieldIndex::ForInObjectOffset(current_property_offset, FieldIndex::kTagged);
                // Object is the most recent young allocation, so no write barrier
                // required.
                JSObject::RawFastInobjectPropertyAtPut(raw_object.op_arrow(), index, value, SKIP_WRITE_BARRIER);
                current_property_offset = current_property_offset.wrapping_add(kTaggedSize);
                i = i.wrapping_add(1);
            }
        }
        if needs_migration {
            JSObject::MigrateToMap(
                (*this).isolate_,
                DirectHandle_JSObject::new_JSObject(object),
                Map::Update((*this).isolate_, (*this).map_),
                0,
            );
        }
        (*this).object_ = object;
    }

    #[inline(always)]
    pub unsafe fn CreateAndInitialiseObject_NamedPropertyValueIterator_ref(
        this: *mut Self,
        value_it: *mut NamedPropertyValueIterator,
        elements: DirectHandle_FixedArrayBase,
    ) {
        let mut needs_migration: bool = false;
        if Map::is_deprecated((*this).map_.op_arrow().op_arrow().op_arrow()) {
            // We could get a deprecated map here if a GetKey/GetValue deprecated the
            // existing map_. We ideally don't want to create deprecated objects and
            // then migrate them, so update the map first.
            let new_map = Map::Update((*this).isolate_, (*this).map_);
            if (*this).current_property_index_ > 0 && Map::is_dictionary_map(new_map.op_arrow().op_arrow().op_arrow()) {
                // In edge cases, the migration target might be a dictionary map. We can't
                // switch to a dictionary map when current_property_index_ > 0, because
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
                (*this).map_ = new_map;
                Self::RecalculateExtraHeapNumbersNeeded(this);
            }
        }
        if (*this).current_property_index_ < (*this).property_count_in_expected_final_map_ {
            // If we were on the expected map fast path all the way, but never reached
            // the expected final map itself, then finalize the map by rewinding to
            // the one whose property is the actual current property index.
            //
            // TODO(leszeks): Do we actually want to use the final map fast path when
            // we know that the current map _can't_ reach the final map? Will we even
            // hit this case given that we check for matching instance size?
            Self::RewindExpectedFinalMapFastPathToBeforeCurrent(this);
        }
        if Map::is_dictionary_map((*this).map_.op_arrow().op_arrow().op_arrow()) {
            let object = Factory::NewSlowJSObjectFromMap_i32(
                Isolate::factory((*this).isolate_),
                (*this).map_,
                (*this).expected_property_count_,
                allocation_type::kYoung,
                MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            JSObject::set_elements(object.op_arrow().op_arrow(), elements.op_deref(), UPDATE_WRITE_BARRIER);
            (*this).object_ = object;
            return;
        }
        // Create a folded mutable HeapNumber allocation area before allocating the
        // object -- this ensures that there is no allocation between the object
        // allocation and its initial fields being initialised, where the verifier
        // would see invalid double field state.
        let mut hn_allocation =
            FoldedMutableHeapNumberAllocation::new((*this).isolate_, (*this).extra_heap_numbers_needed_);
        // Allocate the object then immediately start a no_gc scope -- again, this
        // is so the verifier doesn't see invalid double field state.
        let object = Factory::NewJSObjectFromMap(
            Isolate::factory((*this).isolate_),
            (*this).map_,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_AllocationSite(DirectHandle_AllocationSite::null()),
            new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
        );
        {
            let no_gc = DisallowGarbageCollection::new();
            let raw_object: Tagged_JSObject = object.op_deref();
            JSObject::set_elements(raw_object.op_arrow(), elements.op_deref(), UPDATE_WRITE_BARRIER);
            let descriptors =
                Map::instance_descriptors(HeapObject::map(&raw const (*raw_object.op_arrow()).base.base).op_arrow());
            let mut hn_allocator =
                FoldedMutableHeapNumberAllocator::new((*this).isolate_, &raw mut hn_allocation, no_gc);
            let _hn_allocator = rt::guard(&raw mut hn_allocator);
            // Initialize the in-object properties up to the last added property.
            let mut current_property_offset = JSObject::GetInObjectPropertyOffset(raw_object.op_arrow(), 0);
            let mut i: i32 = 0;
            while i < (*this).current_property_index_ {
                let descriptor_index = InternalIndex::new(i as usize);
                let mut value = NamedPropertyValueIterator::GetNext(value_it);
                // See comment in RegisterFieldNeedsFreshHeapNumber, we need to allocate
                // HeapNumbers for double representation fields when we can't make
                // existing HeapNumbers mutable, or when we only have a Smi value.
                if (*this).heap_number_mode_ as i32 != Self::kHeapNumbersGuaranteedUniquelyOwned as i32
                    || IsSmi_Tagged_Object(value)
                {
                    let details = DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor_index);
                    if details.representation().IsDouble() {
                        if IsNumber(value) {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::Allocate(
                                    &raw mut hn_allocator,
                                    Float64::FromMaybeNaN(Object::NumberValue_Tagged_Object(value)),
                                )
                                .base
                                .base,
                            );
                        } else {
                            Tagged_Object::op_assign(
                                &raw mut value,
                                FoldedMutableHeapNumberAllocator::AllocateUninitialized(&raw mut hn_allocator)
                                    .base
                                    .base,
                            );
                        }
                    }
                }
                let index = FieldIndex::ForInObjectOffset(current_property_offset, FieldIndex::kTagged);
                // Object is the most recent young allocation, so no write barrier
                // required.
                JSObject::RawFastInobjectPropertyAtPut(raw_object.op_arrow(), index, value, SKIP_WRITE_BARRIER);
                current_property_offset = current_property_offset.wrapping_add(kTaggedSize);
                i = i.wrapping_add(1);
            }
        }
        if needs_migration {
            JSObject::MigrateToMap(
                (*this).isolate_,
                DirectHandle_JSObject::new_JSObject(object),
                Map::Update((*this).isolate_, (*this).map_),
                0,
            );
        }
        (*this).object_ = object;
    }

    #[inline(always)]
    pub unsafe fn TryFastTransitionToPropertyKey_u8_Lambda_ref(
        this: *mut Self,
        key_chars: Vector_const_u8,
        get_key: *mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_2fe9e,
        out_key: *mut DirectHandle_InternalizedString,
    ) -> bool {
        let mut expected_key = Handle_InternalizedString::new();
        let mut target_map = DirectHandle_Map::new();
        let descriptor_index = InternalIndex::new((*this).current_property_index_ as usize);
        if Self::IsOnExpectedFinalMapFastPath(this) {
            expected_key = handle_InternalizedString(
                Cast_InternalizedString_Name_Tagged(
                    DescriptorArray::GetKey(
                        Map::instance_descriptors((*this).expected_final_map_.op_arrow().op_arrow().op_arrow())
                            .op_arrow(),
                        descriptor_index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            target_map = (*this).expected_final_map_;
        } else if !key_chars.data().is_null() {
            // The byte-compare transition fast path is only valid when `key_chars`
            // faithfully represent the decoded key. Callers that cannot provide valid
            // chars (the JSON parser passes an empty vector for escaped keys, whose raw
            // source bytes differ from the decoded key) fall through to the
            // decode-then-FindTransitionToField path below.
            let mut transitions = TransitionsAccessor::new((*this).isolate_, (*this).map_.op_deref(), false);
            let expected_transition = TransitionsAccessor::ExpectedTransition_u8(&raw mut transitions, key_chars);
            if !expected_transition.first.base.is_null() {
                // Directly read out the target while reading out the key, otherwise it
                // might die if `get_key` can allocate.
                target_map = DirectHandle_Map::new_Map(expected_transition.second);
                *out_key = DirectHandle_InternalizedString::new_InternalizedString(Cast_6014(
                    expected_transition.first,
                    SourceLocation::CurrentIfDebug(),
                ));
                (*this).map_ = target_map;
                return true;
            }
        }
        *out_key = DirectHandle_InternalizedString::new_InternalizedString(
            internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_2fe9e::call(
                get_key,
                expected_key,
            ),
        );
        let key = DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(*out_key);
        if key.is_identical_to_InternalizedString(expected_key) {
            (*this).map_ = target_map;
            return true;
        }
        if Self::IsOnExpectedFinalMapFastPath(this) {
            // We were on the expected map fast path, but this missed that fast
            // path, so rewind the optimistic setting of the current map and disable
            // this fast path.
            Self::RewindExpectedFinalMapFastPathToBeforeCurrent(this);
            (*this).property_count_in_expected_final_map_ = 0;
        }
        let maybe_target = TransitionsAccessor::FindTransitionToField(
            &mut TransitionsAccessor::new((*this).isolate_, (*this).map_.op_deref(), false),
            key,
        );
        if !maybe_target.ToHandle_Map_DirectHandle_Map_ptr(&raw mut target_map) {
            return false;
        }
        (*this).map_ = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn TryFastTransitionToPropertyKey_u16_Lambda_ref(
        this: *mut Self,
        key_chars: Vector_const_u16,
        get_key: *mut internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_1ac38,
        out_key: *mut DirectHandle_InternalizedString,
    ) -> bool {
        let mut expected_key = Handle_InternalizedString::new();
        let mut target_map = DirectHandle_Map::new();
        let descriptor_index = InternalIndex::new((*this).current_property_index_ as usize);
        if Self::IsOnExpectedFinalMapFastPath(this) {
            expected_key = handle_InternalizedString(
                Cast_InternalizedString_Name_Tagged(
                    DescriptorArray::GetKey(
                        Map::instance_descriptors((*this).expected_final_map_.op_arrow().op_arrow().op_arrow())
                            .op_arrow(),
                        descriptor_index,
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            target_map = (*this).expected_final_map_;
        } else if !key_chars.data().is_null() {
            // The byte-compare transition fast path is only valid when `key_chars`
            // faithfully represent the decoded key. Callers that cannot provide valid
            // chars (the JSON parser passes an empty vector for escaped keys, whose raw
            // source bytes differ from the decoded key) fall through to the
            // decode-then-FindTransitionToField path below.
            let mut transitions = TransitionsAccessor::new((*this).isolate_, (*this).map_.op_deref(), false);
            let expected_transition = TransitionsAccessor::ExpectedTransition_u16(&raw mut transitions, key_chars);
            if !expected_transition.first.base.is_null() {
                // Directly read out the target while reading out the key, otherwise it
                // might die if `get_key` can allocate.
                target_map = DirectHandle_Map::new_Map(expected_transition.second);
                *out_key = DirectHandle_InternalizedString::new_InternalizedString(Cast_6014(
                    expected_transition.first,
                    SourceLocation::CurrentIfDebug(),
                ));
                (*this).map_ = target_map;
                return true;
            }
        }
        *out_key = DirectHandle_InternalizedString::new_InternalizedString(
            internal_JSDataObjectBuilder_BuildFromIterator_NamedPropertyIterator_ref_Lambda_123_1ac38::call(
                get_key,
                expected_key,
            ),
        );
        let key = DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(*out_key);
        if key.is_identical_to_InternalizedString(expected_key) {
            (*this).map_ = target_map;
            return true;
        }
        if Self::IsOnExpectedFinalMapFastPath(this) {
            // We were on the expected map fast path, but this missed that fast
            // path, so rewind the optimistic setting of the current map and disable
            // this fast path.
            Self::RewindExpectedFinalMapFastPathToBeforeCurrent(this);
            (*this).property_count_in_expected_final_map_ = 0;
        }
        let maybe_target = TransitionsAccessor::FindTransitionToField(
            &mut TransitionsAccessor::new((*this).isolate_, (*this).map_.op_deref(), false),
            key,
        );
        if !maybe_target.ToHandle_Map_DirectHandle_Map_ptr(&raw mut target_map) {
            return false;
        }
        (*this).map_ = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn TryFastTransitionToPropertyKey(this: *mut Self, key: DirectHandle_InternalizedString) -> bool {
        let mut expected_key = Tagged_InternalizedString::new();
        let mut target_map = DirectHandle_Map::new();
        let descriptor_index = InternalIndex::new((*this).current_property_index_ as usize);
        if Self::IsOnExpectedFinalMapFastPath(this) {
            expected_key = Cast_InternalizedString_Name_Tagged(
                DescriptorArray::GetKey(
                    Map::instance_descriptors((*this).expected_final_map_.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    descriptor_index,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            target_map = (*this).expected_final_map_;
        }
        if !expected_key.base.is_null()
            && String_::Equals(
                key.op_arrow().op_arrow().op_arrow() as *const String_,
                Tagged_String_::new_InternalizedString(expected_key),
            )
        {
            (*this).map_ = target_map;
            return true;
        }
        if Self::IsOnExpectedFinalMapFastPath(this) {
            Self::RewindExpectedFinalMapFastPathToBeforeCurrent(this);
            (*this).property_count_in_expected_final_map_ = 0;
        }
        let maybe_target = TransitionsAccessor::FindTransitionToField(
            &mut TransitionsAccessor::new((*this).isolate_, (*this).map_.op_deref(), false),
            DirectHandle_String_::new_InternalizedString_DirectHandle_InternalizedString(key),
        );
        if !maybe_target.ToHandle_Map_DirectHandle_Map_ptr(&raw mut target_map) {
            return false;
        }
        (*this).map_ = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn TryAddFastPropertyTransitionForValue(
        this: *mut Self,
        key: DirectHandle_InternalizedString,
        value: DirectHandle_Object,
    ) -> bool {
        if (*this).may_have_duplicate_keys_ {
            let descriptors = Map::instance_descriptors((*this).map_.op_arrow().op_arrow().op_arrow());
            let descriptor_number = DescriptorArray::SearchWithCache(
                descriptors.op_arrow(),
                (*this).isolate_,
                Tagged_Name::new_InternalizedString(key.op_deref()),
                (*this).map_.op_deref(),
            );
            if descriptor_number.is_found() {
                return false;
            }
        }
        if !TransitionsAccessor::CanHaveMoreTransitions((*this).isolate_, (*this).map_) {
            return false;
        }
        let representation = Object::OptimalRepresentation(value.op_deref());
        let type_ = Object::OptimalType(value.op_deref(), (*this).isolate_, representation);
        let maybe_map = Map::CopyWithField(
            (*this).isolate_,
            (*this).map_,
            DirectHandle_Name::new_InternalizedString_DirectHandle_InternalizedString(key),
            type_,
            NONE,
            property_constness::kConst,
            representation,
            INSERT_TRANSITION,
        );
        let mut next_map = DirectHandle_Map::new();
        if !maybe_map.ToHandle_Map_DirectHandle_Map_ptr(&raw mut next_map) {
            return false;
        }
        if Map::is_dictionary_map(next_map.op_arrow().op_arrow().op_arrow()) {
            return false;
        }
        if Map::is_deprecated(next_map.op_arrow().op_arrow().op_arrow()) {
            next_map = Map::Update((*this).isolate_, next_map);
            // If the migration target is a dictionary map, bail out so that we still
            // have a fast map (otherwise we'd lose its keys, since we don't persist
            // them anywhere else).
            if Map::is_dictionary_map(next_map.op_arrow().op_arrow().op_arrow()) {
                return false;
            }
            (*this).map_ = next_map;
            Self::RecalculateExtraHeapNumbersNeeded(this);
        } else {
            (*this).map_ = next_map;
        }
        if representation.IsDouble() {
            Self::RegisterFieldNeedsFreshHeapNumber_DirectHandle_Object(this, value);
        }
        Self::AdvanceToNextProperty(this);
        true
    }

    #[inline(always)]
    pub unsafe fn TryGeneralizeFieldToValue(this: *mut Self, value: DirectHandle_Object) -> bool {
        let descriptor_index = InternalIndex::new((*this).current_property_index_ as usize);
        let current_details = DescriptorArray::GetDetails(
            Map::instance_descriptors((*this).map_.op_arrow().op_arrow().op_arrow()).op_arrow(),
            descriptor_index,
        );
        let expected_representation: Representation = current_details.representation();
        if !Object::FitsRepresentation(value.op_deref(), expected_representation, true) {
            if IsUninitializedHole(value.op_deref()) {
                if expected_representation.IsDouble() {
                    // Value is uninitialized, so we'll unconditionally need a new box for
                    // double fields.
                    Self::RegisterFieldNeedsFreshHeapNumber(this);
                }
                return true;
            }
            let mut representation = Object::OptimalRepresentation(value.op_deref());
            representation = Representation::generalize(&raw mut representation, expected_representation);
            if !expected_representation.CanBeInPlaceChangedTo(representation) {
                // Reconfigure the map for the value, deprecating if necessary. This
                // will only happen for double representation fields.
                if Self::IsOnExpectedFinalMapFastPath(this) {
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
                    Self::RewindExpectedFinalMapFastPathToIncludeCurrent(this);
                    (*this).property_count_in_expected_final_map_ = 0;
                }
                rt::large!(mu, MapUpdater);
                MapUpdater::ctor(mu, (*this).isolate_, (*this).map_);
                let new_map = MapUpdater::ReconfigureToDataField(
                    mu,
                    descriptor_index,
                    current_details.attributes(),
                    current_details.constness(),
                    representation,
                    FieldType::Any_Isolate_ptr((*this).isolate_),
                );
                // We only want to stay on the fast path if we got a fast map.
                if Map::is_dictionary_map(new_map.op_arrow().op_arrow()) {
                    return false;
                }
                (*this).map_ = DirectHandle_Map::new_Map(new_map);
                if representation.IsDouble() {
                    Self::RegisterFieldNeedsFreshHeapNumber_DirectHandle_Object(this, value);
                }
            } else {
                let value_type = Object::OptimalType(value.op_deref(), (*this).isolate_, representation);
                MapUpdater::GeneralizeField_Isolate_ptr(
                    (*this).isolate_,
                    (*this).map_,
                    descriptor_index,
                    current_details.constness(),
                    representation,
                    value_type,
                );
            }
        } else if expected_representation.IsHeapObject()
            && !FieldType::NowContains_DirectHandle_Object(
                DescriptorArray::GetFieldType(
                    Map::instance_descriptors((*this).map_.op_arrow().op_arrow().op_arrow()).op_arrow(),
                    descriptor_index,
                ),
                value,
            )
        {
            let value_type = Object::OptimalType(value.op_deref(), (*this).isolate_, expected_representation);
            MapUpdater::GeneralizeField_Isolate_ptr(
                (*this).isolate_,
                (*this).map_,
                descriptor_index,
                current_details.constness(),
                expected_representation,
                value_type,
            );
        } else if expected_representation.IsDouble() {
            Self::RegisterFieldNeedsFreshHeapNumber_DirectHandle_Object(this, value);
        }
        true
    }

    #[inline(always)]
    pub unsafe fn IsOnExpectedFinalMapFastPath(this: *const Self) -> bool {
        (*this).current_property_index_ < (*this).property_count_in_expected_final_map_
    }

    #[inline(always)]
    pub unsafe fn RegisterFieldNeedsFreshHeapNumber(this: *mut Self) {
        (*this).extra_heap_numbers_needed_ = (*this).extra_heap_numbers_needed_.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn RegisterFieldNeedsFreshHeapNumber_DirectHandle_Object(this: *mut Self, value: DirectHandle_Object) {
        // We need to allocate a new HeapNumber for double representation fields if
        // the HeapNumber values is not guaranteed to be uniquely owned by this
        // object (and therefore can't be made mutable), or if the value is a Smi
        // and there is no HeapNumber box for this value yet at all.
        if (*this).heap_number_mode_ as i32 == Self::kHeapNumbersGuaranteedUniquelyOwned as i32
            && !IsSmi_Tagged_Object(value.op_deref())
        {
            return;
        }
        (*this).extra_heap_numbers_needed_ = (*this).extra_heap_numbers_needed_.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn RecalculateExtraHeapNumbersNeeded(this: *mut Self) {
        (*this).extra_heap_numbers_needed_ = 0;
        let map_descriptors = Map::instance_descriptors((*this).map_.op_arrow().op_arrow().op_arrow());
        let mut i: i32 = 0;
        while i < (*this).current_property_index_ {
            if DescriptorArray::GetDetails(map_descriptors.op_arrow(), InternalIndex::new(i as usize))
                .representation()
                .IsDouble()
            {
                Self::RegisterFieldNeedsFreshHeapNumber(this);
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn AdvanceToNextProperty(this: *mut Self) {
        (*this).current_property_index_ = (*this).current_property_index_.wrapping_add(1);
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        elements_kind: ElementsKind,
        expected_named_properties: i32,
        expected_final_map: DirectHandle_Map,
        heap_number_mode: JSDataObjectBuilder_HeapNumberMode,
    ) {
        (*this).isolate_ = isolate;
        (*this).elements_kind_ = elements_kind;
        (*this).expected_property_count_ = expected_named_properties;
        (*this).heap_number_mode_ = heap_number_mode;
        (*this).may_have_duplicate_keys_ = true;
        (*this).map_ = DirectHandle_Map::new();
        (*this).current_property_index_ = 0;
        (*this).extra_heap_numbers_needed_ = 0;
        (*this).object_ = Handle_JSObject::new();
        (*this).expected_final_map_ = expected_final_map;
        (*this).property_count_in_expected_final_map_ = 0;
        if !Self::TryInitializeMapFromExpectedFinalMap(this) {
            Self::InitializeMapFromZero(this);
        }
    }

    pub unsafe fn AddSlowProperty(this: *mut Self, key: DirectHandle_InternalizedString, value: Handle_Object) {
        let mut it = rt::room!(LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            &raw mut it,
            (*this).isolate_,
            DirectHandle_JSAny::new_JSObject((*this).object_),
            DirectHandle_Name::new_InternalizedString_DirectHandle_InternalizedString(key),
            DirectHandle_JSAny::new_JSObject((*this).object_),
            LookupIterator::OWN,
        );
        JSObject::DefineOwnPropertyIgnoreAttributes_Object_Handle(
            &raw mut it,
            value,
            NONE,
            JSObject::DONT_FORCE_FIELD,
            enforce_define_semantics::kSet,
        )
        .Check();
    }

    pub unsafe fn TryInitializeMapFromExpectedFinalMap(this: *mut Self) -> bool {
        if (*this).expected_final_map_.is_null() {
            return false;
        }
        if Map::elements_kind((*this).expected_final_map_.op_arrow().op_arrow().op_arrow()) != (*this).elements_kind_ {
            return false;
        }
        let property_count_in_expected_final_map =
            Map::NumberOfOwnDescriptors((*this).expected_final_map_.op_arrow().op_arrow().op_arrow());
        if property_count_in_expected_final_map < (*this).expected_property_count_ {
            return false;
        }
        (*this).map_ = (*this).expected_final_map_;
        (*this).property_count_in_expected_final_map_ = property_count_in_expected_final_map;
        true
    }

    pub unsafe fn InitializeMapFromZero(this: *mut Self) {
        (*this).map_ = DirectHandle_Map::new_Map(Factory::ObjectLiteralMapFromCache(
            Isolate::factory((*this).isolate_),
            DirectHandle_NativeContext::new_NativeContext(Isolate::native_context((*this).isolate_)),
            (*this).expected_property_count_,
        ));
        if (*this).elements_kind_ == DICTIONARY_ELEMENTS {
            (*this).map_ =
                DirectHandle_Map::new_Map(Map::AsElementsKind((*this).isolate_, (*this).map_, (*this).elements_kind_));
        }
    }

    pub unsafe fn RewindExpectedFinalMapFastPathToBeforeCurrent(this: *mut Self) {
        if (*this).current_property_index_ == 0 {
            Self::InitializeMapFromZero(this);
        }
        if (*this).current_property_index_ == 0 {
            return;
        }
        (*this).map_ = DirectHandle_Map::new_Map(handle_Map(
            Map::FindFieldOwner(
                (*this).map_.op_arrow().op_arrow().op_arrow(),
                InternalIndex::new((*this).current_property_index_.wrapping_sub(1) as usize),
            ),
            (*this).isolate_,
        ));
    }

    pub unsafe fn RewindExpectedFinalMapFastPathToIncludeCurrent(this: *mut Self) {
        (*this).map_ = DirectHandle_Map::new_Map(handle_Map(
            Map::FindFieldOwner(
                (*this).expected_final_map_.op_arrow().op_arrow().op_arrow(),
                InternalIndex::new((*this).current_property_index_ as usize),
            ),
            (*this).isolate_,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataObjectBuilder {
    pub isolate_: *mut Isolate,
    pub elements_kind_: ElementsKind,
    pub expected_property_count_: i32,
    pub heap_number_mode_: JSDataObjectBuilder_HeapNumberMode,
    pub may_have_duplicate_keys_: bool,
    pub map_: DirectHandle_Map,
    pub current_property_index_: i32,
    pub extra_heap_numbers_needed_: u32,
    pub object_: Handle_JSObject,
    pub expected_final_map_: DirectHandle_Map,
    pub property_count_in_expected_final_map_: i32,
}

// HeapNumberMode determines whether incoming HeapNumber values will be
// guaranteed to be uniquely owned by this object, and therefore can be used
// directly as mutable HeapNumbers for double representation fields.
pub type JSDataObjectBuilder_HeapNumberMode = u32;
impl JSDataObjectBuilder {
    pub const kNormalHeapNumbers: JSDataObjectBuilder_HeapNumberMode = 0;
    pub const kHeapNumbersGuaranteedUniquelyOwned: JSDataObjectBuilder_HeapNumberMode = 1;
}
