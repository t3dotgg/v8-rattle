// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-data-object-builder-inl.h, src/objects/js-data-object-builder.cc, src/objects/js-data-object-builder.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::exchange::__Cr_exchange_T_T_42_637ed;
use crate::opaque::ClearFreedMemoryModeTag;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_usize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{allocation_type, kTaggedAligned, kTaggedSize, new_js_object_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::json::json_parser::{JsonParser_NamedPropertyIterator, NamedPropertyValueIterator, kMayHaveDuplicateKeys};
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{DICTIONARY_ELEMENTS, ElementsKind};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase_ByteArray_u8};
use crate::src::objects::heap_number::{HeapNumber, UninitializedHeapNumber};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::lookup::LookupIterator;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::{
    INSERT_TRANSITION, Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, enforce_define_semantics,
};
use crate::src::objects::oddball_predicates::IsUninitializedHole;
use crate::src::objects::property_details::{NONE, Representation, property_constness};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::runtime::runtime_literals::{
    ObjectBoilerplateDescriptionIterator, ObjectBoilerplateDescriptionIterator_RevisitValueIterator,
};
use crate::src::utils::boxed_float::Float64;

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FoldedMutableHeapNumberAllocation {
    pub raw_bytes_: Handle<ByteArray>,
}

impl FoldedMutableHeapNumberAllocation {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, count: u32) -> Self {
        let mut this = Self { raw_bytes_: Handle::<ByteArray>::new() };
        if count == 0 {
            return this;
        }
        let size = count.wrapping_mul(size_of::<HeapNumber>() as u32);
        this.raw_bytes_ = FactoryBase::<Factory>::internal_NewByteArray_u32_AllocationType_AllocationAlignment_c0cd6(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            size,
            allocation_type::kYoung,
            kTaggedAligned,
        );
        this
    }

    #[inline]
    pub unsafe fn raw_bytes(self) -> Handle<ByteArray> { self.raw_bytes_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FoldedMutableHeapNumberAllocator {
    pub isolate_: *mut Isolate,
    pub roots_: ReadOnlyRoots,
    pub raw_bytes_: Handle<ByteArray>,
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
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            roots_: ReadOnlyRoots::new_Isolate_ptr(isolate),
            raw_bytes_: Handle::<ByteArray>::new(),
            mutable_double_address_: 0,
        };
        if (*allocation).raw_bytes().base.is_null() {
            return this;
        }
        this.raw_bytes_ = (*allocation).raw_bytes();
        this.mutable_double_address_ = PrimitiveArrayBase_ByteArray_u8::internal_begin_d7ccd(
            (*allocation).raw_bytes().internal_op_arrow_const_e867b().op_arrow()
                as *mut PrimitiveArrayBase_ByteArray_u8,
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
        let raw_bytes_end = PrimitiveArrayBase_ByteArray_u8::internal_end_3258b(
            (*this).raw_bytes_.internal_op_arrow_const_e867b().op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8,
        ) as usize;
        if (*this).mutable_double_address_ < raw_bytes_end {
            Heap::CreateFillerObjectAt(
                Isolate::heap((*this).isolate_),
                (*this).mutable_double_address_,
                checked_cast_i32_CheckOnFailure_usize(raw_bytes_end.wrapping_sub((*this).mutable_double_address_)),
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
        }
        // Before setting the length of mutable_double_buffer back to zero, we
        // must ensure that the sweeper is not running or has already swept the
        // object's page. Otherwise the GC can add the contents of
        // mutable_double_buffer to the free list.
        Heap::EnsureSweepingCompletedForObject(
            Isolate::heap((*this).isolate_),
            (*this).raw_bytes_.internal_op_deref_const_a21ff().base,
        );
        FixedArrayBase::set_length(
            (*this).raw_bytes_.internal_op_arrow_const_e867b().op_arrow() as *mut FixedArrayBase,
            0,
        );
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, value: Float64) -> internal_Tagged_c3d49<HeapNumber, Tagged_HeapObject> {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateRaw(&raw mut witness, this);
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor_Float64(p_1, &raw const witness, value);
        internal_Tagged_c3d49::<HeapNumber, Tagged_HeapObject>::new_T(p_1)
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(
        this: *mut Self,
    ) -> internal_Tagged_c3d49<UninitializedHeapNumber, Tagged_HeapObject> {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateRaw(&raw mut witness, this);
        let p_1 = HeapObject::op_new(size_of::<UninitializedHeapNumber>(), &raw const witness)
            as *mut UninitializedHeapNumber;
        UninitializedHeapNumber::ctor(p_1, &raw const witness);
        internal_Tagged_c3d49::<UninitializedHeapNumber, Tagged_HeapObject>::new_T(p_1)
    }

    #[inline]
    pub unsafe fn AllocateRaw(ret: *mut AllocationWitness, this: *mut Self) {
        let obj = HeapObject::FromAddress((*this).mutable_double_address_);
        (*this).mutable_double_address_ = (*this).mutable_double_address_.wrapping_add(size_of::<HeapNumber>());
        *ret = AllocationWitness::new_WriteBarrierMode(obj, (*this).roots_, UPDATE_WRITE_BARRIER);
    }
}

impl JSDataObjectBuilder {
    /// Builds and returns an object whose properties are based on a property
    /// iterator.
    #[inline(always)]
    pub unsafe fn internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_eae32(
        this: *mut Self,
        it: *mut JsonParser_NamedPropertyIterator<u8>,
        maybe_elements: MaybeDirectHandle<FixedArrayBase>,
    ) -> Handle<JSObject> {
        (*this).may_have_duplicate_keys_ = kMayHaveDuplicateKeys;
        let mut failed_property_add_key = DirectHandle::<InternalizedString>::new();
        while !JsonParser_NamedPropertyIterator::<u8>::Done(it) {
            let mut property_key = DirectHandle::<InternalizedString>::new();
            if !Self::TryAddFastPropertyForValue_u8_Lambda_Lambda(
                this,
                JsonParser_NamedPropertyIterator::<u8>::GetKeyChars(it),
                &mut JSDataObjectBuilder_BuildFromIterator_Lambda_123::<*mut JsonParser_NamedPropertyIterator<u8>> {
                    it,
                },
                &mut JSDataObjectBuilder_BuildFromIterator_Lambda_126::<*mut JsonParser_NamedPropertyIterator<u8>> {
                    it,
                },
                &raw mut property_key,
            ) {
                failed_property_add_key = property_key;
                break;
            }
            JsonParser_NamedPropertyIterator::<u8>::Advance(it);
        }
        let mut elements = DirectHandle::<FixedArrayBase>::new();
        if !maybe_elements.internal_ToHandle_T_const_282_87837(&raw mut elements) {
            elements = DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut value_it = JsonParser_NamedPropertyIterator::<u8>::RevisitValues(it);
        Self::CreateAndInitialiseObject_NamedPropertyValueIterator_ref(this, &raw mut value_it, elements);
        if !JsonParser_NamedPropertyIterator::<u8>::Done(it) {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = __Cr_exchange_T_T_42_637ed::<DirectHandle<InternalizedString>>(
                &raw mut failed_property_add_key,
                DirectHandle::<InternalizedString>::new(),
            );
            let value = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                NamedPropertyValueIterator::GetNext(&raw mut value_it),
                (*this).isolate_,
            );
            Self::AddSlowProperty(this, key, value);
            JsonParser_NamedPropertyIterator::<u8>::Advance(it);
        }
        // Slow path: define remaining named properties.
        while !JsonParser_NamedPropertyIterator::<u8>::Done(it) {
            let key = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                JsonParser_NamedPropertyIterator::<u8>::internal_GetKey_Handle_String__cd631(
                    it,
                    Handle::<String_>::new(),
                ),
            );
            let value = JsonParser_NamedPropertyIterator::<u8>::GetValue(it, false);
            Self::AddSlowProperty(this, key, value);
            JsonParser_NamedPropertyIterator::<u8>::Advance(it);
        }
        (*this).object_
    }

    #[inline(always)]
    pub unsafe fn internal_BuildFromIterator_NamedPropertyIterator_ref_NamedPropertyIterator_ref_MaybeDirectHandle_Fix_8d966(
        this: *mut Self,
        it: *mut JsonParser_NamedPropertyIterator<u16>,
        maybe_elements: MaybeDirectHandle<FixedArrayBase>,
    ) -> Handle<JSObject> {
        (*this).may_have_duplicate_keys_ = kMayHaveDuplicateKeys;
        let mut failed_property_add_key = DirectHandle::<InternalizedString>::new();
        while !JsonParser_NamedPropertyIterator::<u16>::Done(it) {
            let mut property_key = DirectHandle::<InternalizedString>::new();
            if !Self::TryAddFastPropertyForValue_u16_Lambda_Lambda(
                this,
                JsonParser_NamedPropertyIterator::<u16>::GetKeyChars(it),
                &mut JSDataObjectBuilder_BuildFromIterator_Lambda_123::<*mut JsonParser_NamedPropertyIterator<u16>> {
                    it,
                },
                &mut JSDataObjectBuilder_BuildFromIterator_Lambda_126::<*mut JsonParser_NamedPropertyIterator<u16>> {
                    it,
                },
                &raw mut property_key,
            ) {
                failed_property_add_key = property_key;
                break;
            }
            JsonParser_NamedPropertyIterator::<u16>::Advance(it);
        }
        let mut elements = DirectHandle::<FixedArrayBase>::new();
        if !maybe_elements.internal_ToHandle_T_const_282_87837(&raw mut elements) {
            elements = DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut value_it = JsonParser_NamedPropertyIterator::<u16>::RevisitValues(it);
        Self::CreateAndInitialiseObject_NamedPropertyValueIterator_ref(this, &raw mut value_it, elements);
        if !JsonParser_NamedPropertyIterator::<u16>::Done(it) {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = __Cr_exchange_T_T_42_637ed::<DirectHandle<InternalizedString>>(
                &raw mut failed_property_add_key,
                DirectHandle::<InternalizedString>::new(),
            );
            let value = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                NamedPropertyValueIterator::GetNext(&raw mut value_it),
                (*this).isolate_,
            );
            Self::AddSlowProperty(this, key, value);
            JsonParser_NamedPropertyIterator::<u16>::Advance(it);
        }
        // Slow path: define remaining named properties.
        while !JsonParser_NamedPropertyIterator::<u16>::Done(it) {
            let key = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                JsonParser_NamedPropertyIterator::<u16>::internal_GetKey_Handle_String__707c9(
                    it,
                    Handle::<String_>::new(),
                ),
            );
            let value = JsonParser_NamedPropertyIterator::<u16>::GetValue(it, false);
            Self::AddSlowProperty(this, key, value);
            JsonParser_NamedPropertyIterator::<u16>::Advance(it);
        }
        (*this).object_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataObjectBuilder_BuildFromIterator_Lambda_123<PropertyIterator> {
    pub it: PropertyIterator,
}

impl JSDataObjectBuilder_BuildFromIterator_Lambda_123<*mut JsonParser_NamedPropertyIterator<u8>> {
    #[inline]
    pub unsafe fn internal_call_Handle_InternalizedString_const_f3070(
        this: *const Self,
        expected_key: Handle<InternalizedString>,
    ) -> Handle<InternalizedString> {
        JsonParser_NamedPropertyIterator::<u8>::internal_GetKey_Handle_String__cd631(
            (*this).it,
            Handle::<String_>::new_T_172::<InternalizedString>(expected_key),
        )
    }
}

impl JSDataObjectBuilder_BuildFromIterator_Lambda_123<*mut JsonParser_NamedPropertyIterator<u16>> {
    #[inline]
    pub unsafe fn internal_call_Handle_InternalizedString_const_c7e99(
        this: *const Self,
        expected_key: Handle<InternalizedString>,
    ) -> Handle<InternalizedString> {
        JsonParser_NamedPropertyIterator::<u16>::internal_GetKey_Handle_String__707c9(
            (*this).it,
            Handle::<String_>::new_T_172::<InternalizedString>(expected_key),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDataObjectBuilder_BuildFromIterator_Lambda_126<PropertyIterator> {
    pub it: PropertyIterator,
}

impl<T: Copy> JSDataObjectBuilder_BuildFromIterator_Lambda_126<*mut JsonParser_NamedPropertyIterator<T>> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle<Object> {
        JsonParser_NamedPropertyIterator::<T>::GetValue((*this).it, true)
    }
}

impl JSDataObjectBuilder {
    #[inline(always)]
    pub unsafe fn BuildFromIterator_8e13(
        this: *mut Self,
        it: *mut ObjectBoilerplateDescriptionIterator,
        maybe_elements: MaybeDirectHandle<FixedArrayBase>,
    ) -> Handle<JSObject> {
        (*this).may_have_duplicate_keys_ = ObjectBoilerplateDescriptionIterator::kMayHaveDuplicateKeys;
        while !ObjectBoilerplateDescriptionIterator::Done(it) {
            if !Self::TryAddFastPropertyForValue(
                this,
                DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                    ObjectBoilerplateDescriptionIterator::GetKey(it),
                ),
                DirectHandle::<Object>::internal_new_T_674_f08ef(ObjectBoilerplateDescriptionIterator::GetValue(
                    it, true,
                )),
            ) {
                break;
            }
            ObjectBoilerplateDescriptionIterator::Advance(it);
        }
        let mut elements = DirectHandle::<FixedArrayBase>::new();
        if !maybe_elements.internal_ToHandle_T_const_282_87837(&raw mut elements) {
            elements = DirectHandle::<FixedArrayBase>::internal_new_T_674_84c5b::<FixedArray>(
                FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>
                ),
            );
        }
        let mut value_it = ObjectBoilerplateDescriptionIterator::RevisitValues(it);
        Self::CreateAndInitialiseObject_RevisitValueIterator_ref(this, &raw mut value_it, elements);
        if !ObjectBoilerplateDescriptionIterator::Done(it) {
            // If we're not yet done, we must have failed to add a property.
            // This property's value will be in the value iterator, so get it from
            // there rather than it.GetValue().
            let key = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                ObjectBoilerplateDescriptionIterator::GetKey(it),
            );
            let value = Handle::<Object>::new_Tagged_Object_Isolate_ptr(
                ObjectBoilerplateDescriptionIterator_RevisitValueIterator::GetNext(&raw mut value_it),
                (*this).isolate_,
            );
            Self::AddSlowProperty(this, key, value);
            ObjectBoilerplateDescriptionIterator::Advance(it);
        }
        // Slow path: define remaining named properties.
        while !ObjectBoilerplateDescriptionIterator::Done(it) {
            let key = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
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
        key_chars: base_Vector_d161b<u8>,
        get_key: *mut JSDataObjectBuilder_BuildFromIterator_Lambda_123<*mut JsonParser_NamedPropertyIterator<u8>>,
        get_value: *mut JSDataObjectBuilder_BuildFromIterator_Lambda_126<*mut JsonParser_NamedPropertyIterator<u8>>,
        out_key: *mut DirectHandle<InternalizedString>,
    ) -> bool {
        // The fast path is only valid as long as we haven't allocated an object
        // yet.
        let previous_map = (*this).map_;
        let existing_map_found = Self::TryFastTransitionToPropertyKey_u8_Lambda_ref(this, key_chars, get_key, out_key);
        // Unconditionally get the value after getting the transition result.
        let value =
            DirectHandle::<Object>::internal_new_T_674_f08ef(JSDataObjectBuilder_BuildFromIterator_Lambda_126::<
                *mut JsonParser_NamedPropertyIterator<u8>,
            >::call(get_value));
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if Map::is_deprecated((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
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
        key_chars: base_Vector_d161b<u16>,
        get_key: *mut JSDataObjectBuilder_BuildFromIterator_Lambda_123<*mut JsonParser_NamedPropertyIterator<u16>>,
        get_value: *mut JSDataObjectBuilder_BuildFromIterator_Lambda_126<*mut JsonParser_NamedPropertyIterator<u16>>,
        out_key: *mut DirectHandle<InternalizedString>,
    ) -> bool {
        // The fast path is only valid as long as we haven't allocated an object
        // yet.
        let previous_map = (*this).map_;
        let existing_map_found = Self::TryFastTransitionToPropertyKey_u16_Lambda_ref(this, key_chars, get_key, out_key);
        // Unconditionally get the value after getting the transition result.
        let value =
            DirectHandle::<Object>::internal_new_T_674_f08ef(JSDataObjectBuilder_BuildFromIterator_Lambda_126::<
                *mut JsonParser_NamedPropertyIterator<u16>,
            >::call(get_value));
        if existing_map_found {
            // We found a map with a field for our value -- now make sure that field
            // is compatible with our value.
            if Map::is_deprecated((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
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
        key: DirectHandle<InternalizedString>,
        value: DirectHandle<Object>,
    ) -> bool {
        if Map::is_deprecated((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // Normally previous TryAddFastPropertyForValue wouldn't allow a deprecated
            // map to reach here. However, we could get a deprecated map here if the
            // property iterator's GetKey/GetValue calls deprecated the map (e.g.
            // through recursive object literal building).
            let new_map = Map::Update((*this).isolate_, (*this).map_);
            // The migration target could be a dictionary map -- we can't rewind to a
            // previous map here like we do in the GetValueFunction version of this
            // function, or like in TryAddFastPropertyTransitionForValue, so we just
            // have to bail out and force CreateAndInitialiseObject deal with it.
            if Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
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
            if Map::is_deprecated((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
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
        elements: DirectHandle<FixedArrayBase>,
    ) {
        let mut needs_migration = false;
        if Map::is_deprecated((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // We could get a deprecated map here if a GetKey/GetValue deprecated the
            // existing map_. We ideally don't want to create deprecated objects and
            // then migrate them, so update the map first.
            let new_map = Map::Update((*this).isolate_, (*this).map_);
            if (*this).current_property_index_ > 0
                && Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            {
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
        // We've created a map for the first `i` property stack values (which might
        // be all of them). We need to write these properties to a newly allocated
        // object.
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
        if Map::is_dictionary_map((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // It's only safe to emit a dictionary map when we've not set up any
            // properties, as the caller assumes it can set up the first N properties
            // as fast data properties.
            let object = Factory::NewSlowJSObjectFromMap_i32(
                Isolate::factory((*this).isolate_),
                (*this).map_,
                (*this).expected_property_count_,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            JSObject::set_elements(
                object.internal_op_arrow_const_e867b().op_arrow(),
                elements.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            (*this).object_ = object;
            return;
        }
        // The map should have as many own descriptors as the number of properties
        // we've created so far...
        // ... and all of those properties should be in-object data properties.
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
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
        );
        {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let raw_object = object.internal_op_deref_const_a21ff();
            JSObject::set_elements(
                raw_object.op_arrow(),
                elements.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            let descriptors =
                Map::instance_descriptors(HeapObject::map(raw_object.op_arrow() as *const HeapObject).op_arrow());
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
                if (*this).heap_number_mode_ != Self::kHeapNumbersGuaranteedUniquelyOwned || IsSmi_Tagged_Object(value)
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
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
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
        elements: DirectHandle<FixedArrayBase>,
    ) {
        let mut needs_migration = false;
        if Map::is_deprecated((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // We could get a deprecated map here if a GetKey/GetValue deprecated the
            // existing map_. We ideally don't want to create deprecated objects and
            // then migrate them, so update the map first.
            let new_map = Map::Update((*this).isolate_, (*this).map_);
            if (*this).current_property_index_ > 0
                && Map::is_dictionary_map(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            {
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
        // We've created a map for the first `i` property stack values (which might
        // be all of them). We need to write these properties to a newly allocated
        // object.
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
        if Map::is_dictionary_map((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            // It's only safe to emit a dictionary map when we've not set up any
            // properties, as the caller assumes it can set up the first N properties
            // as fast data properties.
            let object = Factory::NewSlowJSObjectFromMap_i32(
                Isolate::factory((*this).isolate_),
                (*this).map_,
                (*this).expected_property_count_,
                allocation_type::kYoung,
                MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
                new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
            );
            JSObject::set_elements(
                object.internal_op_arrow_const_e867b().op_arrow(),
                elements.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            (*this).object_ = object;
            return;
        }
        // The map should have as many own descriptors as the number of properties
        // we've created so far...
        // ... and all of those properties should be in-object data properties.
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
            MaybeDirectHandle::<AllocationSite>::new_T_259::<AllocationSite>(DirectHandle::<AllocationSite>::null()),
            new_js_object_type::kNoEmbedderFieldsAndNoApiWrapper,
        );
        {
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let raw_object = object.internal_op_deref_const_a21ff();
            JSObject::set_elements(
                raw_object.op_arrow(),
                elements.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            let descriptors =
                Map::instance_descriptors(HeapObject::map(raw_object.op_arrow() as *const HeapObject).op_arrow());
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
                if (*this).heap_number_mode_ != Self::kHeapNumbersGuaranteedUniquelyOwned || IsSmi_Tagged_Object(value)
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
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(object),
                Map::Update((*this).isolate_, (*this).map_),
                0,
            );
        }
        (*this).object_ = object;
    }

    #[inline(always)]
    pub unsafe fn TryFastTransitionToPropertyKey_u8_Lambda_ref(
        this: *mut Self,
        key_chars: base_Vector_d161b<u8>,
        get_key: *mut JSDataObjectBuilder_BuildFromIterator_Lambda_123<*mut JsonParser_NamedPropertyIterator<u8>>,
        out_key: *mut DirectHandle<InternalizedString>,
    ) -> bool {
        let mut expected_key = Handle::<InternalizedString>::new();
        let mut target_map = DirectHandle::<Map>::new();
        let descriptor_index = InternalIndex::new((*this).current_property_index_ as usize);
        if Self::IsOnExpectedFinalMapFastPath(this) {
            expected_key = internal_handle_T_Isolate_ptr_72_3c72b::<InternalizedString>(
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, InternalizedString>(
                    DescriptorArray::GetKey(
                        Map::instance_descriptors(
                            (*this).expected_final_map_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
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
            let mut transitions =
                TransitionsAccessor::new((*this).isolate_, (*this).map_.internal_op_deref_const_6bcd5(), false);
            let expected_transition = TransitionsAccessor::ExpectedTransition_u8(&raw mut transitions, key_chars);
            if !expected_transition.first.base.is_null() {
                // Directly read out the target while reading out the key, otherwise it
                // might die if `get_key` can allocate.
                target_map = DirectHandle::<Map>::internal_new_T_674_f08ef(expected_transition.second);
                *out_key = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<String_, InternalizedString>(
                        expected_transition.first,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                // We were successful and we are done.
                (*this).map_ = target_map;
                return true;
            }
        }
        *out_key = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(JSDataObjectBuilder_BuildFromIterator_Lambda_123::<*mut JsonParser_NamedPropertyIterator<u8>>::internal_call_Handle_InternalizedString_const_f3070(get_key, expected_key));
        let key = DirectHandle::<String_>::new_T_669::<InternalizedString>(*out_key);
        if key.is_identical_to::<InternalizedString>(expected_key) {
            // We were successful and we are done.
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
            &mut TransitionsAccessor::new((*this).isolate_, (*this).map_.internal_op_deref_const_6bcd5(), false),
            key,
        );
        if !maybe_target.internal_ToHandle_T_const_35_257d1(&raw mut target_map) {
            return false;
        }
        (*this).map_ = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn TryFastTransitionToPropertyKey_u16_Lambda_ref(
        this: *mut Self,
        key_chars: base_Vector_d161b<u16>,
        get_key: *mut JSDataObjectBuilder_BuildFromIterator_Lambda_123<*mut JsonParser_NamedPropertyIterator<u16>>,
        out_key: *mut DirectHandle<InternalizedString>,
    ) -> bool {
        let mut expected_key = Handle::<InternalizedString>::new();
        let mut target_map = DirectHandle::<Map>::new();
        let descriptor_index = InternalIndex::new((*this).current_property_index_ as usize);
        if Self::IsOnExpectedFinalMapFastPath(this) {
            expected_key = internal_handle_T_Isolate_ptr_72_3c72b::<InternalizedString>(
                internal_Cast_T_SourceLocation_520_d1ea1::<Name, InternalizedString>(
                    DescriptorArray::GetKey(
                        Map::instance_descriptors(
                            (*this).expected_final_map_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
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
            let mut transitions =
                TransitionsAccessor::new((*this).isolate_, (*this).map_.internal_op_deref_const_6bcd5(), false);
            let expected_transition = TransitionsAccessor::ExpectedTransition_u16(&raw mut transitions, key_chars);
            if !expected_transition.first.base.is_null() {
                // Directly read out the target while reading out the key, otherwise it
                // might die if `get_key` can allocate.
                target_map = DirectHandle::<Map>::internal_new_T_674_f08ef(expected_transition.second);
                *out_key = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(
                    internal_Cast_T_SourceLocation_520_d4b93::<String_, InternalizedString>(
                        expected_transition.first,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
                // We were successful and we are done.
                (*this).map_ = target_map;
                return true;
            }
        }
        *out_key = DirectHandle::<InternalizedString>::internal_new_T_674_f08ef(JSDataObjectBuilder_BuildFromIterator_Lambda_123::<*mut JsonParser_NamedPropertyIterator<u16>>::internal_call_Handle_InternalizedString_const_c7e99(get_key, expected_key));
        let key = DirectHandle::<String_>::new_T_669::<InternalizedString>(*out_key);
        if key.is_identical_to::<InternalizedString>(expected_key) {
            // We were successful and we are done.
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
            &mut TransitionsAccessor::new((*this).isolate_, (*this).map_.internal_op_deref_const_6bcd5(), false),
            key,
        );
        if !maybe_target.internal_ToHandle_T_const_35_257d1(&raw mut target_map) {
            return false;
        }
        (*this).map_ = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn TryFastTransitionToPropertyKey(this: *mut Self, key: DirectHandle<InternalizedString>) -> bool {
        let mut expected_key = internal_Tagged_c3d49::<InternalizedString, Tagged_HeapObject>::new();
        let mut target_map = DirectHandle::<Map>::new();
        let descriptor_index = InternalIndex::new((*this).current_property_index_ as usize);
        if Self::IsOnExpectedFinalMapFastPath(this) {
            expected_key = internal_Cast_T_SourceLocation_520_d1ea1::<Name, InternalizedString>(
                DescriptorArray::GetKey(
                    Map::instance_descriptors(
                        (*this).expected_final_map_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    )
                    .op_arrow(),
                    descriptor_index,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            target_map = (*this).expected_final_map_;
        }
        if !expected_key.base.is_null()
            && String_::Equals(
                key.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const String_,
                internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                    expected_key,
                ),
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
            &mut TransitionsAccessor::new((*this).isolate_, (*this).map_.internal_op_deref_const_6bcd5(), false),
            DirectHandle::<String_>::new_T_669::<InternalizedString>(key),
        );
        if !maybe_target.internal_ToHandle_T_const_35_257d1(&raw mut target_map) {
            return false;
        }
        (*this).map_ = target_map;
        true
    }

    #[inline(always)]
    pub unsafe fn TryAddFastPropertyTransitionForValue(
        this: *mut Self,
        key: DirectHandle<InternalizedString>,
        value: DirectHandle<Object>,
    ) -> bool {
        if (*this).may_have_duplicate_keys_ {
            let descriptors =
                Map::instance_descriptors((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let descriptor_number = DescriptorArray::SearchWithCache(
                descriptors.op_arrow(),
                (*this).isolate_,
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                    key.internal_op_deref_const_6bcd5(),
                ),
                (*this).map_.internal_op_deref_const_6bcd5(),
            );
            if descriptor_number.is_found() {
                return false;
            }
        }
        if !TransitionsAccessor::CanHaveMoreTransitions((*this).isolate_, (*this).map_) {
            return false;
        }
        let representation = Object::OptimalRepresentation(value.internal_op_deref_const_1a7e3());
        let type_ = Object::OptimalType(value.internal_op_deref_const_1a7e3(), (*this).isolate_, representation);
        let maybe_map = Map::CopyWithField(
            (*this).isolate_,
            (*this).map_,
            DirectHandle::<Name>::new_T_669::<InternalizedString>(key),
            type_,
            NONE,
            property_constness::kConst,
            representation,
            INSERT_TRANSITION,
        );
        let mut next_map = DirectHandle::<Map>::new();
        if !maybe_map.internal_ToHandle_T_const_35_257d1(&raw mut next_map) {
            return false;
        }
        if Map::is_dictionary_map(next_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
        if Map::is_deprecated(next_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            next_map = Map::Update((*this).isolate_, next_map);
            // If the migration target is a dictionary map, bail out so that we still
            // have a fast map (otherwise we'd lose its keys, since we don't persist
            // them anywhere else).
            if Map::is_dictionary_map(next_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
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
    pub unsafe fn TryGeneralizeFieldToValue(this: *mut Self, value: DirectHandle<Object>) -> bool {
        let descriptor_index = InternalIndex::new((*this).current_property_index_ as usize);
        let current_details = DescriptorArray::GetDetails(
            Map::instance_descriptors((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            descriptor_index,
        );
        let expected_representation = current_details.representation();
        if !Object::FitsRepresentation(value.internal_op_deref_const_1a7e3(), expected_representation, true) {
            if IsUninitializedHole(value.internal_op_deref_const_1a7e3()) {
                if expected_representation.IsDouble() {
                    // Value is uninitialized, so we'll unconditionally need a new box for
                    // double fields.
                    Self::RegisterFieldNeedsFreshHeapNumber(this);
                }
                return true;
            }
            let mut representation = Object::OptimalRepresentation(value.internal_op_deref_const_1a7e3());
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
                rt::local!(mu, MapUpdater);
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
                if Map::is_dictionary_map(new_map.internal_op_arrow_const_e867b().op_arrow()) {
                    return false;
                }
                (*this).map_ = DirectHandle::<Map>::internal_new_T_674_f08ef(new_map);
                if representation.IsDouble() {
                    Self::RegisterFieldNeedsFreshHeapNumber_DirectHandle_Object(this, value);
                }
            } else {
                // Do the in-place reconfiguration.
                let value_type =
                    Object::OptimalType(value.internal_op_deref_const_1a7e3(), (*this).isolate_, representation);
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
                    Map::instance_descriptors((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                        .op_arrow(),
                    descriptor_index,
                ),
                value,
            )
        {
            let value_type =
                Object::OptimalType(value.internal_op_deref_const_1a7e3(), (*this).isolate_, expected_representation);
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
    pub unsafe fn RegisterFieldNeedsFreshHeapNumber_DirectHandle_Object(this: *mut Self, value: DirectHandle<Object>) {
        // We need to allocate a new HeapNumber for double representation fields if
        // the HeapNumber values is not guaranteed to be uniquely owned by this
        // object (and therefore can't be made mutable), or if the value is a Smi
        // and there is no HeapNumber box for this value yet at all.
        if (*this).heap_number_mode_ == Self::kHeapNumbersGuaranteedUniquelyOwned
            && !IsSmi_Tagged_Object(value.internal_op_deref_const_1a7e3())
        {
            return;
        }
        (*this).extra_heap_numbers_needed_ = (*this).extra_heap_numbers_needed_.wrapping_add(1);
    }

    #[inline(always)]
    pub unsafe fn RecalculateExtraHeapNumbersNeeded(this: *mut Self) {
        (*this).extra_heap_numbers_needed_ = 0;
        let map_descriptors =
            Map::instance_descriptors((*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow());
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
        expected_final_map: DirectHandle<Map>,
        heap_number_mode: JSDataObjectBuilder_HeapNumberMode,
    ) {
        (*this).isolate_ = isolate;
        (*this).elements_kind_ = elements_kind;
        (*this).expected_property_count_ = expected_named_properties;
        (*this).heap_number_mode_ = heap_number_mode;
        (*this).may_have_duplicate_keys_ = true;
        (*this).map_ = DirectHandle::<Map>::new();
        (*this).current_property_index_ = 0;
        (*this).extra_heap_numbers_needed_ = 0;
        (*this).object_ = Handle::<JSObject>::new();
        (*this).expected_final_map_ = expected_final_map;
        (*this).property_count_in_expected_final_map_ = 0;
        if !Self::TryInitializeMapFromExpectedFinalMap(this) {
            Self::InitializeMapFromZero(this);
        }
    }

    pub unsafe fn AddSlowProperty(this: *mut Self, key: DirectHandle<InternalizedString>, value: Handle<Object>) {
        rt::local!(it, LookupIterator);
        LookupIterator::internal_ctor_Isolate_ptr_DirectHandle_JSAny_DirectHandle_Nam_8d631(
            it,
            (*this).isolate_,
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>((*this).object_),
            DirectHandle::<Name>::new_T_669::<InternalizedString>(key),
            DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSObject>((*this).object_),
            LookupIterator::OWN,
        );
        JSObject::DefineOwnPropertyIgnoreAttributes_Object_Handle(
            it,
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
        if Map::elements_kind((*this).expected_final_map_.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            != (*this).elements_kind_
        {
            return false;
        }
        let property_count_in_expected_final_map = Map::NumberOfOwnDescriptors(
            (*this).expected_final_map_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        );
        if property_count_in_expected_final_map < (*this).expected_property_count_ {
            return false;
        }
        (*this).map_ = (*this).expected_final_map_;
        (*this).property_count_in_expected_final_map_ = property_count_in_expected_final_map;
        true
    }

    pub unsafe fn InitializeMapFromZero(this: *mut Self) {
        // Must be called before any properties are registered.
        (*this).map_ = DirectHandle::<Map>::internal_new_T_674_f08ef(Factory::ObjectLiteralMapFromCache(
            Isolate::factory((*this).isolate_),
            DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context((*this).isolate_)),
            (*this).expected_property_count_,
        ));
        if (*this).elements_kind_ == DICTIONARY_ELEMENTS {
            (*this).map_ = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::AsElementsKind(
                (*this).isolate_,
                (*this).map_,
                (*this).elements_kind_,
            ));
        }
    }

    pub unsafe fn RewindExpectedFinalMapFastPathToBeforeCurrent(this: *mut Self) {
        if (*this).current_property_index_ == 0 {
            Self::InitializeMapFromZero(this);
        }
        if (*this).current_property_index_ == 0 {
            return;
        }
        (*this).map_ = DirectHandle::<Map>::internal_new_T_674_f08ef(internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Map::FindFieldOwner(
                (*this).map_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                InternalIndex::new((*this).current_property_index_.wrapping_sub(1) as usize),
            ),
            (*this).isolate_,
        ));
    }

    pub unsafe fn RewindExpectedFinalMapFastPathToIncludeCurrent(this: *mut Self) {
        (*this).map_ = DirectHandle::<Map>::internal_new_T_674_f08ef(internal_handle_T_Isolate_ptr_72_3c72b::<Map>(
            Map::FindFieldOwner(
                (*this).expected_final_map_.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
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
    pub map_: DirectHandle<Map>,
    pub current_property_index_: i32,
    pub extra_heap_numbers_needed_: u32,
    pub object_: Handle<JSObject>,
    pub expected_final_map_: DirectHandle<Map>,
    pub property_count_in_expected_final_map_: i32,
}

/// HeapNumberMode determines whether incoming HeapNumber values will be
/// guaranteed to be uniquely owned by this object, and therefore can be used
/// directly as mutable HeapNumbers for double representation fields.
pub type JSDataObjectBuilder_HeapNumberMode = u32;
impl JSDataObjectBuilder {
    pub const kNormalHeapNumbers: JSDataObjectBuilder_HeapNumberMode = 0;
    pub const kHeapNumbersGuaranteedUniquelyOwned: JSDataObjectBuilder_HeapNumberMode = 1;
}
