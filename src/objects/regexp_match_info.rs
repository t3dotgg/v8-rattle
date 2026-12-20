// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/regexp-match-info-inl.h, src/objects/regexp-match-info.cc, src/objects/regexp-match-info.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, AllocationType, allocation_type};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::TaggedArrayBase_RegExpMatchInfo_Smi;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedMember_Object, TaggedMember_Smi, TaggedMember_String_};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, root_index};
use rt::offset_of;

impl RegExpMatchInfo {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Returns the number of captures, which is defined as the length of the
    /// matchIndices objects of the last match. matchIndices contains two indices
    /// for each capture (including the match itself), i.e. 2 * #captures + 2.
    #[inline]
    pub unsafe fn number_of_capture_registers(this: *const Self) -> i32 {
        (*this).number_of_capture_registers_.internal_load_const_f32e3().value()
    }

    #[inline]
    pub unsafe fn set_number_of_capture_registers(this: *mut Self, value: i32) {
        TaggedMember_Smi::store_Tagged_Smi(
            &raw mut (*this).number_of_capture_registers_,
            &raw mut (*this).base.base.base,
            Smi::FromInt(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Returns the subject string of the last match.
    #[inline]
    pub unsafe fn last_subject(this: *const Self) -> internal_Tagged_c3d49<String_, Tagged_HeapObject> {
        (*this).last_subject_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_last_subject(
        this: *mut Self,
        value: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_String_::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).last_subject_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    /// Like |last_subject|, but modifiable by the user.
    #[inline]
    pub unsafe fn last_input(this: *const Self) -> Tagged_Object { (*this).last_input_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_last_input(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::store_Tagged_Object(
            &raw mut (*this).last_input_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn capture(this: *const Self, index: i32) -> i32 {
        TaggedArrayBase_RegExpMatchInfo_Smi::internal_get_u32_const_cf41a(
            this as *const TaggedArrayBase_RegExpMatchInfo_Smi,
            index as u32,
        )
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

    pub unsafe fn New(isolate: *mut Isolate, capture_count: i32, allocation: AllocationType) -> DirectHandle<Self> {
        // TODO(375937549): Convert capacity and capture_count to uint32_t.
        let capacity = JSRegExp::RegistersForCaptureCount(capture_count);
        let mut no_gc = __Cr_optional_15d95::<internal_PerThreadAssertScopeEmpty_a2f5d<false>>::__Cr_new_0c043();
        let result = DirectHandle::<Self>::internal_new_T_674_f08ef(TaggedArrayBase_RegExpMatchInfo_Smi::internal_Allocate_Isolate_Isolate_ptr_u32_optional_DisallowGarbageCollect_15a24(isolate, capacity as u32, &raw mut no_gc, allocation, AllocationHint::new()));
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_RegExpMatchInfo_Smi::internal_RawFieldOfFirstElement_const_24353(
                result.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_RegExpMatchInfo_Smi,
            )
            .base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Smi::zero()),
            capacity as usize,
        );
        Self::set_number_of_capture_registers(result.op_arrow().internal_op_arrow_const_e867b().op_arrow(), capacity);
        Self::set_last_subject(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .internal_op_deref_const_a21ff(),
            ),
            SKIP_WRITE_BARRIER,
        );
        Self::set_last_input(
            result.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
            SKIP_WRITE_BARRIER,
        );
        result
    }

    pub unsafe fn ReserveCaptures(
        isolate: *mut Isolate,
        mut match_info: DirectHandle<Self>,
        capture_count: i32,
    ) -> DirectHandle<Self> {
        let required_capacity = JSRegExp::RegistersForCaptureCount(capture_count);
        let cap = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut TaggedArrayBase_RegExpMatchInfo_Smi::internal_capacity_const_1ff3a(
                match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase_RegExpMatchInfo_Smi,
            ),
        );
        if required_capacity as u32 > cap {
            let new_info = Self::New(isolate, capture_count, allocation_type::kYoung);
            TaggedArrayBase_RegExpMatchInfo_Smi::CopyElements_Tagged_RegExpMatchInfo(
                isolate,
                new_info.internal_op_deref_const_6bcd5(),
                0,
                match_info.internal_op_deref_const_6bcd5(),
                0,
                cap,
                TaggedArrayBase_RegExpMatchInfo_Smi::kDefaultMode,
            );
            match_info = new_info;
        }
        Self::set_number_of_capture_registers(
            match_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            required_capacity,
        );
        match_info
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpMatchInfo {
    pub base: TaggedArrayBase_RegExpMatchInfo_Smi,
    /// length_ / optional_padding_ live in FixedArrayBase.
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
