// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/number-string-cache-inl.h, src/objects/number-string-cache.cc, src/objects/number-string-cache.h

use crate::lib::bit::bit_ceil;
use crate::lib::optional::optional;
use crate::src::base::logging::{cmp_le_impl_i32_lhs, v8_fatal};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, HeapObjectReferenceType, MAX_REGULAR_HEAP_OBJECT_SIZE,
    OBJECT_ALIGNMENT_MASK, TAGGED_SIZE, UINT32_SIZE, object_pointer_align,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::copies::base::logging::{cmp_le_impl_u32_u32, cmp_lt_impl_i32_u32, cmp_lt_impl_lhs_u32_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::casting::{cast, unchecked_cast_heap_object};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, MAX_CAPACITY, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::{relaxed_memset_tagged, relaxed_memset_tagged_compressed_object_slot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::{TaggedMember, UnalignedDoubleMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiStringCache {
    pub base: FixedArray,
}

impl SmiStringCache {
    /// Empty entries are initialized with this sentinel (both key and value).
    pub const EMPTY_SENTINEL: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 0 } };

    pub const ENTRY_KEY_INDEX: i32 = 0;

    pub const ENTRY_VALUE_INDEX: i32 = 1;

    pub const ENTRY_SIZE: u32 = 2;

    pub const INITIAL_SIZE: u32 = 128;

    /// Maximal allowed capacity in number of entries.
    pub const MAX_CAPACITY: u32 = MAX_CAPACITY / Self::ENTRY_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringCache {
    pub base: HeapObject,
    pub capacity: u32,
    pub flexible_array_member_data: [DoubleStringCacheEntry; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringCacheEntry {
    pub key: UnalignedDoubleMember,
    pub value: TaggedMember<Union<Smi, String>>,
}

impl DoubleStringCache {
    /// Empty entries are initialized with this sentinel (both key and value).
    pub const EMPTY_SENTINEL: TaggedSmi =
        TaggedSmi { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize> { ptr: 0 } };

    pub const INITIAL_SIZE: i32 = 128;

    pub const MAX_CAPACITY: i32 = 0x2000;

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).capacity }

    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32 { Self::size_for(Self::capacity(this) as i32) }

    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 { object_pointer_align!(Self::offset_of_element_at(length)) }

    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32 {
        (size_of::<HeapObject>() as i32)
            .wrapping_add(UINT32_SIZE)
            .wrapping_add(index.wrapping_mul(size_of::<DoubleStringCacheEntry>() as i32))
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DoubleStringCacheEntry {
        (Self::entries(this) as *mut DoubleStringCacheEntry).add(0)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DoubleStringCacheEntry {
        (Self::entries(this) as *mut DoubleStringCacheEntry).offset((*this).capacity as isize)
    }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut [DoubleStringCacheEntry; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

const _: () = assert!(
    ((((size_of::<HeapObject>() as i32)
        .wrapping_add(UINT32_SIZE)
        .wrapping_add(DoubleStringCache::MAX_CAPACITY.wrapping_mul(size_of::<DoubleStringCacheEntry>() as i32))
        as isize
        + OBJECT_ALIGNMENT_MASK)
        & !OBJECT_ALIGNMENT_MASK) as i32)
        < MAX_REGULAR_HEAP_OBJECT_SIZE
);

impl SmiStringCache {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 {
        *SafeHeapObjectSize::value_move(&mut <TaggedArrayBase<FixedArray, Object>>::capacity(
            this as *const TaggedArrayBase<FixedArray, Object>,
        )) / Self::ENTRY_SIZE
    }

    /// Returns entry index corresponding to given number.
    #[inline]
    pub unsafe fn get_entry_for(this: *const Self, number: TaggedSmi) -> InternalIndex {
        let hash = number.value() as u32;
        let mask = Self::capacity(this).wrapping_sub(1);
        InternalIndex::new((hash & mask) as usize)
    }

    #[inline]
    pub unsafe fn get_entry_for_isolate(isolate: *mut Isolate, number: TaggedSmi) -> InternalIndex {
        Self::get_entry_for(Factory::smi_string_cache(Isolate::factory(isolate)).arrow().arrow(), number)
    }

    /// Attempt to find the number in a cache. In case of success, returns
    /// the string representation of the number. Otherwise returns undefined.
    #[inline]
    pub unsafe fn get(isolate: *mut Isolate, entry: InternalIndex, number: TaggedSmi) -> Handle<Object> {
        let factory = Isolate::factory(isolate);
        let cache = Factory::smi_string_cache(factory).deref();
        let entry_index = entry.as_uint32().wrapping_mul(Self::ENTRY_SIZE);
        let key = <TaggedArrayBase<FixedArray, Object>>::get(
            cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            entry_index + Self::ENTRY_KEY_INDEX as u32,
        );
        let match_ = key.base.eq(number.base);
        if V8_FLAGS.native_code_counters.to_bool() {
            let counters = Isolate::counters(isolate);
            StatsCounter::increment(Counters::number_string_cache_smi_probes(counters), 1);
            if !match_ {
                StatsCounter::increment(Counters::number_string_cache_smi_misses(counters), 1);
            }
        }
        if match_ {
            let string =
                cast::<TaggedObject, Tagged<String>, String, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                    cache.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    entry_index.wrapping_add(Self::ENTRY_VALUE_INDEX as u32),
                ));
            return Handle::from_handle::<String>(handle::<Tagged<String>, String>(string, isolate));
        }
        Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))
    }

    /// Puts <number, string> entry to the cache, potentially overwriting
    /// existing entry.
    #[inline]
    pub unsafe fn set(
        isolate: *mut Isolate,
        mut entry: InternalIndex,
        number: TaggedSmi,
        string: DirectHandle<String>,
    ) {
        // Smi::zero() must never be put into this cache, one must read the value
        // from preallocated_number_string_table instead.
        let mut cache = DirectHandle::<Self>::from_handle(Factory::smi_string_cache(Isolate::factory(isolate)));
        let mut entry_index = entry.as_uint32().wrapping_mul(Self::ENTRY_SIZE);
        // Switch to full-size mode if the entry is already occupied.
        if Self::capacity(cache.arrow().arrow().arrow()) == Self::INITIAL_SIZE
            && <TaggedArrayBase<FixedArray, Object>>::get(
                cache.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                entry_index + Self::ENTRY_KEY_INDEX as u32,
            )
            .base
            .ne(Self::EMPTY_SENTINEL.base)
            && !Isolate::memory_saver_mode_enabled(isolate)
        {
            // Allocate full-size cache, recompute the entry and proceed with adding
            // the entry.
            let full_size = bit_ceil::<u32>(V8_FLAGS.smi_string_cache_size.value());
            let _cmp = cmp_lt_impl_lhs_u32_u32(Self::INITIAL_SIZE, full_size);
            rt::check!(_cmp, v8_fatal, c"kInitialSize < full_size");
            let _cmp = cmp_le_impl_u32_u32(full_size, Self::MAX_CAPACITY);
            rt::check!(_cmp, v8_fatal, c"full_size <= kMaxCapacity");
            // TODO(ishell): consider copying entries from previous table.
            cache = Self::make(isolate, full_size);
            Heap::set_smi_string_cache_2(Isolate::heap_mut(isolate), cache.deref());
            entry = Self::get_entry_for(cache.arrow().arrow().arrow(), number);
            entry_index = entry.as_uint32().wrapping_mul(Self::ENTRY_SIZE);
        }
        <TaggedArrayBase<FixedArray, Object>>::set(
            cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            entry_index + Self::ENTRY_KEY_INDEX as u32,
            number,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            cache.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            entry_index.wrapping_add(Self::ENTRY_VALUE_INDEX as u32),
            TaggedObject::from_tagged_impl(string.deref().base.base),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn make(isolate: *mut Isolate, capacity: u32) -> DirectHandle<Self> {
        let mut no_gc = optional::<DisallowGarbageCollection>::new();
        let result = DirectHandle::<Self>::from_handle(cast::<Handle<FixedArray>, Handle<Self>, Self, FixedArray>(
            <TaggedArrayBase<FixedArray, Object>>::allocate::<{ FixedArray::MAP_ROOT_INDEX as u16 }>(
                isolate,
                capacity.wrapping_mul(Self::ENTRY_SIZE),
                &raw mut no_gc,
                AllocationType::Old,
                AllocationHint::new(),
            ),
        ));
        Self::clear(result.arrow().arrow().arrow());
        result
    }

    /// Clears all entries in the table.
    /// Clears all entried in the table.
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        relaxed_memset_tagged_compressed_object_slot(
            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                &raw const (*this).base.base,
            )
            .base,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Self::EMPTY_SENTINEL,
            ),
            *SafeHeapObjectSize::value_move(&mut <TaggedArrayBase<FixedArray, Object>>::capacity(
                this as *const TaggedArrayBase<FixedArray, Object>,
            )) as usize,
        );
    }
}

impl DoubleStringCache {
    #[inline]
    pub unsafe fn get_entry_for_with_capacity(number_bits: usize, capacity: u32) -> InternalIndex {
        let hash = number_bits as u32 ^ (number_bits >> 32) as u32;
        let mask = capacity.wrapping_sub(1);
        InternalIndex::new((hash & mask) as usize)
    }

    /// Returns entry index corresponding to given bitwise representation of
    /// a double value.
    #[inline]
    pub unsafe fn get_entry_for(this: *const Self, number_bits: usize) -> InternalIndex {
        Self::get_entry_for_with_capacity(number_bits, Self::capacity(this))
    }

    #[inline]
    pub unsafe fn get_entry_for_isolate(isolate: *mut Isolate, number_bits: usize) -> InternalIndex {
        Self::get_entry_for(Factory::double_string_cache(Isolate::factory(isolate)).arrow().arrow(), number_bits)
    }

    /// Attempt to find the number in a cache by given bitwise representation.
    /// In case of success, returns the string representation of the number.
    /// Otherwise returns undefined.
    #[inline]
    pub unsafe fn get(isolate: *mut Isolate, entry_index: InternalIndex, number_bits: usize) -> Handle<Object> {
        let factory = Isolate::factory(isolate);
        let cache = DirectHandle::<Self>::from_handle(Factory::double_string_cache(factory));
        let entry = (Self::entries(cache.arrow().arrow().arrow()) as *mut DoubleStringCacheEntry)
            .offset(entry_index.as_uint32() as isize);
        let match_ = UnalignedDoubleMember::value_as_bits(&raw const (*entry).key) == number_bits;
        if V8_FLAGS.native_code_counters.to_bool() {
            let counters = Isolate::counters(isolate);
            StatsCounter::increment(Counters::number_string_cache_double_probes(counters), 1);
            if !match_ {
                StatsCounter::increment(Counters::number_string_cache_double_misses(counters), 1);
            }
        }
        if match_ {
            let string =
                cast::<TaggedUnion<Union<Smi, String>, TaggedObject>, Tagged<String>, String, Union<Smi, String>>(
                    (*entry).value.load_3(),
                );
            return Handle::from_handle::<String>(handle::<Tagged<String>, String>(string, isolate));
        }
        Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(factory as *mut FactoryBase<Factory>))
    }

    /// Puts <number, string> entry to the cache, potentially overwriting
    /// existing entry. The number is given in bitwise representation.
    #[inline]
    pub unsafe fn set(
        isolate: *mut Isolate,
        mut entry_index: InternalIndex,
        number_bits: usize,
        string: DirectHandle<String>,
    ) {
        let mut cache = DirectHandle::<Self>::from_handle(Factory::double_string_cache(Isolate::factory(isolate)));
        let mut entry = (Self::entries(cache.arrow().arrow().arrow()) as *mut DoubleStringCacheEntry)
            .offset(entry_index.as_uint32() as isize);
        // Switch to full-size mode if the entry is already occupied.
        if Self::capacity(cache.arrow().arrow().arrow()) == Self::INITIAL_SIZE as u32
            && (*entry).value.load_3().base.base.ne(Self::EMPTY_SENTINEL.base)
            && !Isolate::memory_saver_mode_enabled(isolate)
        {
            // Allocate full-size cache, recompute the entry and proceed with adding
            // the entry.
            let full_size = bit_ceil::<u32>(V8_FLAGS.double_string_cache_size.value());
            let _cmp = cmp_lt_impl_i32_u32(Self::INITIAL_SIZE, full_size);
            rt::check!(_cmp, v8_fatal, c"kInitialSize < full_size");
            let _cmp = cmp_le_impl_i32_lhs::<u32>(full_size, Self::MAX_CAPACITY);
            rt::check!(_cmp, v8_fatal, c"full_size <= kMaxCapacity");
            cache = Self::make(isolate, full_size as i32);
            Heap::set_double_string_cache_2(Isolate::heap_mut(isolate), cache.deref());
            entry_index = Self::get_entry_for(cache.arrow().arrow().arrow(), number_bits);
            entry = (Self::entries(cache.arrow().arrow().arrow()) as *mut DoubleStringCacheEntry)
                .offset(entry_index.as_uint32() as isize);
        }
        UnalignedDoubleMember::set_value_as_bits(&raw mut (*entry).key, number_bits);
        <TaggedMember<Union<Smi, String>>>::store_heap_object_ptr_2(
            &raw mut (*entry).value,
            cache.deref().deref() as *mut HeapObject,
            TaggedUnion::<Union<Smi, String>, TaggedObject>::from_tagged::<String>(string.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn make(isolate: *mut Isolate, capacity: i32) -> DirectHandle<Self> {
        let xs = unchecked_cast_heap_object::<Tagged<Self>>(FactoryBase::<Factory>::allocate_raw_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Self::size_for(capacity),
            AllocationType::Old,
            AllocationHint::new(),
            AllocationAlignment::TaggedAligned,
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.arrow() as *mut HeapObject,
            isolate,
            <Tagged<Map>>::from_tagged_read_only(roots.double_string_cache_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        (*xs.arrow()).capacity = capacity as u32;
        Self::clear(xs.arrow());
        DirectHandle::from_handle(handle::<Tagged<Self>, Self>(xs, isolate))
    }

    /// Clears all entries in the table.
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        const { assert!(size_of::<DoubleStringCacheEntry>() % TAGGED_SIZE as usize == 0) };
        let data = Self::begin(this) as *mut u32;
        relaxed_memset_tagged(
            data,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_smi(
                Self::EMPTY_SENTINEL,
            ),
            Self::capacity(this) as usize * (size_of::<DoubleStringCacheEntry>() / TAGGED_SIZE as usize),
        );
    }
}

impl SmiStringCache {
    /// Iterates the table and computes the number of occupied entries.
    pub unsafe fn get_used_entries_count(this: *mut Self) -> u32 {
        let mut count: u32 = 0;
        let mut range = InternalIndexRange::new(Self::capacity(this) as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let entry = InternalIndex::deref(&raw mut begin);
            let entry_index = entry.as_uint32().wrapping_mul(Self::ENTRY_SIZE);
            let key = <TaggedArrayBase<FixedArray, Object>>::get(
                &raw const (*this).base.base,
                entry_index + Self::ENTRY_KEY_INDEX as u32,
            );
            if key.base.ne(Self::EMPTY_SENTINEL.base) {
                count = count.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        count
    }

    /// Prints contents of the cache with a comment.
    pub unsafe fn print(this: *mut Self, comment: *const i8) {}
}

impl DoubleStringCache {
    /// Iterates the table and computes the number of occupied entries.
    pub unsafe fn get_used_entries_count(this: *mut Self) -> u32 {
        let mut count: u32 = 0;
        for entry in rt::each(Self::begin(this), Self::end(this)) {
            if (*entry).value.load_3().base.base.ne(Self::EMPTY_SENTINEL.base) {
                count = count.wrapping_add(1);
            }
        }
        count
    }

    /// Prints contents of the cache with a comment.
    pub unsafe fn print(this: *mut Self, comment: *const i8) {}
}
