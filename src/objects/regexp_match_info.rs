// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/regexp-match-info-inl.h, src/objects/regexp-match-info.cc, src/objects/regexp-match-info.h

use crate::lib::optional::optional;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::arguments::OffsetOfDataStart;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::{Objects, Objects_2};
use crate::src::objects::fixed_array::TaggedArrayBase;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::tagged::{Tagged, TaggedMaybeObject, TaggedObject};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchInfo {
    pub base: TaggedArrayBase<RegExpMatchInfo, Smi>,
    /// length / optional_padding live in FixedArrayBase.
    pub number_of_capture_registers: TaggedMember<Smi>,
    pub last_subject: TaggedMember<String>,
    pub last_input: TaggedMember<Object>,
    pub flexible_array_member_data: [TaggedMember<Smi>; 0],
}

impl RegExpMatchInfo {
    pub const MAP_ROOT_INDEX: RootIndex = RootIndex::RegExpMatchInfoMap;

    #[inline]
    pub unsafe fn capture_start_index(capture_index: i32) -> i32 { capture_index.wrapping_mul(2) }

    #[inline]
    pub unsafe fn capture_end_index(capture_index: i32) -> i32 { capture_index.wrapping_mul(2).wrapping_add(1) }

    pub const MIN_CAPACITY: u32 = 2;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember<Smi>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<Smi>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

impl OffsetOfDataStart for RegExpMatchInfo {
    #[inline(always)]
    unsafe fn offset_of_data_start() -> i32 { RegExpMatchInfo::offset_of_data_start() }
}

impl Objects<Smi, MainCage> for RegExpMatchInfo {
    #[inline(always)]
    unsafe fn objects(this: *const Self) -> *const [TaggedMember<Smi>; 0] { RegExpMatchInfo::objects_const(this) }
}

impl Objects_2<Smi> for RegExpMatchInfo {
    #[inline(always)]
    unsafe fn objects(this: *mut Self) -> *mut [TaggedMember<Smi>; 0] { RegExpMatchInfo::objects(this) }
}

impl RegExpMatchInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Returns the number of captures, which is defined as the length of the
    /// matchIndices objects of the last match. matchIndices contains two indices
    /// for each capture (including the match itself), i.e. 2 * #captures + 2.
    #[inline]
    pub unsafe fn number_of_capture_registers(this: *const Self) -> i32 {
        (*this).number_of_capture_registers.load_smi().value()
    }

    #[inline]
    pub unsafe fn set_number_of_capture_registers(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).number_of_capture_registers,
            &raw mut (*this).base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns the subject string of the last match.
    #[inline]
    pub unsafe fn last_subject(this: *const Self) -> Tagged<String> { (*this).last_subject.load() }

    #[inline]
    pub unsafe fn set_last_subject(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).last_subject, &raw mut (*this).base.base.base, value, mode);
    }

    /// Like |last_subject|, but modifiable by the user.
    #[inline]
    pub unsafe fn last_input(this: *const Self) -> TaggedObject { (*this).last_input.load_object() }

    #[inline]
    pub unsafe fn set_last_input(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).last_input, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn capture(this: *const Self, index: i32) -> i32 {
        <TaggedArrayBase<Self, Smi>>::get_regexp_match_info(this as *const TaggedArrayBase<Self, Smi>, index as u32)
            .value()
    }

    #[inline]
    pub unsafe fn set_capture(this: *mut Self, index: i32, value: i32) {
        <TaggedArrayBase<Self, Smi>>::set_value_regexp_match_info(
            this as *mut TaggedArrayBase<Self, Smi>,
            index as u32,
            Smi::from_int(value),
            <TaggedArrayBase<Self, Smi>>::DEFAULT_MODE,
        );
    }

    pub unsafe fn make(isolate: *mut Isolate, capture_count: i32, allocation: AllocationType) -> DirectHandle<Self> {
        // TODO(375937549): Convert capacity and capture_count to uint32_t.
        let capacity = JSRegExp::registers_for_capture_count(capture_count);
        let mut no_gc = optional::<PerThreadAssertScopeEmpty<false>>::new();
        let result = DirectHandle::<Self>::from_handle(<TaggedArrayBase<Self, Smi>>::allocate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(
            isolate,
            capacity as u32,
            &raw mut no_gc,
            allocation,
            AllocationHint::new(),
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base::<CompressedObjectSlot>(
            <TaggedArrayBase<Self, Smi>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(
                result.arrow().arrow().arrow() as *const TaggedArrayBase<Self, Smi>,
            )
            .base,
            TaggedMaybeObject::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        Self::set_number_of_capture_registers(result.arrow().arrow().arrow(), capacity);
        Self::set_last_subject(
            result.arrow().arrow().arrow(),
            <Tagged<String>>::from_tagged::<InternalizedString>(
                FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>).deref(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        Self::set_last_input(
            result.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn reserve_captures(
        isolate: *mut Isolate,
        mut match_info: DirectHandle<Self>,
        capture_count: i32,
    ) -> DirectHandle<Self> {
        let required_capacity = JSRegExp::registers_for_capture_count(capture_count);
        let cap = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut <TaggedArrayBase<Self, Smi>>::capacity(
            match_info.arrow().arrow().arrow() as *const TaggedArrayBase<Self, Smi>,
        ));
        if required_capacity as u32 > cap {
            let new_info = Self::make(isolate, capture_count, AllocationType::Young);
            <TaggedArrayBase<Self, Smi>>::copy_elements::<CompressedObjectSlot>(
                isolate,
                new_info.deref(),
                0,
                match_info.deref(),
                0,
                cap,
                <TaggedArrayBase<Self, Smi>>::DEFAULT_MODE,
            );
            match_info = new_info;
        }
        Self::set_number_of_capture_registers(match_info.arrow().arrow().arrow(), required_capacity);
        match_info
    }
}
