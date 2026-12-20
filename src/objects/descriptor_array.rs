// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/descriptor-array-inl.h, src/objects/descriptor-array.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{
    RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, kRelaxedLoad, kRelaxedStore, kTaggedSize,
};
use crate::src::copies::base::logging::{CmpEQImpl_0611, CmpLTImpl_i32_i16};
use crate::src::copies::lib::__atomic::atomic::{
    __Cr___atomic_base_Flags_0_a245a, __Cr_atomic_Flags_4cf41, __atomic_base_u16_0, atomic_u16,
};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_386d8;
use crate::src::objects::casting::{
    Cast_Name_Union_Name_Undefined_Tagged, Cast_Object_MaybeObject_Tagged, Cast_Smi_Union_Smi_Undefined_Tagged,
    UncheckedCast_d3db,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::property::Descriptor;
use crate::src::objects::property_details::PropertyDetails;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_DescriptorArray, Tagged_EnumCache, Tagged_FieldType, Tagged_FixedArray, Tagged_Map, Tagged_MaybeObject,
    Tagged_Name, Tagged_Object, Tagged_Union_Name_Undefined, Tagged_Union_Smi_Undefined,
};
use crate::src::objects::tagged_field::{
    TaggedMember_086f, TaggedMember_EnumCache, TaggedMember_FixedArray, TaggedMember_Union_Name_Undefined,
    TaggedMember_Union_Smi_Undefined,
};
#[cfg(feature = "metagen")]
use crate::src::objects::lookup_table::LookupTable_10;
use std::mem::offset_of;

impl EnumCache {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        keys: Tagged_FixedArray,
        indices: Tagged_FixedArray,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).enum_cache_map());
        TaggedMember_FixedArray::ctor(&raw mut (*this).keys_, witness, keys);
        TaggedMember_FixedArray::ctor(&raw mut (*this).indices_, witness, indices);
    }

    #[inline]
    pub unsafe fn keys(this: *const Self) -> Tagged_FixedArray { (*this).keys_.load() }

    #[inline]
    pub unsafe fn set_keys(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).keys_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn indices(this: *const Self) -> Tagged_FixedArray { (*this).indices_.load() }

    #[inline]
    pub unsafe fn set_indices(this: *mut Self, value: Tagged_FixedArray, mode: WriteBarrierMode) {
        TaggedMember_FixedArray::store(&raw mut (*this).indices_, &raw mut (*this).base.base, value, mode);
    }
}

impl DescriptorArray {
    #[inline]
    pub unsafe fn number_of_all_descriptors(this: *const Self) -> i16 {
        __atomic_base_u16_0::load(&raw const (*this).number_of_all_descriptors_.base.base, memory_order_acquire) as i16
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
        __atomic_base_u16_0::load(&raw const (*this).number_of_descriptors_.base.base, memory_order_relaxed) as i16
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
        __Cr___atomic_base_Flags_0_a245a::load(&raw const (*this).flags_.base, memory_order_relaxed)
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
    pub unsafe fn enum_cache(this: *const Self) -> Tagged_EnumCache { (*this).enum_cache_.load() }

    #[inline]
    pub unsafe fn set_enum_cache(this: *mut Self, value: Tagged_EnumCache, mode: WriteBarrierMode) {
        TaggedMember_EnumCache::store(&raw mut (*this).enum_cache_, this as *mut HeapObject, value, mode);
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
    pub unsafe fn CopyEnumCacheFrom(this: *mut Self, array: Tagged_DescriptorArray) {
        Self::set_enum_cache(this, Self::enum_cache(array.op_arrow()), UPDATE_WRITE_BARRIER);
    }

    #[inline(always)]
    pub unsafe fn Search(
        this: *mut Self,
        name: Tagged_Name,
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
    pub unsafe fn BinarySearch(this: *mut Self, name: Tagged_Name, valid_descriptors: i32) -> InternalIndex {
        // We have to binary search all descriptors, not just valid ones, since the
        // binary search ordering is across all descriptors.
        let end = Self::number_of_descriptors(this) as i32;
        let hash = Name::hash(name.op_arrow());
        // Find the first descriptor whose key's hash is greater-than-or-equal-to the
        // search hash.
        let mut low: i32 = 0;
        let mut high = end;
        while low < high {
            let mid: i32 = low.wrapping_add(high.wrapping_sub(low) / 2);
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
            if entry.base.base.op_eq_1_usize(name.base.base) {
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
            number = number.wrapping_add(1);
        }
        InternalIndex::NotFound()
    }

    #[inline(always)]
    pub unsafe fn LinearSearch(this: *mut Self, name: Tagged_Name, valid_descriptors: i32) -> InternalIndex {
        for i in 0..valid_descriptors {
            let index = InternalIndex::new(i as usize);
            if Self::GetKey(this, index).base.base.op_eq_1_usize(name.base.base) {
                return index;
            }
        }
        InternalIndex::NotFound()
    }

    #[inline(always)]
    pub unsafe fn Search_Tagged_Map(
        this: *mut Self,
        name: Tagged_Name,
        map: Tagged_Map,
        concurrent_search: bool,
    ) -> InternalIndex {
        let number_of_own_descriptors = Map::NumberOfOwnDescriptors(map.op_arrow());
        if number_of_own_descriptors == 0 {
            return InternalIndex::NotFound();
        }
        Self::Search(this, name, number_of_own_descriptors, concurrent_search)
    }

    #[inline(always)]
    pub unsafe fn SearchWithCache(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Tagged_Name,
        map: Tagged_Map,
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
        CompressedObjectSlot::new(
            (Self::entries(this) as *mut DescriptorArray_Entry).offset(descriptor as isize) as usize
        )
    }

    #[inline]
    pub unsafe fn IsInitializedDescriptor(this: *const Self, descriptor_number: InternalIndex) -> bool {
        let entry: *const DescriptorArray_Entry =
            (Self::entries_const(this) as *const DescriptorArray_Entry).offset(descriptor_number.as_int() as isize);
        let is_initialized: bool = !IsUndefined_Tagged_HeapObject(
            TaggedMember_Union_Name_Undefined::Relaxed_Load(&raw const (*entry).key).base,
        );
        is_initialized
    }

    #[inline]
    pub unsafe fn GetKey(this: *const Self, descriptor_number: InternalIndex) -> Tagged_Name {
        Cast_Name_Union_Name_Undefined_Tagged(
            TaggedMember_Union_Name_Undefined::Relaxed_Load(
                &raw const (*(Self::entries_const(this) as *const DescriptorArray_Entry)
                    .offset(descriptor_number.as_int() as isize))
                .key,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn SetKey(this: *mut Self, descriptor_number: InternalIndex, key: Tagged_Name) {
        TaggedMember_Union_Name_Undefined::Relaxed_Store(
            &raw mut (*(Self::entries(this) as *mut DescriptorArray_Entry).offset(descriptor_number.as_int() as isize))
                .key,
            this as *mut HeapObject,
            Tagged_Union_Name_Undefined::new_Name(key),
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
    pub unsafe fn GetSortedKey(this: *mut Self, descriptor_number: i32) -> Tagged_Name {
        Self::GetKey(this, InternalIndex::new(Self::GetSortedKeyIndex(this, descriptor_number) as usize))
    }

    #[inline]
    pub unsafe fn SetSortedKey(this: *mut Self, descriptor_number: i32, pointer: i32) {
        let details = Self::GetDetails(this, InternalIndex::new(descriptor_number as usize));
        Self::SetDetails(this, InternalIndex::new(descriptor_number as usize), details.set_pointer(pointer));
    }

    #[inline]
    pub unsafe fn GetStrongValue(this: *mut Self, descriptor_number: InternalIndex) -> Tagged_Object {
        Cast_Object_MaybeObject_Tagged(Self::GetValue(this, descriptor_number), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn SetValue(this: *mut Self, descriptor_number: InternalIndex, value: Tagged_MaybeObject) {
        TaggedMember_086f::Relaxed_Store(
            &raw mut (*(Self::entries(this) as *mut DescriptorArray_Entry).offset(descriptor_number.as_int() as isize))
                .value,
            this as *mut HeapObject,
            UncheckedCast_d3db(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetValue(this: *mut Self, descriptor_number: InternalIndex) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_989b(TaggedMember_086f::Relaxed_Load(
            &raw const (*(Self::entries(this) as *mut DescriptorArray_Entry)
                .offset(descriptor_number.as_int() as isize))
            .value,
        ))
    }

    #[inline]
    pub unsafe fn GetDetails(this: *mut Self, descriptor_number: InternalIndex) -> PropertyDetails {
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Union_Smi_Undefined_Tagged(
            TaggedMember_Union_Smi_Undefined::Relaxed_Load(
                &raw const (*(Self::entries(this) as *mut DescriptorArray_Entry)
                    .offset(descriptor_number.as_int() as isize))
                .details,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn SetDetails(this: *mut Self, descriptor_number: InternalIndex, details: PropertyDetails) {
        TaggedMember_Union_Smi_Undefined::Relaxed_Store(
            &raw mut (*(Self::entries(this) as *mut DescriptorArray_Entry).offset(descriptor_number.as_int() as isize))
                .details,
            this as *mut HeapObject,
            Tagged_Union_Smi_Undefined::new_Smi(details.AsSmi()),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn GetOffsetInWords(this: *mut Self, descriptor_number: InternalIndex) -> i32 {
        Self::GetDetails(this, descriptor_number).field_offset() as i32
    }

    #[inline]
    pub unsafe fn GetFieldType(this: *mut Self, descriptor_number: InternalIndex) -> Tagged_FieldType {
        let wrapped_type = Self::GetValue(this, descriptor_number);
        Map::UnwrapFieldType(wrapped_type)
    }

    #[inline]
    pub unsafe fn Set_Tagged_Name(
        this: *mut Self,
        descriptor_number: InternalIndex,
        key: Tagged_Name,
        value: Tagged_MaybeObject,
        details: PropertyDetails,
    ) {
        let _cmp = CmpLTImpl_i32_i16(descriptor_number.as_int(), Self::number_of_descriptors(this));
        rt::check!(_cmp, V8_Fatal, c"descriptor_number.as_int() < number_of_descriptors()");
        Self::SetKey(this, descriptor_number, key);
        Self::SetDetails(this, descriptor_number, details);
        Self::SetValue(this, descriptor_number, value);
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, descriptor_number: InternalIndex, desc: *mut Descriptor) {
        let key: Tagged_Name = Descriptor::GetKey(desc).op_deref();
        let value: Tagged_MaybeObject = Descriptor::GetValue(desc).op_deref();
        Self::Set_Tagged_Name(this, descriptor_number, key, value, Descriptor::GetDetails(desc));
    }

    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, index: InternalIndex, src: Tagged_DescriptorArray) {
        let details = Self::GetDetails(src.op_arrow(), index);
        Self::Set_Tagged_Name(
            this,
            index,
            Self::GetKey(src.op_arrow(), index),
            Self::GetValue(src.op_arrow(), index),
            details,
        );
    }

    #[inline]
    pub unsafe fn Append(this: *mut Self, desc: *mut Descriptor) {
        let descriptor_number = Self::number_of_descriptors(this) as i32;
        let new_number_of_descriptors: i32 = descriptor_number.wrapping_add(1);
        Self::set_number_of_descriptors(this, new_number_of_descriptors as i16);
        Self::Set(this, InternalIndex::new(descriptor_number as usize), desc);
        if new_number_of_descriptors <= Self::kMaxElementsForLinearSearch {
            let _cmp = CmpEQImpl_0611(
                Self::LinearSearch(this, Descriptor::GetKey(desc).op_deref(), descriptor_number),
                InternalIndex::NotFound(),
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"LinearSearch(*desc->GetKey(), descriptor_number) == InternalIndex::NotFound()"
            );
            return;
        }
        let desc_hash = Name::hash(Descriptor::GetKey(desc).op_arrow().op_arrow().op_arrow());
        if new_number_of_descriptors == Self::kMaxElementsForLinearSearch + 1 {
            // Sort descriptors as we've just crossed the unsorted-sorted boundary.
            Self::SortImpl(this, new_number_of_descriptors);
            Self::CheckNameCollisionDuringInsertion(this, desc, desc_hash, Descriptor::GetSortedKeyIndex(desc));
            return;
        }
        // Hash value can't be zero, see String::ComputeAndSetHash()
        let mut collision_hash: u32 = 0;
        let mut insertion: i32 = descriptor_number;
        while insertion > 0 {
            let key = Self::GetSortedKey(this, insertion.wrapping_sub(1));
            collision_hash = Name::hash(key.op_arrow());
            if collision_hash <= desc_hash {
                break;
            }
            Self::SetSortedKey(this, insertion, Self::GetSortedKeyIndex(this, insertion.wrapping_sub(1)));
            insertion = insertion.wrapping_sub(1);
        }
        Self::SetSortedKey(this, insertion, descriptor_number);
        if collision_hash != desc_hash {
            return;
        }
        Self::CheckNameCollisionDuringInsertion(this, desc, desc_hash, insertion);
    }

    #[inline]
    pub unsafe fn Sort(this: *mut Self) {
        let len = Self::number_of_descriptors(this) as i32;
        // Sorting matters only for binary search.
        if len <= Self::kMaxElementsForLinearSearch {
            return;
        }
        Self::SortImpl(this, len);
    }

    #[inline]
    pub unsafe fn SwapSortedKeys(this: *mut Self, first: i32, second: i32) {
        let first_key = Self::GetSortedKeyIndex(this, first);
        Self::SetSortedKey(this, first, Self::GetSortedKeyIndex(this, second));
        Self::SetSortedKey(this, second, first_key);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumCache {
    pub base: Struct,
    pub keys_: TaggedMember_FixedArray,
    pub indices_: TaggedMember_FixedArray,
}

#[cfg(feature = "metagen")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupTable {
    pub base: LookupTable_10,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArray {
    pub base: HeapObject,
    pub number_of_all_descriptors_: atomic_u16,
    pub number_of_descriptors_: atomic_u16,
    pub flags_: __Cr_atomic_Flags_4cf41,
    pub enum_cache_: TaggedMember_EnumCache,
    pub flexible_array_member_data_: [DescriptorArray_Entry; 0],
}

impl DescriptorArray {
    // Do linear search for small arrays, and for searches in the background
    // thread.
    pub const kMaxElementsForLinearSearch: i32 = 32;
}

pub type DescriptorArray_FastIterableState = u8;
pub mod descriptor_array_fast_iterable_state {
    pub const kJsonFast: u8 = 0;
    pub const kJsonSlow: u8 = 1;
    pub const kUnknown: u8 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArray_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_386d8,
}

impl DescriptorArray_Flags {
    #[inline]
    pub unsafe fn new_u32(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_386d8::new_u32(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: internal_BitFieldGroup_Flags_u32_386d8::new() } }

    #[inline]
    pub unsafe fn fast_iterable(self) -> DescriptorArray_FastIterableState {
        self.base.get_BitField_FastIterableState_0_2()
    }

    #[inline]
    pub unsafe fn with_fast_iterable(self, value: DescriptorArray_FastIterableState) -> Self {
        self.base.with_BitField_FastIterableState_0_2(value)
    }
}

impl DescriptorArray {
    // Constant for denoting key was not found.
    pub const kNotFound: i32 = -1;

    // Layout of descriptor.
    // Naming is consistent with Dictionary classes for easy templating.
    pub const kEntryKeyIndex: i32 = 0;

    pub const kEntryDetailsIndex: i32 = 1;

    pub const kEntryValueIndex: i32 = 2;

    pub const kEntrySize: i32 = 3;

    pub const kEntryKeyOffset: i32 = Self::kEntryKeyIndex * kTaggedSize;

    pub const kEntryDetailsOffset: i32 = Self::kEntryDetailsIndex * kTaggedSize;

    pub const kEntryValueOffset: i32 = Self::kEntryValueIndex * kTaggedSize;

    #[inline]
    pub unsafe fn ToDetailsIndex(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::kEntrySize).wrapping_add(Self::kEntryDetailsIndex)
    }

    // Conversion from descriptor number to array indices.
    #[inline]
    pub unsafe fn ToKeyIndex(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::kEntrySize).wrapping_add(Self::kEntryKeyIndex)
    }

    #[inline]
    pub unsafe fn ToValueIndex(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::kEntrySize).wrapping_add(Self::kEntryValueIndex)
    }
}

// A single descriptor tuple (key, details, value). The three fields occupy
// three adjacent tagged slots, matching the kEntry{Key,Details,Value}Offset
// constants above. `key` and `details` are always strong after
// initialization but may be `Undefined` in unused / slack entries;
// `value` may hold a weak reference to a Map. See the custom
// BodyDescriptor for GC iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArray_Entry {
    pub key: TaggedMember_Union_Name_Undefined,
    pub details: TaggedMember_Union_Smi_Undefined,
    pub value: TaggedMember_086f,
}

impl DescriptorArray {
    #[inline]
    pub unsafe fn OffsetOfDataStart_DescriptorArray() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn entries_const(this: *const Self) -> *const [DescriptorArray_Entry; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut [DescriptorArray_Entry; 0] {
        &raw mut (*this).flexible_array_member_data_
    }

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
