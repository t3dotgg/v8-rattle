// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/number-string-cache-inl.h, src/objects/number-string-cache.cc, src/objects/number-string-cache.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{
    AllocationHint, allocation_type, kObjectAlignmentMask, kTaggedAligned, kTaggedSize, kUInt32Size,
};
use crate::src::copies::base::logging::{CmpLEImpl_u32_i32, CmpLEImpl_u32_u32, CmpLTImpl_i32_u32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__optional::optional::optional_DisallowGarbageCollection;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_DoubleStringCache, DirectHandle_SmiStringCache, DirectHandle_String_, Handle_Object,
    handle_DoubleStringCache, handle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::casting::{
    Cast_SmiStringCache_FixedArray_Handle, Cast_String__Object_Tagged, Cast_String__Union_Smi_String__Tagged,
    UncheckedCast_DoubleStringCache_HeapObject_Tagged_HeapObject,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::slots::{Relaxed_MemsetTagged, Relaxed_MemsetTagged_CompressedObjectSlot};
use crate::src::objects::tagged::{
    Tagged_Map, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, Tagged_SmiStringCache, Tagged_Union_Smi_String_,
};
use crate::src::objects::tagged_field::{TaggedMember_Union_Smi_String_, UnalignedDoubleMember};
use crate::src::objects::tagged_impl::TaggedImpl_1_usize;
use crate::src::roots::roots::ReadOnlyRoots;
use std::mem::offset_of;

impl SmiStringCache {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 {
        *SafeHeapObjectSize::base_value_a903e(&mut TaggedArrayBase_FixedArray_Object::capacity(
            this as *const TaggedArrayBase_FixedArray_Object,
        )) / Self::kEntrySize
    }

    #[inline]
    pub unsafe fn GetEntryFor(this: *const Self, number: Tagged_Smi) -> InternalIndex {
        let hash = number.value() as u32;
        let mask: u32 = Self::capacity(this).wrapping_sub(1);
        InternalIndex::new((hash & mask) as usize)
    }

    // static
    #[inline]
    pub unsafe fn GetEntryFor_Isolate_ptr(isolate: *mut Isolate, number: Tagged_Smi) -> InternalIndex {
        Self::GetEntryFor(Factory::smi_string_cache(Isolate::factory(isolate)).op_arrow().op_arrow(), number)
    }

    // static
    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, entry: InternalIndex, number: Tagged_Smi) -> Handle_Object {
        let factory = Isolate::factory(isolate);
        let cache: Tagged_SmiStringCache = Factory::smi_string_cache(factory).op_deref();
        let entry_index: u32 = entry.as_uint32().wrapping_mul(Self::kEntrySize);
        let key = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*cache.op_arrow()).base.base,
            entry_index.wrapping_add(Self::kEntryKeyIndex as u32),
        );
        let match_: bool = key.base.op_eq_1_usize(number.base);
        if (*v8_flags.p()).native_code_counters.to_bool() {
            let counters = Isolate::counters(isolate);
            StatsCounter::Increment(Counters::number_string_cache_smi_probes(counters), 1);
            if !match_ {
                StatsCounter::Increment(Counters::number_string_cache_smi_misses(counters), 1);
            }
        }
        if match_ {
            let string = Cast_String__Object_Tagged(
                TaggedArrayBase_FixedArray_Object::get(
                    &raw const (*cache.op_arrow()).base.base,
                    entry_index.wrapping_add(Self::kEntryValueIndex as u32),
                ),
                SourceLocation::CurrentIfDebug(),
            );
            return Handle_Object::new_String_(handle_String_(string, isolate));
        }
        Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(factory as *mut FactoryBase_Factory))
    }

    // static
    #[inline]
    pub unsafe fn Set(
        isolate: *mut Isolate,
        mut entry: InternalIndex,
        number: Tagged_Smi,
        string: DirectHandle_String_,
    ) {
        let mut cache =
            DirectHandle_SmiStringCache::new_SmiStringCache(Factory::smi_string_cache(Isolate::factory(isolate)));
        let mut entry_index: u32 = entry.as_uint32().wrapping_mul(Self::kEntrySize);
        // Switch to full-size mode if the entry is already occupied.
        if Self::capacity(cache.op_arrow().op_arrow().op_arrow()) == Self::kInitialSize
            && TaggedArrayBase_FixedArray_Object::get(
                &raw const (*cache.op_arrow().op_arrow().op_arrow()).base.base,
                entry_index.wrapping_add(Self::kEntryKeyIndex as u32),
            )
            .base
            .op_ne_1_usize(Self::kEmptySentinel.base)
            && !Isolate::MemorySaverModeEnabled(isolate)
        {
            // Allocate full-size cache, recompute the entry and proceed with adding
            // the entry.
            let full_size = bit_ceil_u32((*v8_flags.p()).smi_string_cache_size.value());
            let _cmp = CmpLTImpl_u32_u32(Self::kInitialSize, full_size);
            rt::check!(_cmp, V8_Fatal, c"kInitialSize < full_size");
            let _cmp = CmpLEImpl_u32_u32(full_size, Self::kMaxCapacity);
            rt::check!(_cmp, V8_Fatal, c"full_size <= kMaxCapacity");
            // TODO(ishell): consider copying entries from previous table.
            cache = Self::New_Isolate(isolate, full_size);
            Heap::SetSmiStringCache(Isolate::heap(isolate), cache.op_deref());
            entry = Self::GetEntryFor(cache.op_arrow().op_arrow().op_arrow(), number);
            entry_index = entry.as_uint32().wrapping_mul(Self::kEntrySize);
        }
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*cache.op_arrow().op_arrow().op_arrow()).base.base,
            entry_index.wrapping_add(Self::kEntryKeyIndex as u32),
            number,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*cache.op_arrow().op_arrow().op_arrow()).base.base,
            entry_index.wrapping_add(Self::kEntryValueIndex as u32),
            Tagged_Object::new_TaggedImpl_1_usize(string.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }

    // static
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32) -> DirectHandle_SmiStringCache {
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result = DirectHandle_SmiStringCache::new_SmiStringCache(Cast_SmiStringCache_FixedArray_Handle(
            TaggedArrayBase_FixedArray_Object::Allocate_Isolate(
                isolate,
                capacity.wrapping_mul(Self::kEntrySize),
                &raw mut no_gc,
                allocation_type::kOld,
                AllocationHint::new(),
            ),
            SourceLocation::CurrentIfDebug(),
        ));
        Self::Clear(result.op_arrow().op_arrow().op_arrow());
        result
    }

    // Clears all entried in the table.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        Relaxed_MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(&raw const (*this).base.base).base,
            Tagged_MaybeObject::new_Smi(Self::kEmptySentinel),
            *SafeHeapObjectSize::base_value_a903e(&mut TaggedArrayBase_FixedArray_Object::capacity(
                this as *const TaggedArrayBase_FixedArray_Object,
            )) as usize,
        );
    }
}

impl DoubleStringCache {
    // static
    #[inline]
    pub unsafe fn GetEntryFor(number_bits: usize, capacity: u32) -> InternalIndex {
        let hash: u32 = number_bits as u32 ^ (number_bits >> 32) as u32;
        let mask: u32 = capacity.wrapping_sub(1);
        InternalIndex::new((hash & mask) as usize)
    }

    #[inline]
    pub unsafe fn GetEntryFor_const(this: *const Self, number_bits: usize) -> InternalIndex {
        Self::GetEntryFor(number_bits, Self::capacity(this))
    }

    // static
    #[inline]
    pub unsafe fn GetEntryFor_Isolate_ptr(isolate: *mut Isolate, number_bits: usize) -> InternalIndex {
        Self::GetEntryFor_const(
            Factory::double_string_cache(Isolate::factory(isolate)).op_arrow().op_arrow(),
            number_bits,
        )
    }

    // static
    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, entry_index: InternalIndex, number_bits: usize) -> Handle_Object {
        let factory = Isolate::factory(isolate);
        let cache = DirectHandle_DoubleStringCache::new_DoubleStringCache(Factory::double_string_cache(factory));
        let entry: *mut DoubleStringCache_Entry = (Self::entries(cache.op_arrow().op_arrow().op_arrow())
            as *mut DoubleStringCache_Entry)
            .offset(entry_index.as_uint32() as isize);
        let match_: bool = UnalignedDoubleMember::value_as_bits(&raw const (*entry).key_) == number_bits;
        if (*v8_flags.p()).native_code_counters.to_bool() {
            let counters = Isolate::counters(isolate);
            StatsCounter::Increment(Counters::number_string_cache_double_probes(counters), 1);
            if !match_ {
                StatsCounter::Increment(Counters::number_string_cache_double_misses(counters), 1);
            }
        }
        if match_ {
            let string =
                Cast_String__Union_Smi_String__Tagged((*entry).value_.load(), SourceLocation::CurrentIfDebug());
            return Handle_Object::new_String_(handle_String_(string, isolate));
        }
        Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(factory as *mut FactoryBase_Factory))
    }

    // static
    #[inline]
    pub unsafe fn Set(
        isolate: *mut Isolate,
        mut entry_index: InternalIndex,
        number_bits: usize,
        string: DirectHandle_String_,
    ) {
        let mut cache = DirectHandle_DoubleStringCache::new_DoubleStringCache(Factory::double_string_cache(
            Isolate::factory(isolate),
        ));
        let mut entry: *mut DoubleStringCache_Entry = (Self::entries(cache.op_arrow().op_arrow().op_arrow())
            as *mut DoubleStringCache_Entry)
            .offset(entry_index.as_uint32() as isize);
        // Switch to full-size mode if the entry is already occupied.
        if Self::capacity(cache.op_arrow().op_arrow().op_arrow()) == Self::kInitialSize as u32
            && (*entry).value_.load().base.base.op_ne_1_usize(Self::kEmptySentinel.base)
            && !Isolate::MemorySaverModeEnabled(isolate)
        {
            // Allocate full-size cache, recompute the entry and proceed with adding
            // the entry.
            let full_size = bit_ceil_u32((*v8_flags.p()).double_string_cache_size.value());
            let _cmp = CmpLTImpl_i32_u32(Self::kInitialSize, full_size);
            rt::check!(_cmp, V8_Fatal, c"kInitialSize < full_size");
            let _cmp = CmpLEImpl_u32_i32(full_size, Self::kMaxCapacity);
            rt::check!(_cmp, V8_Fatal, c"full_size <= kMaxCapacity");
            cache = Self::New_Isolate(isolate, full_size as i32);
            Heap::SetDoubleStringCache(Isolate::heap(isolate), cache.op_deref());
            entry_index = Self::GetEntryFor_const(cache.op_arrow().op_arrow().op_arrow(), number_bits);
            entry = (Self::entries(cache.op_arrow().op_arrow().op_arrow()) as *mut DoubleStringCache_Entry)
                .offset(entry_index.as_uint32() as isize);
        }
        UnalignedDoubleMember::set_value_as_bits(&raw mut (*entry).key_, number_bits);
        TaggedMember_Union_Smi_String_::store(
            &raw mut (*entry).value_,
            cache.op_deref().op_deref() as *mut HeapObject,
            Tagged_Union_Smi_String_::new_String_(string.op_deref()),
            UPDATE_WRITE_BARRIER,
        );
    }

    // static
    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: i32) -> DirectHandle_DoubleStringCache {
        let xs = UncheckedCast_DoubleStringCache_HeapObject_Tagged_HeapObject(FactoryBase_Factory::AllocateRawArray(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Self::SizeFor(capacity),
            allocation_type::kOld,
            AllocationHint::new(),
            kTaggedAligned,
        ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        HeapObject::set_map_after_allocation_Isolate(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            Tagged_Map::new_ReadOnly_Map(roots.double_string_cache_map()),
            SKIP_WRITE_BARRIER,
        );
        (*xs.op_arrow()).capacity_ = capacity as u32;
        Self::Clear(xs.op_arrow());
        DirectHandle_DoubleStringCache::new_DoubleStringCache(handle_DoubleStringCache(xs, isolate))
    }

    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        let data = Self::begin(this) as *mut u32;
        Relaxed_MemsetTagged(
            data,
            Tagged_MaybeObject::new_Smi(Self::kEmptySentinel),
            (Self::capacity(this) as usize).wrapping_mul(size_of::<DoubleStringCache_Entry>() / kTaggedSize as usize),
        );
    }
}

impl SmiStringCache {
    pub unsafe fn GetUsedEntriesCount(this: *mut Self) -> u32 {
        let mut count: u32 = 0;
        let mut range_1 = InternalIndex_Range::new(Self::capacity(this) as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let entry = InternalIndex::op_deref(&raw mut begin_1);
            let entry_index: u32 = entry.as_uint32().wrapping_mul(Self::kEntrySize);
            let key = TaggedArrayBase_FixedArray_Object::get(
                &raw const (*this).base.base,
                entry_index.wrapping_add(Self::kEntryKeyIndex as u32),
            );
            if key.base.op_ne_1_usize(Self::kEmptySentinel.base) {
                count = count.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        count
    }

    pub unsafe fn Print(this: *mut Self, comment: *const i8) {}
}

impl DoubleStringCache {
    pub unsafe fn GetUsedEntriesCount(this: *mut Self) -> u32 {
        let mut count: u32 = 0;
        let range_1: *mut Self = this;
        for entry in rt::each(Self::begin(range_1), Self::end(range_1)) {
            if (*entry).value_.load().base.base.op_ne_1_usize(Self::kEmptySentinel.base) {
                count = count.wrapping_add(1);
            }
        }
        count
    }

    pub unsafe fn Print(this: *mut Self, comment: *const i8) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiStringCache {
    pub base: FixedArray,
}

impl SmiStringCache {
    // Empty entries are initialized with this sentinel (both key and value).
    pub const kEmptySentinel: Tagged_Smi = Tagged_Smi { base: TaggedImpl_1_usize { ptr_: 0 } };

    pub const kEntryKeyIndex: i32 = 0;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntrySize: u32 = 2;

    pub const kInitialSize: u32 = 128;

    // Maximal allowed capacity in number of entries.
    pub const kMaxCapacity: u32 = TaggedArrayBase_FixedArray_Object::kMaxCapacity / Self::kEntrySize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringCache {
    pub base: HeapObject,
    pub capacity_: u32,
    pub flexible_array_member_data_: [DoubleStringCache_Entry; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoubleStringCache_Entry {
    pub key_: UnalignedDoubleMember,
    pub value_: TaggedMember_Union_Smi_String_,
}

impl DoubleStringCache {
    // Empty entries are initialized with this sentinel (both key and value).
    pub const kEmptySentinel: Tagged_Smi = Tagged_Smi { base: TaggedImpl_1_usize { ptr_: 0 } };

    pub const kInitialSize: i32 = 128;

    pub const kMaxCapacity: i32 = 0x2000;

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { (*this).capacity_ }

    #[inline]
    pub unsafe fn AllocatedSize(this: *const Self) -> i32 { Self::SizeFor(Self::capacity(this) as i32) }

    #[inline]
    pub unsafe fn SizeFor(length: i32) -> i32 {
        ((Self::OffsetOfElementAt(length) as isize).wrapping_add(kObjectAlignmentMask) & !kObjectAlignmentMask) as i32
    }

    #[inline]
    pub unsafe fn OffsetOfElementAt(index: i32) -> i32 {
        (size_of::<HeapObject>() + kUInt32Size as usize)
            .wrapping_add((index as usize).wrapping_mul(size_of::<DoubleStringCache_Entry>())) as i32
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DoubleStringCache_Entry {
        (Self::entries(this) as *mut DoubleStringCache_Entry).add(0)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DoubleStringCache_Entry {
        (Self::entries(this) as *mut DoubleStringCache_Entry).offset((*this).capacity_ as isize)
    }

    #[inline]
    pub unsafe fn OffsetOfDataStart_DoubleStringCache() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn entries(this: *mut Self) -> *mut [DoubleStringCache_Entry; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}
