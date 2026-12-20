// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/number-string-cache-inl.h, src/objects/number-string-cache.cc, src/objects/number-string-cache.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, allocation_type, kObjectAlignmentMask, kTaggedAligned, kTaggedSize, kUInt32Size,
};
use crate::src::copies::base::logging::{CmpLEImpl_u32_i32, CmpLEImpl_u32_u32, CmpLTImpl_i32_u32, CmpLTImpl_u32_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_UncheckedCast_Tagged_HeapObject_244_eea31,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode, kMaxCapacity};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::{Relaxed_MemsetTagged, Relaxed_MemsetTagged_CompressedObjectSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_MaybeObject, Tagged_Object, Tagged_Smi, Tagged_Union_Smi_String_, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{TaggedMember_Union_Smi_String_, UnalignedDoubleMember};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

impl SmiStringCache {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 {
        *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut <TaggedArrayBase<FixedArray, Object>>::internal_capacity_const_21945(
                this as *const TaggedArrayBase<FixedArray, Object>,
            ),
        ) / Self::kEntrySize
    }

    /// Returns entry index corresponding to given number.
    #[inline]
    pub unsafe fn GetEntryFor(this: *const Self, number: Tagged_Smi) -> InternalIndex {
        let hash = number.value() as u32;
        let mask = Self::capacity(this).wrapping_sub(1);
        InternalIndex::new((hash & mask) as usize)
    }

    #[inline]
    pub unsafe fn GetEntryFor_Isolate_ptr(isolate: *mut Isolate, number: Tagged_Smi) -> InternalIndex {
        Self::GetEntryFor(
            Factory::smi_string_cache(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            number,
        )
    }

    /// Attempt to find the number in a cache. In case of success, returns
    /// the string representation of the number. Otherwise returns undefined.
    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, entry: InternalIndex, number: Tagged_Smi) -> Handle<Object> {
        let factory = Isolate::factory(isolate);
        let cache = Factory::smi_string_cache(factory).internal_op_deref_const_a21ff();
        let entry_index = entry.as_uint32().wrapping_mul(Self::kEntrySize);
        let key = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            entry_index.wrapping_add(Self::kEntryKeyIndex as u32),
        );
        let match_ = key.base.op_eq::<1>(number.base);
        if (*v8_flags.p()).native_code_counters.to_bool() {
            let counters = Isolate::counters(isolate);
            StatsCounter::Increment(Counters::number_string_cache_smi_probes(counters), 1);
            if !match_ {
                StatsCounter::Increment(Counters::number_string_cache_smi_misses(counters), 1);
            }
        }
        if match_ {
            let string = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    cache.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    entry_index.wrapping_add(Self::kEntryValueIndex as u32),
                ),
                SourceLocation::CurrentIfDebug(),
            );
            return Handle::<Object>::new_T_172::<String_>(internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                string, isolate,
            ));
        }
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            factory as *mut FactoryBase<Factory>,
        ))
    }

    /// Puts <number, string> entry to the cache, potentially overwriting
    /// existing entry.
    #[inline]
    pub unsafe fn Set(
        isolate: *mut Isolate,
        mut entry: InternalIndex,
        number: Tagged_Smi,
        string: DirectHandle<String_>,
    ) {
        // Smi::zero() must never be put into this cache, one must read the value
        // from preallocated_number_string_table instead.
        let mut cache =
            DirectHandle::<Self>::internal_new_T_674_f08ef(Factory::smi_string_cache(Isolate::factory(isolate)));
        let mut entry_index = entry.as_uint32().wrapping_mul(Self::kEntrySize);
        // Switch to full-size mode if the entry is already occupied.
        if Self::capacity(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == Self::kInitialSize
            && <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<FixedArray, Object>,
                entry_index.wrapping_add(Self::kEntryKeyIndex as u32),
            )
            .base
            .op_ne::<1>(Self::kEmptySentinel.base)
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
            Heap::SetSmiStringCache(Isolate::heap(isolate), cache.internal_op_deref_const_6bcd5());
            entry = Self::GetEntryFor(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow(), number);
            entry_index = entry.as_uint32().wrapping_mul(Self::kEntrySize);
        }
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            entry_index.wrapping_add(Self::kEntryKeyIndex as u32),
            number,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            cache.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            entry_index.wrapping_add(Self::kEntryValueIndex as u32),
            Tagged_Object::new_TaggedImpl_1_usize(string.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: u32) -> DirectHandle<Self> {
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = DirectHandle::<Self>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<FixedArray, Self>(<TaggedArrayBase<FixedArray, Object>>::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_62a80(isolate, capacity.wrapping_mul(Self::kEntrySize), &raw mut no_gc, allocation_type::kOld, AllocationHint::new()), SourceLocation::CurrentIfDebug()));
        Self::Clear(result.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        result
    }

    /// Clears all entries in the table.
    /// Clears all entried in the table.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        Relaxed_MemsetTagged_CompressedObjectSlot(
            <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfFirstElement_const_04709(
                &raw const (*this).base.base,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Self::kEmptySentinel),
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                &mut <TaggedArrayBase<FixedArray, Object>>::internal_capacity_const_21945(
                    this as *const TaggedArrayBase<FixedArray, Object>,
                ),
            ) as usize,
        );
    }
}

impl DoubleStringCache {
    #[inline]
    pub unsafe fn GetEntryFor(number_bits: usize, capacity: u32) -> InternalIndex {
        let hash = number_bits as u32 ^ (number_bits >> 32) as u32;
        let mask = capacity.wrapping_sub(1);
        InternalIndex::new((hash & mask) as usize)
    }

    /// Returns entry index corresponding to given bitwise representation of
    /// a double value.
    #[inline]
    pub unsafe fn GetEntryFor_const(this: *const Self, number_bits: usize) -> InternalIndex {
        Self::GetEntryFor(number_bits, Self::capacity(this))
    }

    #[inline]
    pub unsafe fn GetEntryFor_Isolate_ptr(isolate: *mut Isolate, number_bits: usize) -> InternalIndex {
        Self::GetEntryFor_const(
            Factory::double_string_cache(Isolate::factory(isolate)).internal_op_arrow_const_e867b().op_arrow(),
            number_bits,
        )
    }

    /// Attempt to find the number in a cache by given bitwise representation.
    /// In case of success, returns the string representation of the number.
    /// Otherwise returns undefined.
    #[inline]
    pub unsafe fn Get(isolate: *mut Isolate, entry_index: InternalIndex, number_bits: usize) -> Handle<Object> {
        let factory = Isolate::factory(isolate);
        let cache = DirectHandle::<Self>::internal_new_T_674_f08ef(Factory::double_string_cache(factory));
        let entry = (Self::entries(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            as *mut DoubleStringCache_Entry)
            .offset(entry_index.as_uint32() as isize);
        let match_ = UnalignedDoubleMember::value_as_bits(&raw const (*entry).key_) == number_bits;
        if (*v8_flags.p()).native_code_counters.to_bool() {
            let counters = Isolate::counters(isolate);
            StatsCounter::Increment(Counters::number_string_cache_double_probes(counters), 1);
            if !match_ {
                StatsCounter::Increment(Counters::number_string_cache_double_misses(counters), 1);
            }
        }
        if match_ {
            let string = internal_Cast_T_SourceLocation_520_7b03b::<internal_Union_e13b5<Smi, String_>, String_>(
                (*entry).value_.internal_load_const_8b84d(),
                SourceLocation::CurrentIfDebug(),
            );
            return Handle::<Object>::new_T_172::<String_>(internal_handle_T_Isolate_ptr_72_3c72b::<String_>(
                string, isolate,
            ));
        }
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            factory as *mut FactoryBase<Factory>,
        ))
    }

    /// Puts <number, string> entry to the cache, potentially overwriting
    /// existing entry. The number is given in bitwise representation.
    #[inline]
    pub unsafe fn Set(
        isolate: *mut Isolate,
        mut entry_index: InternalIndex,
        number_bits: usize,
        string: DirectHandle<String_>,
    ) {
        let mut cache =
            DirectHandle::<Self>::internal_new_T_674_f08ef(Factory::double_string_cache(Isolate::factory(isolate)));
        let mut entry = (Self::entries(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            as *mut DoubleStringCache_Entry)
            .offset(entry_index.as_uint32() as isize);
        // Switch to full-size mode if the entry is already occupied.
        if Self::capacity(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == Self::kInitialSize as u32
            && (*entry).value_.internal_load_const_8b84d().base.base.op_ne::<1>(Self::kEmptySentinel.base)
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
            Heap::SetDoubleStringCache(Isolate::heap(isolate), cache.internal_op_deref_const_6bcd5());
            entry_index =
                Self::GetEntryFor_const(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow(), number_bits);
            entry = (Self::entries(cache.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                as *mut DoubleStringCache_Entry)
                .offset(entry_index.as_uint32() as isize);
        }
        UnalignedDoubleMember::set_value_as_bits(&raw mut (*entry).key_, number_bits);
        TaggedMember_Union_Smi_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*entry).value_,
            cache.internal_op_deref_const_6bcd5().op_deref() as *mut HeapObject,
            Tagged_Union_Smi_String_::internal_new_T_674_97d97::<String_>(string.internal_op_deref_const_6bcd5()),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn New_Isolate(isolate: *mut Isolate, capacity: i32) -> DirectHandle<Self> {
        let xs = internal_UncheckedCast_Tagged_HeapObject_244_eea31::<Self>(
            FactoryBase::<Factory>::internal_AllocateRawArray_i32_AllocationType_AllocationHint_AllocationAli_eb277(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                Self::SizeFor(capacity),
                allocation_type::kOld,
                AllocationHint::new(),
                kTaggedAligned,
            ),
        );
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        HeapObject::set_map_after_allocation::<Isolate>(
            xs.op_arrow() as *mut HeapObject,
            isolate,
            <internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(roots.double_string_cache_map()),
            SKIP_WRITE_BARRIER,
        );
        (*xs.op_arrow()).capacity_ = capacity as u32;
        Self::Clear(xs.op_arrow());
        DirectHandle::<Self>::internal_new_T_674_f08ef(internal_handle_T_Isolate_ptr_72_3c72b::<Self>(xs, isolate))
    }

    /// Clears all entries in the table.
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        const { assert!(size_of::<DoubleStringCache_Entry>() % kTaggedSize as usize == 0) };
        let data = Self::begin(this) as *mut u32;
        Relaxed_MemsetTagged(
            data,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Self::kEmptySentinel),
            (Self::capacity(this) as usize).wrapping_mul(size_of::<DoubleStringCache_Entry>() / kTaggedSize as usize),
        );
    }
}

impl SmiStringCache {
    /// Iterates the table and computes the number of occupied entries.
    pub unsafe fn GetUsedEntriesCount(this: *mut Self) -> u32 {
        let mut count: u32 = 0;
        let mut range_1 = InternalIndex_Range::new(Self::capacity(this) as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let entry = InternalIndex::op_deref(&raw mut begin_1);
            let entry_index = entry.as_uint32().wrapping_mul(Self::kEntrySize);
            let key = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                entry_index.wrapping_add(Self::kEntryKeyIndex as u32),
            );
            if key.base.op_ne::<1>(Self::kEmptySentinel.base) {
                count = count.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        count
    }

    /// Prints contents of the cache with a comment.
    pub unsafe fn Print(this: *mut Self, comment: *const i8) {}
}

impl DoubleStringCache {
    /// Iterates the table and computes the number of occupied entries.
    pub unsafe fn GetUsedEntriesCount(this: *mut Self) -> u32 {
        let mut count: u32 = 0;
        for entry in rt::each(Self::begin(this), Self::end(this)) {
            if (*entry).value_.internal_load_const_8b84d().base.base.op_ne::<1>(Self::kEmptySentinel.base) {
                count = count.wrapping_add(1);
            }
        }
        count
    }

    /// Prints contents of the cache with a comment.
    pub unsafe fn Print(this: *mut Self, comment: *const i8) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiStringCache {
    pub base: FixedArray,
}

impl SmiStringCache {
    /// Empty entries are initialized with this sentinel (both key and value).
    pub const kEmptySentinel: Tagged_Smi = Tagged_Smi { base: TaggedImpl::<1, usize> { ptr_: 0 } };

    pub const kEntryKeyIndex: i32 = 0;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntrySize: u32 = 2;

    pub const kInitialSize: u32 = 128;

    /// Maximal allowed capacity in number of entries.
    pub const kMaxCapacity: u32 = kMaxCapacity / Self::kEntrySize;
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
    /// Empty entries are initialized with this sentinel (both key and value).
    pub const kEmptySentinel: Tagged_Smi = Tagged_Smi { base: TaggedImpl::<1, usize> { ptr_: 0 } };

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
