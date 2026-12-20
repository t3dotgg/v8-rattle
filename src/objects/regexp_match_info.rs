// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/regexp-match-info-inl.h, src/objects/regexp-match-info.cc, src/objects/regexp-match-info.h

use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::globals::{AllocationHint, AllocationType, allocation_type};
use crate::src::copies::lib::__optional::optional::optional_DisallowGarbageCollection;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle_RegExpMatchInfo;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::fixed_array::TaggedArrayBase_RegExpMatchInfo_Smi;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Object, Tagged_String_};
use crate::src::objects::tagged_field::{TaggedMember_Object, TaggedMember_Smi, TaggedMember_String_};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, root_index};
use std::mem::offset_of;

impl RegExpMatchInfo {
    #[inline]
    pub unsafe fn number_of_capture_registers(this: *const Self) -> i32 {
        (*this).number_of_capture_registers_.load().value()
    }

    #[inline]
    pub unsafe fn set_number_of_capture_registers(this: *mut Self, value: i32) {
        TaggedMember_Smi::store(
            &raw mut (*this).number_of_capture_registers_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn last_subject(this: *const Self) -> Tagged_String_ { (*this).last_subject_.load() }

    #[inline]
    pub unsafe fn set_last_subject(this: *mut Self, value: Tagged_String_, mode: WriteBarrierMode) {
        TaggedMember_String_::store(&raw mut (*this).last_subject_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn last_input(this: *const Self) -> Tagged_Object { (*this).last_input_.load() }

    #[inline]
    pub unsafe fn set_last_input(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store(&raw mut (*this).last_input_, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn capture(this: *const Self, index: i32) -> i32 {
        TaggedArrayBase_RegExpMatchInfo_Smi::get(this as *const TaggedArrayBase_RegExpMatchInfo_Smi, index as u32)
            .value()
    }

    #[inline]
    pub unsafe fn set_capture(this: *mut Self, index: i32, value: i32) {
        TaggedArrayBase_RegExpMatchInfo_Smi::set(
            this as *mut TaggedArrayBase_RegExpMatchInfo_Smi,
            index as u32,
            Smi::FromInt(value),
            TaggedArrayBase_RegExpMatchInfo_Smi::kDefaultMode,
        );
    }

    // static
    pub unsafe fn New(
        isolate: *mut Isolate,
        capture_count: i32,
        allocation: AllocationType,
    ) -> DirectHandle_RegExpMatchInfo {
        // TODO(375937549): Convert capacity and capture_count to uint32_t.
        let capacity = JSRegExp::RegistersForCaptureCount(capture_count);
        let mut no_gc = optional_DisallowGarbageCollection::new();
        let result =
            DirectHandle_RegExpMatchInfo::new_RegExpMatchInfo(TaggedArrayBase_RegExpMatchInfo_Smi::Allocate_Isolate(
                isolate,
                capacity as u32,
                &raw mut no_gc,
                allocation,
                AllocationHint::new(),
            ));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_RegExpMatchInfo_Smi::RawFieldOfFirstElement(
                result.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_RegExpMatchInfo_Smi
            )
            .base,
            Tagged_MaybeObject::new_Smi(Smi::zero()),
            capacity as usize,
        );
        Self::set_number_of_capture_registers(result.op_arrow().op_arrow().op_arrow(), capacity);
        Self::set_last_subject(
            result.op_arrow().op_arrow().op_arrow(),
            Tagged_String_::new_InternalizedString(
                FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory).op_deref(),
            ),
            SKIP_WRITE_BARRIER,
        );
        Self::set_last_input(
            result.op_arrow().op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn ReserveCaptures(
        isolate: *mut Isolate,
        mut match_info: DirectHandle_RegExpMatchInfo,
        capture_count: i32,
    ) -> DirectHandle_RegExpMatchInfo {
        let required_capacity = JSRegExp::RegistersForCaptureCount(capture_count);
        let cap = *SafeHeapObjectSize::base_value_a903e(&mut TaggedArrayBase_RegExpMatchInfo_Smi::capacity(
            match_info.op_arrow().op_arrow().op_arrow() as *const TaggedArrayBase_RegExpMatchInfo_Smi,
        ));
        if required_capacity as u32 > cap {
            let new_info = Self::New(isolate, capture_count, allocation_type::kYoung);
            TaggedArrayBase_RegExpMatchInfo_Smi::CopyElements(
                isolate,
                new_info.op_deref(),
                0,
                match_info.op_deref(),
                0,
                cap,
                TaggedArrayBase_RegExpMatchInfo_Smi::kDefaultMode,
            );
            match_info = new_info;
        }
        Self::set_number_of_capture_registers(match_info.op_arrow().op_arrow().op_arrow(), required_capacity);
        match_info
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchInfo {
    pub base: TaggedArrayBase_RegExpMatchInfo_Smi,
    // length_ / optional_padding_ live in FixedArrayBase.
    pub number_of_capture_registers_: TaggedMember_Smi,
    pub last_subject_: TaggedMember_String_,
    pub last_input_: TaggedMember_Object,
    pub flexible_array_member_data_: [TaggedMember_Smi; 0],
}

impl RegExpMatchInfo {
    pub const kMapRootIndex: RootIndex = root_index::kRegExpMatchInfoMap;

    #[inline]
    pub unsafe fn capture_start_index(capture_index: i32) -> i32 { capture_index.wrapping_mul(2) }

    #[inline]
    pub unsafe fn capture_end_index(capture_index: i32) -> i32 { capture_index.wrapping_mul(2).wrapping_add(1) }

    pub const kMinCapacity: u32 = 2;

    #[inline]
    pub unsafe fn OffsetOfDataStart_RegExpMatchInfo() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_Smi; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_Smi; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}
