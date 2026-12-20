// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/data-handler-inl.h, src/objects/data-handler.h

use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedMaybeObject, TaggedSmi, TaggedSmiUnionCell, TaggedSmiUnionCode};
use crate::src::objects::tagged_field::{TaggedMember, TaggedMemberSmiCell, TaggedMemberSmiCode};
use crate::src::objects::union::UnionHeapObject;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandler {
    pub base: Struct,
    pub smi_handler: TaggedMemberSmiCode,
    pub validity_cell: TaggedMemberSmiCell,
    pub flexible_array_member_data: [TaggedMember<UnionHeapObject>; 0],
}

impl DataHandler {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const [TaggedMember<UnionHeapObject>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut [TaggedMember<UnionHeapObject>; 0] {
        &raw mut (*this).flexible_array_member_data
    }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn offset_of(index: i32) -> i32 {
        Self::offset_of_data_start().wrapping_add(index.wrapping_mul(size_of::<TaggedMember<UnionHeapObject>>() as i32))
    }

    /// [smi_handler]: A Smi which encodes a handler or Code object
    /// (we still use code handlers for accessing lexical environment variables,
    /// but soon only smi handlers will remain). See LoadHandler and StoreHandler
    /// for details about encoding.
    #[inline]
    pub unsafe fn smi_handler(this: *const Self) -> TaggedSmiUnionCode { (*this).smi_handler.load_3() }

    #[inline]
    pub unsafe fn set_smi_handler(this: *mut Self, value: TaggedSmi) {
        TaggedMemberSmiCode::store_heap_object_ptr_2(
            &raw mut (*this).smi_handler,
            &raw mut (*this).base.base,
            TaggedSmiUnionCode::from_tagged_smi(value),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_smi_handler_code(this: *mut Self, value: Tagged<Code>) {
        TaggedMemberSmiCode::store_heap_object_ptr_2(
            &raw mut (*this).smi_handler,
            &raw mut (*this).base.base,
            TaggedSmiUnionCode::from_tagged::<Code>(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [validity_cell]: A validity Cell that guards prototype chain modifications.
    #[inline]
    pub unsafe fn validity_cell(this: *const Self) -> TaggedSmiUnionCell { (*this).validity_cell.load_3() }

    #[inline]
    pub unsafe fn set_validity_cell(this: *mut Self, value: TaggedSmiUnionCell, mode: WriteBarrierMode) {
        TaggedMemberSmiCell::store_heap_object_ptr_2(
            &raw mut (*this).validity_cell,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// Returns number of optional data fields available in the object.
    #[inline]
    pub unsafe fn data_field_count(this: *const Self) -> i32 {
        (Map::instance_size(HeapObject::map(&raw const (*this).base.base).arrow())
            .wrapping_sub(Self::offset_of_data_start()) as usize
            / size_of::<TaggedMember<UnionHeapObject>>()) as i32
    }

    /// [data1-3]: These are optional general-purpose fields whose content and
    /// presence depends on the handler kind.
    /// Relaxed loads are used since background compilers may read these fields
    /// concurrently.
    #[inline]
    pub unsafe fn data1(this: *const Self) -> TaggedMaybeObject {
        <TaggedMember<UnionHeapObject>>::relaxed_load::<TaggedMaybeObject>(
            (Self::data_const(this) as *const TaggedMember<UnionHeapObject>).add(0),
        )
    }

    #[inline]
    pub unsafe fn set_data1(this: *mut Self, value: TaggedMaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<UnionHeapObject>>::store_heap_object_ptr_3(
            (Self::data(this) as *mut TaggedMember<UnionHeapObject>).add(0),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data2(this: *const Self) -> TaggedMaybeObject {
        <TaggedMember<UnionHeapObject>>::relaxed_load::<TaggedMaybeObject>(
            (Self::data_const(this) as *const TaggedMember<UnionHeapObject>).add(1),
        )
    }

    #[inline]
    pub unsafe fn set_data2(this: *mut Self, value: TaggedMaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<UnionHeapObject>>::store_heap_object_ptr_3(
            (Self::data(this) as *mut TaggedMember<UnionHeapObject>).add(1),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data3(this: *const Self) -> TaggedMaybeObject {
        <TaggedMember<UnionHeapObject>>::relaxed_load::<TaggedMaybeObject>(
            (Self::data_const(this) as *const TaggedMember<UnionHeapObject>).add(2),
        )
    }

    #[inline]
    pub unsafe fn set_data3(this: *mut Self, value: TaggedMaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<UnionHeapObject>>::store_heap_object_ptr_3(
            (Self::data(this) as *mut TaggedMember<UnionHeapObject>).add(2),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data4(this: *const Self) -> TaggedMaybeObject {
        <TaggedMember<UnionHeapObject>>::relaxed_load::<TaggedMaybeObject>(
            (Self::data_const(this) as *const TaggedMember<UnionHeapObject>).add(3),
        )
    }

    #[inline]
    pub unsafe fn set_data4(this: *mut Self, value: TaggedMaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<UnionHeapObject>>::store_heap_object_ptr_3(
            (Self::data(this) as *mut TaggedMember<UnionHeapObject>).add(3),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_data5(this: *mut Self, value: TaggedMaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<UnionHeapObject>>::store_heap_object_ptr_3(
            (Self::data(this) as *mut TaggedMember<UnionHeapObject>).add(4),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}
