// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/descriptor-array-inl.h, src/objects/descriptor-array.h

use crate::lib::__atomic::atomic::{__Cr_atomic_d82f7, __atomic_base_u16_0, atomic_u16, atomic_u32};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{
    RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, kRelaxedLoad, kRelaxedStore, kTaggedSize,
};
#[cfg(feature = "metagen")]
use crate::src::objects::lookup_table::LookupTable_10;
#[cfg(feature = "v8")]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
use crate::lib::__atomic::atomic::__Cr___atomic_base_Flags_0_a245a;
#[cfg(feature = "v8")]
use crate::src::base::bit_field::{BitField_FastIterableState_0_2, base_kShift_185f4};
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::{CmpEQImpl_0611, CmpLTImpl_i32_i16};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::objects::bit_field_group::BitFieldGroup;
#[cfg(feature = "v8")]
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_16ead, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_82c5b, internal_UncheckedCast_T_244_7bf55,
};
#[cfg(feature = "v8")]
use crate::src::objects::compressed_slots::CompressedObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::field_type::FieldType;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
#[cfg(feature = "v8")]
use crate::src::objects::internal_index::InternalIndex;
#[cfg(feature = "v8")]
use crate::src::objects::lookup_cache::DescriptorLookupCache;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::property::Descriptor;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::PropertyDetails;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::Struct;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{
    Tagged_MaybeObject, Tagged_Object, Tagged_Union_Name_Undefined, Tagged_Union_Smi_Undefined, internal_Tagged_c3d49,
};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_field::{TaggedMember, TaggedMember_Union_Name_Undefined, TaggedMember_Union_Smi_Undefined};
#[cfg(feature = "v8")]
use crate::src::objects::union::{MaybeObject, Union_Smi_HeapNumber_0d75, internal_Union_e13b5};
use rt::offset_of;

#[cfg(feature = "v8")]
impl EnumCache {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        keys: internal_Tagged_c3d49<FixedArray>,
        indices: internal_Tagged_c3d49<FixedArray>,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).enum_cache_map());
        <TaggedMember<FixedArray>>::internal_ctor_AllocationWitness_ref_T_b078b(&raw mut (*this).keys_, witness, keys);
        <TaggedMember<FixedArray>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).indices_,
            witness,
            indices,
        );
    }

    #[inline]
    pub unsafe fn keys(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        (*this).keys_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_keys(this: *mut Self, value: internal_Tagged_c3d49<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).keys_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn indices(this: *const Self) -> internal_Tagged_c3d49<FixedArray> {
        (*this).indices_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_indices(this: *mut Self, value: internal_Tagged_c3d49<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).indices_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

#[cfg(feature = "v8")]
impl DescriptorArray {
    #[inline]
    pub unsafe fn number_of_all_descriptors(this: *const Self) -> i16 {
        __atomic_base_u16_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).number_of_all_descriptors_.base.base,
            memory_order_acquire,
        ) as i16
    }

    #[inline]
    pub unsafe fn set_number_of_all_descriptors(this: *mut Self, value: i16, p2: ReleaseStoreTag) {
        __atomic_base_u16_0::store(
            &raw mut (*this).number_of_all_descriptors_.base.base,
            value as u16,
            memory_order_release,
        );
    }

    #[inline]
    pub unsafe fn number_of_descriptors(this: *const Self) -> i16 {
        __atomic_base_u16_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).number_of_descriptors_.base.base,
            memory_order_relaxed,
        ) as i16
    }

    #[inline]
    pub unsafe fn set_number_of_descriptors(this: *mut Self, value: i16) {
        __atomic_base_u16_0::store(
            &raw mut (*this).number_of_descriptors_.base.base,
            value as u16,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> DescriptorArray_Flags {
        __Cr___atomic_base_Flags_0_a245a::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).flags_.base,
            memory_order_relaxed,
        )
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: DescriptorArray_Flags, p2: RelaxedStoreTag) {
        __Cr___atomic_base_Flags_0_a245a::store(&raw mut (*this).flags_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn number_of_slack_descriptors(this: *const Self) -> i16 {
        Self::number_of_all_descriptors(this).wrapping_sub(Self::number_of_descriptors(this))
    }

    #[inline]
    pub unsafe fn enum_cache(this: *const Self) -> internal_Tagged_c3d49<EnumCache> {
        (*this).enum_cache_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_enum_cache(this: *mut Self, value: internal_Tagged_c3d49<EnumCache>, mode: WriteBarrierMode) {
        <TaggedMember<EnumCache>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).enum_cache_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn fast_iterable(this: *const Self) -> DescriptorArray_FastIterableState {
        Self::flags(this, kRelaxedLoad).fast_iterable()
    }

    #[inline]
    pub unsafe fn set_fast_iterable(this: *mut Self, value: DescriptorArray_FastIterableState) {
        Self::set_flags(this, Self::flags(this, kRelaxedLoad).with_fast_iterable(value), kRelaxedStore);
    }

    #[inline]
    pub unsafe fn set_fast_iterable_if(
        this: *mut Self,
        new_value: DescriptorArray_FastIterableState,
        if_value: DescriptorArray_FastIterableState,
    ) {
        let f = Self::flags(this, kRelaxedLoad);
        if f.fast_iterable() == if_value {
            Self::set_flags(this, f.with_fast_iterable(new_value), kRelaxedStore);
        }
    }

    #[inline]
    pub unsafe fn CopyEnumCacheFrom(this: *mut Self, array: internal_Tagged_c3d49<Self>) {
        Self::set_enum_cache(this, Self::enum_cache(array.op_arrow()), UPDATE_WRITE_BARRIER);
    }

    /// Search the instance descriptors for given name. {concurrent_search} signals
    /// if we are doing the search on a background thread. If so, we will sacrifice
    /// speed for thread-safety.
    #[inline(always)]
    pub unsafe fn Search(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name>,
        valid_descriptors: i32,
        concurrent_search: bool,
    ) -> InternalIndex {
        if valid_descriptors == 0 {
            return InternalIndex::NotFound();
        }
        if valid_descriptors <= Self::kMaxElementsForLinearSearch || concurrent_search {
            return Self::LinearSearch(this, name, valid_descriptors);
        }
        Self::BinarySearch(this, name, valid_descriptors)
    }

    #[inline(always)]
    pub unsafe fn BinarySearch(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name>,
        valid_descriptors: i32,
    ) -> InternalIndex {
        // We have to binary search all descriptors, not just valid ones, since the
        // binary search ordering is across all descriptors.
        let end = Self::number_of_descriptors(this) as i32;
        // Binary search must not be used for small number of descriptors since
        // the descriptor array is not sorted yet.
        let hash = Name::hash(name.op_arrow());
        // Find the first descriptor whose key's hash is greater-than-or-equal-to the
        // search hash.
        let mut low: i32 = 0;
        let mut high = end;
        while low < high {
            let mid = low.wrapping_add(high.wrapping_sub(low) / 2);
            if Name::hash(Self::GetSortedKey(this, mid).op_arrow()) < hash {
                low = mid.wrapping_add(1);
            } else {
                high = mid;
            }
        }
        let mut number = low;
        // There may have been hash collisions, so search for the name from the first
        // index until the first non-matching hash.
        while number < end {
            let index = InternalIndex::new(Self::GetSortedKeyIndex(this, number) as usize);
            let entry = Self::GetKey(this, index);
            if entry.base.base.op_eq::<1>(name.base.base) {
                // If we found the entry, but it's outside the owned descriptors of the
                // caller, return not found.
                if index.as_int() >= valid_descriptors {
                    return InternalIndex::NotFound();
                }
                return index;
            }
            if Name::hash(entry.op_arrow()) != hash {
                return InternalIndex::NotFound();
            }
            number += 1;
        }
        InternalIndex::NotFound()
    }

    pub unsafe fn LinearSearch(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name>,
        valid_descriptors: i32,
    ) -> InternalIndex {
        let (entries, count, key) = (
            (this as usize).wrapping_add(ENTRIES),
            valid_descriptors as usize,
            rt::bit_cast::<internal_Tagged_c3d49<Name>, usize>(name) as u32,
        );
        let mut number: usize = 0;
        if can_search(entries, count) && count != 0 {
            number = search(entries, count, key);
        } else {
            while number < count && *(entries.wrapping_add(ENTRY.wrapping_mul(number)) as *const u32) != key {
                number = number.wrapping_add(1);
            }
        }
        if number < count { rt::bit_cast::<usize, InternalIndex>(number) } else { InternalIndex::NotFound() }
    }

    #[inline(always)]
    pub unsafe fn Search_Tagged_Map(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name>,
        map: internal_Tagged_c3d49<Map>,
        concurrent_search: bool,
    ) -> InternalIndex {
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        if number_of_own_descriptors == 0 {
            return InternalIndex::NotFound();
        }
        Self::Search(this, name, number_of_own_descriptors, concurrent_search)
    }

    /// As the above, but uses DescriptorLookupCache and updates it when
    /// necessary.
    #[inline(always)]
    pub unsafe fn SearchWithCache(
        this: *mut Self,
        isolate: *mut Isolate,
        name: internal_Tagged_c3d49<Name>,
        map: internal_Tagged_c3d49<Map>,
    ) -> InternalIndex {
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        if number_of_own_descriptors == 0 {
            return InternalIndex::NotFound();
        }
        let cache = Isolate::descriptor_lookup_cache(isolate);
        let mut number = DescriptorLookupCache::Lookup(cache, map, name);
        if number == DescriptorLookupCache::kAbsent {
            let result = Self::Search(this, name, number_of_own_descriptors, false);
            number = if result.is_found() { result.as_int() } else { Self::kNotFound };
            DescriptorLookupCache::Update(cache, map, name, number);
        }
        if number == Self::kNotFound {
            return InternalIndex::NotFound();
        }
        InternalIndex::new(number as usize)
    }

    #[inline]
    pub unsafe fn GetFirstPointerSlot(this: *mut Self) -> CompressedObjectSlot {
        CompressedObjectSlot::new(&raw mut (*this).enum_cache_ as usize)
    }

    #[inline]
    pub unsafe fn GetDescriptorSlot(this: *mut Self, descriptor: i32) -> CompressedObjectSlot {
        // Allow descriptor == number_of_all_descriptors() for computing the slot
        // address that comes after the last descriptor (for iterating).
        CompressedObjectSlot::new(
            (Self::entries(this) as *mut DescriptorArray_Entry).offset(descriptor as isize) as usize
        )
    }

    /// Returns true if given entry is already initialized. Useful in cases
    /// when a heap stats collector might see a half-initialized descriptor.
    #[inline]
    pub unsafe fn IsInitializedDescriptor(this: *const Self, descriptor_number: InternalIndex) -> bool {
        let entry =
            (Self::entries_const(this) as *const DescriptorArray_Entry).offset(descriptor_number.as_int() as isize);
        let is_initialized = !IsUndefined_Tagged_HeapObject(
            TaggedMember_Union_Name_Undefined::internal_Relaxed_Load_const_b762b(&raw const (*entry).key).base,
        );
        is_initialized
    }

    /// Accessors for fetching instance descriptor at descriptor number.
    #[inline]
    pub unsafe fn GetKey(this: *const Self, descriptor_number: InternalIndex) -> internal_Tagged_c3d49<Name> {
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Name, Undefined>, Name>(
            TaggedMember_Union_Name_Undefined::internal_Relaxed_Load_const_b762b(
                &raw const (*(Self::entries_const(this) as *const DescriptorArray_Entry)
                    .offset(descriptor_number.as_int() as isize))
                .key,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetKey(this: *mut Self, descriptor_number: InternalIndex, key: internal_Tagged_c3d49<Name>) {
        TaggedMember_Union_Name_Undefined::Relaxed_Store_Tagged_Union_Name_Undefined(
            &raw mut (*(Self::entries(this) as *mut DescriptorArray_Entry).offset(descriptor_number.as_int() as isize))
                .key,
            this as *mut HeapObject,
            Tagged_Union_Name_Undefined::internal_new_T_674_418ab::<Name>(key),
            UPDATE_WRITE_BARRIER,
        );
        // Conservatively assume that the new key might break fast iteration.
        // If the key was already known to be slow, it will stay slow.
        Self::set_fast_iterable_if(
            this,
            descriptor_array_fast_iterable_state::kUnknown,
            descriptor_array_fast_iterable_state::kJsonFast,
        );
    }

    #[inline]
    pub unsafe fn GetSortedKeyIndex(this: *mut Self, descriptor_number: i32) -> i32 {
        Self::GetDetails(this, InternalIndex::new(descriptor_number as usize)).pointer()
    }

    #[inline]
    pub unsafe fn GetSortedKey(this: *mut Self, descriptor_number: i32) -> internal_Tagged_c3d49<Name> {
        Self::GetKey(this, InternalIndex::new(Self::GetSortedKeyIndex(this, descriptor_number) as usize))
    }

    #[inline]
    pub unsafe fn SetSortedKey(this: *mut Self, descriptor_number: i32, pointer: i32) {
        let details = Self::GetDetails(this, InternalIndex::new(descriptor_number as usize));
        Self::SetDetails(this, InternalIndex::new(descriptor_number as usize), details.set_pointer(pointer));
    }

    #[inline]
    pub unsafe fn GetStrongValue(this: *mut Self, descriptor_number: InternalIndex) -> Tagged_Object {
        internal_Cast_T_SourceLocation_520_82c5b::<MaybeObject>(
            Self::GetValue(this, descriptor_number),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetValue(this: *mut Self, descriptor_number: InternalIndex, value: Tagged_MaybeObject) {
        <TaggedMember<Union_Smi_HeapNumber_0d75>>::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_8192b(
            &raw mut (*(Self::entries(this) as *mut DescriptorArray_Entry).offset(descriptor_number.as_int() as isize))
                .value,
            this as *mut HeapObject,
            internal_UncheckedCast_T_244_7bf55::<MaybeObject, Union_Smi_HeapNumber_0d75>(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetValue(this: *mut Self, descriptor_number: InternalIndex) -> Tagged_MaybeObject {
        Tagged_MaybeObject::internal_new_T_674_85e65::<Union_Smi_HeapNumber_0d75>(<TaggedMember<
            Union_Smi_HeapNumber_0d75,
        >>::internal_Relaxed_Load_const_1c205(
            &raw const (*(Self::entries(this) as *mut DescriptorArray_Entry)
                .offset(descriptor_number.as_int() as isize))
            .value,
        ))
    }

    #[inline]
    pub unsafe fn GetDetails(this: *mut Self, descriptor_number: InternalIndex) -> PropertyDetails {
        PropertyDetails::new_Tagged_Smi(
            internal_Cast_T_SourceLocation_520_16ead::<internal_Union_e13b5<Smi, Undefined>>(
                TaggedMember_Union_Smi_Undefined::internal_Relaxed_Load_const_9bd37(
                    &raw const (*(Self::entries(this) as *mut DescriptorArray_Entry)
                        .offset(descriptor_number.as_int() as isize))
                    .details,
                ),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    #[inline]
    pub unsafe fn SetDetails(this: *mut Self, descriptor_number: InternalIndex, details: PropertyDetails) {
        TaggedMember_Union_Smi_Undefined::internal_Relaxed_Store_HeapObject_ptr_T_WriteBarrierMode_b1fd5(
            &raw mut (*(Self::entries(this) as *mut DescriptorArray_Entry).offset(descriptor_number.as_int() as isize))
                .details,
            this as *mut HeapObject,
            Tagged_Union_Smi_Undefined::internal_new_Tagged_Smi_674_36c61(details.AsSmi()),
            UPDATE_WRITE_BARRIER,
        );
        // Note: fast_iteration depends on PropertyDetails::location().
        // However we don't reset it here as all path either go through SetKey(),
        // which invalidates fast_iteration, or don't change the location
        // (GeneralizeAllFields()).
    }

    #[inline]
    pub unsafe fn GetOffsetInWords(this: *mut Self, descriptor_number: InternalIndex) -> i32 {
        Self::GetDetails(this, descriptor_number).field_offset() as i32
    }

    #[inline]
    pub unsafe fn GetFieldType(
        this: *mut Self,
        descriptor_number: InternalIndex,
    ) -> internal_Tagged_c3d49<FieldType, Tagged_Object> {
        let wrapped_type = Self::GetValue(this, descriptor_number);
        Map::UnwrapFieldType(wrapped_type)
    }

    #[inline]
    pub unsafe fn Set_Tagged_Name(
        this: *mut Self,
        descriptor_number: InternalIndex,
        key: internal_Tagged_c3d49<Name>,
        value: Tagged_MaybeObject,
        details: PropertyDetails,
    ) {
        let _cmp = CmpLTImpl_i32_i16(descriptor_number.as_int(), Self::number_of_descriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_number.as_int() < number_of_descriptors()");
        Self::SetKey(this, descriptor_number, key);
        Self::SetDetails(this, descriptor_number, details);
        Self::SetValue(this, descriptor_number, value);
        // Resetting the fast iterable state is bottlenecked in SetKey().
    }

    /// Accessor for complete descriptor.
    #[inline]
    pub unsafe fn Set(this: *mut Self, descriptor_number: InternalIndex, desc: *mut Descriptor) {
        let key = Descriptor::GetKey(desc).internal_op_deref_const_6bcd5();
        let value = Descriptor::GetValue(desc).op_deref();
        Self::Set_Tagged_Name(this, descriptor_number, key, value, Descriptor::GetDetails(desc));
        // Resetting the fast iterable state is bottlenecked in SetKey().
    }

    /// Transfer a complete descriptor from the src descriptor array to this
    /// descriptor array.
    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, index: InternalIndex, src: internal_Tagged_c3d49<Self>) {
        let details = Self::GetDetails(src.op_arrow(), index);
        Self::Set_Tagged_Name(
            this,
            index,
            Self::GetKey(src.op_arrow(), index),
            Self::GetValue(src.op_arrow(), index),
            details,
        );
    }

    /// Append automatically sets the enumeration index. This should only be used
    /// to add descriptors in bulk at the end, followed by sorting the descriptor
    /// array.
    #[inline]
    pub unsafe fn Append(this: *mut Self, desc: *mut Descriptor) {
        let descriptor_number = Self::number_of_descriptors(this) as i32;
        let new_number_of_descriptors = descriptor_number + 1;
        Self::set_number_of_descriptors(this, new_number_of_descriptors as i16);
        Self::Set(this, InternalIndex::new(descriptor_number as usize), desc);
        // Resetting the fast iterable state is bottlenecked in SetKey().
        if new_number_of_descriptors <= Self::kMaxElementsForLinearSearch {
            // Ensure there are no name collisions.
            let _cmp = CmpEQImpl_0611(
                Self::LinearSearch(this, Descriptor::GetKey(desc).internal_op_deref_const_6bcd5(), descriptor_number),
                InternalIndex::NotFound(),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"LinearSearch(*desc->GetKey(), descriptor_number) == InternalIndex::NotFound()"
            );
            return;
        }
        let desc_hash = Name::hash(Descriptor::GetKey(desc).op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if new_number_of_descriptors == Self::kMaxElementsForLinearSearch + 1 {
            // Sort descriptors as we've just crossed the unsorted-sorted boundary.
            Self::SortImpl(this, new_number_of_descriptors);
            Self::CheckNameCollisionDuringInsertion(this, desc, desc_hash, Descriptor::GetSortedKeyIndex(desc));
            return;
        }
        // Hash value can't be zero, see String::ComputeAndSetHash()
        let mut collision_hash: u32 = 0;
        let mut insertion = descriptor_number;
        while insertion > 0 {
            let key = Self::GetSortedKey(this, insertion - 1);
            collision_hash = Name::hash(key.op_arrow());
            if collision_hash <= desc_hash {
                break;
            }
            Self::SetSortedKey(this, insertion, Self::GetSortedKeyIndex(this, insertion - 1));
            insertion -= 1;
        }
        Self::SetSortedKey(this, insertion, descriptor_number);
        if collision_hash != desc_hash {
            return;
        }
        Self::CheckNameCollisionDuringInsertion(this, desc, desc_hash, insertion);
    }

    /// Sort the instance descriptors by the hash codes of their keys or build
    /// the lookup table if the descriptor array is bigger than the linear
    /// lookup limit.
    /// TODO(572302954): rename to BuildLookupTable().
    #[inline]
    pub unsafe fn Sort(this: *mut Self) {
        let len = Self::number_of_descriptors(this) as i32;
        // Sorting matters only for binary search.
        if len <= Self::kMaxElementsForLinearSearch {
            return;
        }
        Self::SortImpl(this, len);
    }

    /// Swap first and second descriptor.
    #[inline]
    pub unsafe fn SwapSortedKeys(this: *mut Self, first: i32, second: i32) {
        let first_key = Self::GetSortedKeyIndex(this, first);
        Self::SetSortedKey(this, first, Self::GetSortedKeyIndex(this, second));
        Self::SetSortedKey(this, second, first_key);
    }
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumCache {
    pub base: Struct,
    pub keys_: TaggedMember<FixedArray>,
    pub indices_: TaggedMember<FixedArray>,
}

#[cfg(feature = "metagen")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupTable {
    pub base: LookupTable_10,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArray {
    pub base: HeapObject,
    pub number_of_all_descriptors_: atomic_u16,
    pub number_of_descriptors_: atomic_u16,
    pub flags_: __Cr_atomic_d82f7<DescriptorArray_Flags, __Cr___atomic_base_Flags_0_a245a>,
    pub enum_cache_: TaggedMember<EnumCache>,
    pub flexible_array_member_data_: [DescriptorArray_Entry; 0],
}

#[cfg(feature = "v8")]
impl DescriptorArray {
    /// Do linear search for small arrays, and for searches in the background
    /// thread.
    pub const kMaxElementsForLinearSearch: i32 = 32;
}

pub type DescriptorArray_FastIterableState = u8;
pub mod descriptor_array_fast_iterable_state {
    /// Descriptors are JSON fast iterable, iff all of the following conditions
    /// are met:
    /// - No key is a symbol.
    /// - All keys are enumberable.
    /// - All keys are one-byte and don't contain any character that requires
    ///   escaping.
    /// - All properties are located in field.
    pub const kJsonFast: u8 = 0;
    pub const kJsonSlow: u8 = 1;
    pub const kUnknown: u8 = 3;
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArray_Flags {
    pub base: BitFieldGroup<DescriptorArray_Flags, u32>,
}

#[cfg(feature = "v8")]
impl DescriptorArray_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::internal_new_19a1f() } }

    #[inline]
    pub unsafe fn fast_iterable(self) -> DescriptorArray_FastIterableState {
        self.base.internal_get_const_64_83407::<0, 2, { BitField_FastIterableState_0_2::base_kMask_1152d }, { base_kShift_185f4 }>()
    }

    #[inline]
    pub unsafe fn with_fast_iterable(self, value: DescriptorArray_FastIterableState) -> Self {
        self.base.with_BitField_FastIterableState_0_2(value)
    }
}

#[cfg(feature = "v8")]
impl DescriptorArray {
    /// Constant for denoting key was not found.
    pub const kNotFound: i32 = -1;

    /// Layout of descriptor.
    /// Naming is consistent with Dictionary classes for easy templating.
    pub const kEntryKeyIndex: i32 = 0;

    pub const kEntryDetailsIndex: i32 = 1;

    pub const kEntryValueIndex: i32 = 2;

    pub const kEntrySize: i32 = 3;

    pub const kEntryKeyOffset: i32 = Self::kEntryKeyIndex * kTaggedSize;

    pub const kEntryDetailsOffset: i32 = Self::kEntryDetailsIndex * kTaggedSize;

    pub const kEntryValueOffset: i32 = Self::kEntryValueIndex * kTaggedSize;

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ToDetailsIndex(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::kEntrySize).wrapping_add(Self::kEntryDetailsIndex)
    }

    /// Conversion from descriptor number to array indices.
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ToKeyIndex(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::kEntrySize) + Self::kEntryKeyIndex
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ToValueIndex(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::kEntrySize).wrapping_add(Self::kEntryValueIndex)
    }
}

/// A single descriptor tuple (key, details, value). The three fields occupy
/// three adjacent tagged slots, matching the kEntry{Key,Details,Value}Offset
/// constants above. `key` and `details` are always strong after
/// initialization but may be `Undefined` in unused / slack entries;
/// `value` may hold a weak reference to a Map. See the custom
/// BodyDescriptor for GC iteration.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArray_Entry {
    pub key: TaggedMember_Union_Name_Undefined,
    pub details: TaggedMember_Union_Smi_Undefined,
    pub value: TaggedMember<Union_Smi_HeapNumber_0d75>,
}

#[cfg(feature = "v8")]
impl DescriptorArray {
    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const [DescriptorArray_Entry; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut [DescriptorArray_Entry; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

#[cfg(feature = "v8")]
const _: () = assert!(size_of::<DescriptorArray_Entry>() == (DescriptorArray::kEntrySize * kTaggedSize) as usize);

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArray_Entry, key) == DescriptorArray::kEntryKeyOffset as usize);

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArray_Entry, details) == DescriptorArray::kEntryDetailsOffset as usize);

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArray_Entry, value) == DescriptorArray::kEntryValueOffset as usize);

#[cfg(feature = "v8")]
impl DescriptorArray {
    #[cfg(feature = "builtins")]
    pub const kHeaderSize: i32 = 16;

    #[inline]
    pub unsafe fn SizeFor(number_of_all_descriptors: i32) -> i32 {
        Self::OffsetOfDataStart_DescriptorArray()
            .wrapping_add(number_of_all_descriptors.wrapping_mul(Self::kEntrySize).wrapping_mul(kTaggedSize))
    }

    #[inline]
    pub unsafe fn OffsetOfDescriptorAt(descriptor: i32) -> i32 {
        Self::OffsetOfDataStart_DescriptorArray()
            .wrapping_add(descriptor.wrapping_mul(Self::kEntrySize).wrapping_mul(kTaggedSize))
    }
}

const _: () = assert!(size_of::<atomic_u16>() == 2);

const _: () = assert!(align_of::<atomic_u16>() == 2);

const _: () = assert!(size_of::<atomic_u32>() == 4);

const _: () = assert!(align_of::<atomic_u32>() == 4);

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArray, number_of_all_descriptors_) == size_of::<HeapObject>());

#[cfg(feature = "v8")]
const _: () =
    assert!(offset_of!(DescriptorArray, number_of_descriptors_) == size_of::<HeapObject>() + size_of::<u16>());

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArray, flags_) == size_of::<HeapObject>() + 2 * size_of::<u16>());

/// The bytes of a descriptor: key, details and value, a word each. An entry of a NameDictionary has as many, but other ones behind the key.
pub const ENTRY: usize = 12;

#[cfg(feature = "v8")]
const ENTRIES: usize = core::mem::offset_of!(DescriptorArray, flexible_array_member_data_);

/// Where the key is among the first `count` entries that begin at `entries`, or a number that isn't below `count`. Four entries are three vectors, and their keys fall into four
/// different lanes, so one mask shows them all. This reads up to the end of a group of four.
#[inline(always)]
pub unsafe fn search(entries: usize, count: usize, key: u32) -> usize {
    if cfg!(sanitizer) {
        // What lies behind the array may be another thread's, or have no value yet. That doesn't count here, but it would be told.
        let mut i: usize = 0;
        while i < count && *(entries.wrapping_add(ENTRY.wrapping_mul(i)) as *const u32) != key {
            i = i.wrapping_add(1);
        }
        return i;
    }
    let wanted = rt::x86::_mm_set1_epi32(key as i32);
    let mut i: usize = 0;
    loop {
        let at = entries.wrapping_add(ENTRY.wrapping_mul(i));
        let equal = |offset: usize| {
            rt::x86::_mm_cmpeq_epi32(
                rt::x86::_mm_loadu_si128(at.wrapping_add(offset) as *const rt::x86::__m128i),
                wanted,
            )
        };
        let mut found = rt::x86::_mm_movemask_ps(rt::x86::_mm_castsi128_ps(rt::x86::_mm_or_si128(
            rt::x86::_mm_or_si128(equal(0), equal(16)),
            equal(32),
        ))) as u32;
        // More than one if a value is the key itself, or if what lies behind the array has the same keys.
        while found != 0 {
            // The lane of entry j is 3 * j, modulo 4. And 3 * 3 is 1.
            let entry = i.wrapping_add((found.trailing_zeros() as usize).wrapping_mul(3) & 3);
            if entry < count && *(entries.wrapping_add(ENTRY.wrapping_mul(entry)) as *const u32) == key {
                return entry;
            }
            found &= found.wrapping_sub(1);
        }
        i = i.wrapping_add(4);
        if i >= count {
            return i;
        }
    }
}

/// `search` reads up to 3 entries more than there are. If those begin on the page of 4 KB on which the last one ends, and end there, they exist.
#[inline(always)]
pub fn can_search(entries: usize, count: usize) -> bool {
    entries.wrapping_add(ENTRY.wrapping_mul(count)).wrapping_sub(1) & 4095 < 4096 - 3 * ENTRY
}
