// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/data-handler-inl.h, src/objects/data-handler.h

use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{
    Tagged_MaybeObject, Tagged_Smi, Tagged_Union_Smi_Cell, Tagged_Union_Smi_Code, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMember_Union_Smi_Cell, TaggedMember_Union_Smi_Code};
use crate::src::objects::union::MaybeObject;
use rt::offset_of;

impl DataHandler {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn OffsetOf(index: i32) -> i32 {
        Self::OffsetOfDataStart_DataHandler()
            .wrapping_add(index.wrapping_mul(size_of::<TaggedMember<MaybeObject>>() as i32))
    }

    /// [smi_handler]: A Smi which encodes a handler or Code object
    /// (we still use code handlers for accessing lexical environment variables,
    /// but soon only smi handlers will remain). See LoadHandler and StoreHandler
    /// for details about encoding.
    #[inline]
    pub unsafe fn smi_handler(this: *const Self) -> Tagged_Union_Smi_Code {
        (*this).smi_handler_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_smi_handler(this: *mut Self, value: Tagged_Smi) {
        TaggedMember_Union_Smi_Code::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).smi_handler_,
            &raw mut (*this).base.base,
            Tagged_Union_Smi_Code::internal_new_Tagged_Smi_674_36c61(value),
            SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_smi_handler_Tagged_Code(
        this: *mut Self,
        value: internal_Tagged_c3d49<Code>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Union_Smi_Code::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).smi_handler_,
            &raw mut (*this).base.base,
            Tagged_Union_Smi_Code::internal_new_T_674_97d97::<Code>(value),
            UPDATE_WRITE_BARRIER,
        );
    }

    /// [validity_cell]: A validity Cell that guards prototype chain modifications.
    #[inline]
    pub unsafe fn validity_cell(this: *const Self) -> Tagged_Union_Smi_Cell {
        (*this).validity_cell_.internal_load_const_8b84d()
    }

    #[inline]
    pub unsafe fn set_validity_cell(this: *mut Self, value: Tagged_Union_Smi_Cell, mode: WriteBarrierMode) {
        TaggedMember_Union_Smi_Cell::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            &raw mut (*this).validity_cell_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// Returns number of optional data fields available in the object.
    #[inline]
    pub unsafe fn data_field_count(this: *const Self) -> i32 {
        (Map::instance_size(HeapObject::map(&raw const (*this).base.base).op_arrow())
            .wrapping_sub(Self::OffsetOfDataStart_DataHandler()) as usize
            / size_of::<TaggedMember<MaybeObject>>()) as i32
    }

    /// [data1-3]: These are optional general-purpose fields whose content and
    /// presence depends on the handler kind.
    /// Relaxed loads are used since background compilers may read these fields
    /// concurrently.
    #[inline]
    pub unsafe fn data1(this: *const Self) -> Tagged_MaybeObject {
        <TaggedMember<MaybeObject>>::internal_Relaxed_Load_const_40835(
            (Self::data_const(this) as *const TaggedMember<MaybeObject>).add(0),
        )
    }

    #[inline]
    pub unsafe fn set_data1(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<MaybeObject>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_2bccf(
            (Self::data(this) as *mut TaggedMember<MaybeObject>).add(0),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data2(this: *const Self) -> Tagged_MaybeObject {
        <TaggedMember<MaybeObject>>::internal_Relaxed_Load_const_40835(
            (Self::data_const(this) as *const TaggedMember<MaybeObject>).add(1),
        )
    }

    #[inline]
    pub unsafe fn set_data2(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<MaybeObject>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_2bccf(
            (Self::data(this) as *mut TaggedMember<MaybeObject>).add(1),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data3(this: *const Self) -> Tagged_MaybeObject {
        <TaggedMember<MaybeObject>>::internal_Relaxed_Load_const_40835(
            (Self::data_const(this) as *const TaggedMember<MaybeObject>).add(2),
        )
    }

    #[inline]
    pub unsafe fn set_data3(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<MaybeObject>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_2bccf(
            (Self::data(this) as *mut TaggedMember<MaybeObject>).add(2),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data4(this: *const Self) -> Tagged_MaybeObject {
        <TaggedMember<MaybeObject>>::internal_Relaxed_Load_const_40835(
            (Self::data_const(this) as *const TaggedMember<MaybeObject>).add(3),
        )
    }

    #[inline]
    pub unsafe fn set_data4(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<MaybeObject>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_2bccf(
            (Self::data(this) as *mut TaggedMember<MaybeObject>).add(3),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_data5(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<MaybeObject>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_2bccf(
            (Self::data(this) as *mut TaggedMember<MaybeObject>).add(4),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandler {
    pub base: Struct,
    pub smi_handler_: TaggedMember_Union_Smi_Code,
    pub validity_cell_: TaggedMember_Union_Smi_Cell,
    pub flexible_array_member_data_: [TaggedMember<MaybeObject>; 0],
}

impl DataHandler {
    #[inline]
    pub unsafe fn OffsetOfDataStart_DataHandler() -> i32 { offset_of!(Self, flexible_array_member_data_) as i32 }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const [TaggedMember<MaybeObject>; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut [TaggedMember<MaybeObject>; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}
