// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/regexp-match-info-inl.h, src/objects/regexp-match-info.cc, src/objects/regexp-match-info.h

use crate::lib::optional::optional_3;
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::fixed_array::TaggedArrayBase;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(RegExpMatchInfo, base: TaggedArrayBase<RegExpMatchInfo, Smi>);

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
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<Smi>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<Smi>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(RegExpMatchInfo as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

impl RegExpMatchInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Returns the number of captures, which is defined as the length of the
    /// matchIndices objects of the last match. matchIndices contains two indices
    /// for each capture (including the match itself), i.e. 2 * #captures + 2.
    #[inline]
    pub unsafe fn number_of_capture_registers(&self) -> i32 { self.number_of_capture_registers.load_smi().value() }

    #[inline]
    pub unsafe fn set_number_of_capture_registers(&self, value: i32) {
        self.number_of_capture_registers.store_smi(
            self.base.base.base.p(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns the subject string of the last match.
    #[inline]
    pub unsafe fn last_subject(&self) -> Tagged<String> { self.last_subject.load() }

    #[inline]
    pub unsafe fn set_last_subject(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.last_subject.store(self.base.base.base.p(), value, mode);
    }

    /// Like |last_subject|, but modifiable by the user. Undefined as long as it is
    /// the same as |last_subject|.
    #[inline]
    pub unsafe fn last_input(&self) -> TaggedObject { self.last_input.load_object() }

    #[inline]
    pub unsafe fn set_last_input(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.last_input.store_object(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn capture(&self, index: i32) -> i32 { self.get(index as u32).value() }

    #[inline]
    pub unsafe fn set_capture(&self, index: i32, value: i32) {
        self.set_value(index as u32, Smi::from_int(value), <TaggedArrayBase<Self, Smi>>::DEFAULT_MODE);
    }

    pub unsafe fn make(isolate: Ptr<Isolate>, capture_count: i32, allocation: AllocationType) -> DirectHandle<Self> {
        // TODO(375937549): Convert capacity and capture_count to uint32_t.
        let capacity = JSRegExp::registers_for_capture_count(capture_count);
        rt::dcheck!(capacity >= 0);
        rt::dcheck!(capacity as u32 >= Self::MIN_CAPACITY);
        let mut no_gc = optional_3::<DisallowGarbageCollection>::new();
        let result = <DirectHandle<Self>>::from_handle(<TaggedArrayBase<Self, Smi>>::allocate::<
            { Self::MAP_ROOT_INDEX as u16 },
        >(
            isolate,
            capacity as u32,
            no_gc.p(),
            allocation,
            AllocationHint::new(),
        ));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        memset_tagged_slot_base(
            result.raw_field_of_first_element().base,
            TaggedUnion::from_tagged_smi(Smi::zero()),
            capacity as usize,
        );
        result.set_number_of_capture_registers(capacity);
        result.set_last_subject(
            Tagged::from_tagged(isolate.factory().empty_string().deref()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        result.set_last_input(
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn reserve_captures(
        isolate: Ptr<Isolate>,
        mut match_info: DirectHandle<Self>,
        capture_count: i32,
    ) -> DirectHandle<Self> {
        let required_capacity = JSRegExp::registers_for_capture_count(capture_count);
        rt::dcheck!(required_capacity >= 0);
        let cap = *Ptr::to(&mut match_info.capacity()).value_move();
        if required_capacity as u32 > cap {
            let new_info = Self::make(isolate, capture_count, AllocationType::Young);
            <TaggedArrayBase<Self, Smi>>::copy_elements(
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
        match_info.set_number_of_capture_registers(required_capacity);
        match_info
    }
}
