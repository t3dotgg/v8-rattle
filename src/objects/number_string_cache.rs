// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/number-string-cache-inl.h, src/objects/number-string-cache.cc, src/objects/number-string-cache.h

use crate::lib::bit::bit_ceil;
use crate::lib::optional::optional_3;
use crate::src::base::logging::{cmp_le_impl_lhs_i32, v8_fatal};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, HeapObjectReferenceType, MAX_REGULAR_HEAP_OBJECT_SIZE,
    OBJECT_ALIGNMENT_MASK, TAGGED_SIZE, UINT32_SIZE, object_pointer_align,
};
use crate::src::copies::base::logging::cmp_lt_impl_i32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle};
use crate::src::objects::casting::{cast, unchecked_cast_heap_object};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, MAX_CAPACITY, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::slots::{relaxed_memset_tagged, relaxed_memset_tagged_compressed_object_slot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::{TaggedMember, UnalignedDoubleMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiStringCache {
    pub base: FixedArray,
}

rt::derives!(SmiStringCache, base: FixedArray);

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

rt::derives!(DoubleStringCache, base: HeapObject);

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
    pub unsafe fn capacity(&self) -> u32 { self.capacity }

    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 { Self::size_for(self.capacity() as i32) }

    #[inline]
    pub unsafe fn size_for(length: i32) -> i32 { object_pointer_align!(Self::offset_of_element_at(length)) }

    #[inline]
    pub unsafe fn offset_of_element_at(index: i32) -> i32 {
        (size_of::<HeapObject>() as i32)
            .wrapping_add(UINT32_SIZE)
            .wrapping_add(index.wrapping_mul(size_of::<DoubleStringCacheEntry>() as i32))
    }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<DoubleStringCacheEntry> { self.entries().cast::<DoubleStringCacheEntry>().add(0) }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<DoubleStringCacheEntry> {
        self.entries().cast::<DoubleStringCacheEntry>().offset(self.capacity as isize)
    }

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn entries(&self) -> Ptr<[DoubleStringCacheEntry; 0]> { self.flexible_array_member_data.p() }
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
    pub unsafe fn capacity(&self) -> u32 {
        *Ptr::to(&mut <TaggedArrayBase<FixedArray, Object>>::capacity(self)).value_move() / Self::ENTRY_SIZE
    }

    /// Returns entry index corresponding to given number.
    #[inline]
    pub unsafe fn get_entry_for(&self, number: TaggedSmi) -> InternalIndex {
        let hash = number.value() as u32;
        let mask = self.capacity().wrapping_sub(1);
        InternalIndex::new((hash & mask) as usize)
    }

    #[inline]
    pub unsafe fn get_entry_for_isolate(isolate: Ptr<Isolate>, number: TaggedSmi) -> InternalIndex {
        isolate.factory().smi_string_cache().get_entry_for(number)
    }

    /// Attempt to find the number in a cache. In case of success, returns
    /// the string representation of the number. Otherwise returns undefined.
    #[inline]
    pub unsafe fn get(isolate: Ptr<Isolate>, entry: InternalIndex, number: TaggedSmi) -> Handle<Object> {
        let factory = isolate.factory();
        let cache = factory.smi_string_cache().deref();
        let entry_index = entry.as_uint32().wrapping_mul(Self::ENTRY_SIZE);
        let key = <TaggedArrayBase<FixedArray, Object>>::get(&cache, entry_index + Self::ENTRY_KEY_INDEX as u32);
        let match_ = key.eq(number.base);
        if V8_FLAGS.native_code_counters.to_value() {
            let counters = isolate.counters();
            counters.number_string_cache_smi_probes().increment(1);
            if !match_ {
                counters.number_string_cache_smi_misses().increment(1);
            }
        }
        if match_ {
            let string = cast::<String, Object, _, Tagged<String>>(<TaggedArrayBase<FixedArray, Object>>::get(
                &cache,
                entry_index.wrapping_add(Self::ENTRY_VALUE_INDEX as u32),
            ));
            return Handle::from_handle(handle::<_, Handle_2<String>>(string, isolate));
        }
        Handle::from_handle(factory.undefined_value())
    }

    /// Puts <number, string> entry to the cache, potentially overwriting
    /// existing entry.
    #[inline]
    pub unsafe fn set(
        isolate: Ptr<Isolate>,
        mut entry: InternalIndex,
        number: TaggedSmi,
        string: DirectHandle<String>,
    ) {
        // Smi::zero() must never be put into this cache, one must read the value
        // from preallocated_number_string_table instead.
        // DCHECK_NE(number, EMPTY_SENTINEL);
        let mut cache = <DirectHandle<Self>>::from_handle(isolate.factory().smi_string_cache());
        // DCHECK_EQ(entry, cache->get_entry_for(number));
        let mut entry_index = entry.as_uint32().wrapping_mul(Self::ENTRY_SIZE);
        // Switch to full-size mode if the entry is already occupied.
        if cache.capacity() == Self::INITIAL_SIZE
            && <TaggedArrayBase<FixedArray, Object>>::get(&cache, entry_index + Self::ENTRY_KEY_INDEX as u32)
                .ne(Self::EMPTY_SENTINEL.base)
            && !isolate.memory_saver_mode_enabled()
        {
            // Allocate full-size cache, recompute the entry and proceed with adding
            // the entry.
            let full_size = bit_ceil(V8_FLAGS.smi_string_cache_size.value());
            let _cmp = Self::INITIAL_SIZE < full_size;
            rt::check!(_cmp, v8_fatal, c"kInitialSize < full_size");
            let _cmp = full_size <= Self::MAX_CAPACITY;
            rt::check!(_cmp, v8_fatal, c"full_size <= kMaxCapacity");
            // TODO(ishell): consider copying entries from previous table.
            cache = Self::make(isolate, full_size);
            isolate.heap_mut().set_smi_string_cache_2(cache.deref());
            entry = cache.get_entry_for(number);
            entry_index = entry.as_uint32().wrapping_mul(Self::ENTRY_SIZE);
        }
        <TaggedArrayBase<FixedArray, Object>>::set(&cache, entry_index + Self::ENTRY_KEY_INDEX as u32, number);
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &cache,
            entry_index.wrapping_add(Self::ENTRY_VALUE_INDEX as u32),
            TaggedObject::from_tagged_impl(string.deref().base.base),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn make(isolate: Ptr<Isolate>, capacity: u32) -> DirectHandle<Self> {
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = <DirectHandle<Self>>::from_handle(cast::<Self, FixedArray, _, Handle_2<Self>>(<TaggedArrayBase<
            FixedArray,
            Object,
        >>::allocate::<
            { FixedArray::MAP_ROOT_INDEX as u16 },
        >(
            isolate,
            capacity.wrapping_mul(Self::ENTRY_SIZE),
            no_gc.p(),
            AllocationType::Old,
            AllocationHint::new(),
        )));
        result.clear();
        result
    }

    /// Clears all entries in the table.
    /// Clears all entried in the table.
    #[inline]
    pub unsafe fn clear(&self) {
        relaxed_memset_tagged_compressed_object_slot(
            self.raw_field_of_first_element().base,
            TaggedUnion::from_tagged_smi(Self::EMPTY_SENTINEL),
            *Ptr::to(&mut <TaggedArrayBase<FixedArray, Object>>::capacity(self)).value_move() as usize,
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
    pub unsafe fn get_entry_for(&self, number_bits: usize) -> InternalIndex {
        Self::get_entry_for_with_capacity(number_bits, self.capacity())
    }

    #[inline]
    pub unsafe fn get_entry_for_isolate(isolate: Ptr<Isolate>, number_bits: usize) -> InternalIndex {
        isolate.factory().double_string_cache().get_entry_for(number_bits)
    }

    /// Attempt to find the number in a cache by given bitwise representation.
    /// In case of success, returns the string representation of the number.
    /// Otherwise returns undefined.
    #[inline]
    pub unsafe fn get(isolate: Ptr<Isolate>, entry_index: InternalIndex, number_bits: usize) -> Handle<Object> {
        let factory = isolate.factory();
        let cache = <DirectHandle<Self>>::from_handle(factory.double_string_cache());
        let entry = cache.entries().cast::<DoubleStringCacheEntry>().offset(entry_index.as_uint32() as isize);
        let match_ = entry.key.value_as_bits() == number_bits;
        if V8_FLAGS.native_code_counters.to_value() {
            let counters = isolate.counters();
            counters.number_string_cache_double_probes().increment(1);
            if !match_ {
                counters.number_string_cache_double_misses().increment(1);
            }
        }
        if match_ {
            let string = cast::<String, Union<Smi, String>, _, Tagged<String>>(entry.value.load_3());
            return Handle::from_handle(handle::<_, Handle_2<String>>(string, isolate));
        }
        Handle::from_handle(factory.undefined_value())
    }

    /// Puts <number, string> entry to the cache, potentially overwriting
    /// existing entry. The number is given in bitwise representation.
    #[inline]
    pub unsafe fn set(
        isolate: Ptr<Isolate>,
        mut entry_index: InternalIndex,
        number_bits: usize,
        string: DirectHandle<String>,
    ) {
        let mut cache = <DirectHandle<Self>>::from_handle(isolate.factory().double_string_cache());
        // DCHECK_EQ(entry_index, cache->get_entry_for(number_bits));
        let mut entry = cache.entries().cast::<DoubleStringCacheEntry>().offset(entry_index.as_uint32() as isize);
        // Switch to full-size mode if the entry is already occupied.
        if cache.capacity() == Self::INITIAL_SIZE as u32
            && entry.value.load_3().ne(Self::EMPTY_SENTINEL.base)
            && !isolate.memory_saver_mode_enabled()
        {
            // Allocate full-size cache, recompute the entry and proceed with adding
            // the entry.
            let full_size = bit_ceil(V8_FLAGS.double_string_cache_size.value());
            let _cmp = cmp_lt_impl_i32_u32(Self::INITIAL_SIZE, full_size);
            rt::check!(_cmp, v8_fatal, c"kInitialSize < full_size");
            let _cmp = cmp_le_impl_lhs_i32(full_size, Self::MAX_CAPACITY);
            rt::check!(_cmp, v8_fatal, c"full_size <= kMaxCapacity");
            cache = Self::make(isolate, full_size as i32);
            isolate.heap_mut().set_double_string_cache_2(cache.deref());
            entry_index = cache.get_entry_for(number_bits);
            entry = cache.entries().cast::<DoubleStringCacheEntry>().offset(entry_index.as_uint32() as isize);
        }
        entry.key.set_value_as_bits(number_bits);
        entry.value.store_heap_object_ptr_2(
            cache.deref().deref().cast(),
            TaggedUnion::<Union<Smi, String>, TaggedObject>::from_tagged(string.deref()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn make(isolate: Ptr<Isolate>, capacity: i32) -> DirectHandle<Self> {
        // DCHECK_GE(capacity, INITIAL_SIZE);
        // DCHECK_LE(capacity, MAX_CAPACITY);
        let xs = unchecked_cast_heap_object::<Tagged<Self>>(isolate.factory().allocate_raw_array(
            Self::size_for(capacity),
            AllocationType::Old,
            AllocationHint::new(),
            AllocationAlignment::TaggedAligned,
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        xs.set_map_after_allocation::<Isolate>(
            isolate,
            Tagged::from_tagged_read_only(roots.double_string_cache_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        xs.m().capacity = capacity as u32;
        xs.clear();
        DirectHandle::from_handle(handle::<_, Handle_2<Self>>(xs, isolate))
    }

    /// Clears all entries in the table.
    #[inline]
    pub unsafe fn clear(&self) {
        const { assert!(size_of::<DoubleStringCacheEntry>() % TAGGED_SIZE as usize == 0) };
        let data = self.begin().cast::<u32>();
        relaxed_memset_tagged(
            data,
            TaggedUnion::from_tagged_smi(Self::EMPTY_SENTINEL),
            self.capacity() as usize * (size_of::<DoubleStringCacheEntry>() / TAGGED_SIZE as usize),
        );
    }
}

impl SmiStringCache {
    /// Iterates the table and computes the number of occupied entries.
    pub unsafe fn get_used_entries_count(&self) -> u32 {
        let mut count: u32 = 0;
        let range = InternalIndexRange::new(self.capacity() as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let entry = begin.deref();
            let entry_index = entry.as_uint32().wrapping_mul(Self::ENTRY_SIZE);
            let key = <TaggedArrayBase<FixedArray, Object>>::get(self, entry_index + Self::ENTRY_KEY_INDEX as u32);
            if key.ne(Self::EMPTY_SENTINEL.base) {
                count = count.wrapping_add(1);
            }
            begin.inc();
        }
        count
    }

    /// Prints contents of the cache with a comment.
    pub unsafe fn print(&self, comment: Ptr<i8>) {}
}

impl DoubleStringCache {
    /// Iterates the table and computes the number of occupied entries.
    pub unsafe fn get_used_entries_count(&self) -> u32 {
        let mut count: u32 = 0;
        for entry in rt::each(self.begin(), self.end()) {
            if entry.value.load_3().ne(Self::EMPTY_SENTINEL.base) {
                count = count.wrapping_add(1);
            }
        }
        count
    }

    /// Prints contents of the cache with a comment.
    pub unsafe fn print(&self, comment: Ptr<i8>) {}
}
