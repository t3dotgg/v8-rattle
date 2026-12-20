// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/data-handler-inl.h, src/objects/data-handler.h

use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::objects::cell::Cell;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{MaybeObject, Union};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataHandler {
    pub base: Struct,
    pub smi_handler: TaggedMember<Union<Smi, Code>>,
    pub validity_cell: TaggedMember<Union<Smi, Cell>>,
    pub flexible_array_member_data: [TaggedMember<MaybeObject>; 0],
}

impl DataHandler {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const [TaggedMember<MaybeObject>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut [TaggedMember<MaybeObject>; 0] {
        &raw mut (*this).flexible_array_member_data
    }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn offset_of(index: i32) -> i32 {
        Self::offset_of_data_start().wrapping_add(index.wrapping_mul(size_of::<TaggedMember<MaybeObject>>() as i32))
    }

    /// [smi_handler]: A Smi which encodes a handler or Code object
    /// (we still use code handlers for accessing lexical environment variables,
    /// but soon only smi handlers will remain). See LoadHandler and StoreHandler
    /// for details about encoding.
    #[inline]
    pub unsafe fn smi_handler(this: *const Self) -> TaggedUnion<Union<Smi, Code>, TaggedObject> {
        (*this).smi_handler.load_3()
    }

    #[inline]
    pub unsafe fn set_smi_handler(this: *mut Self, value: TaggedSmi) {
        <TaggedMember<Union<Smi, Code>>>::store_heap_object_ptr_2(
            &raw mut (*this).smi_handler,
            &raw mut (*this).base.base,
            TaggedUnion::<Union<Smi, Code>, TaggedObject>::from_tagged_smi(value),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_smi_handler_code(this: *mut Self, value: Tagged<Code>) {
        <TaggedMember<Union<Smi, Code>>>::store_heap_object_ptr_2(
            &raw mut (*this).smi_handler,
            &raw mut (*this).base.base,
            TaggedUnion::<Union<Smi, Code>, TaggedObject>::from_tagged::<Code>(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// [validity_cell]: A validity Cell that guards prototype chain modifications.
    #[inline]
    pub unsafe fn validity_cell(this: *const Self) -> TaggedUnion<Union<Smi, Cell>, TaggedObject> {
        (*this).validity_cell.load_3()
    }

    #[inline]
    pub unsafe fn set_validity_cell(
        this: *mut Self,
        value: TaggedUnion<Union<Smi, Cell>, TaggedObject>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<Smi, Cell>>>::store_heap_object_ptr_2(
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
            / size_of::<TaggedMember<MaybeObject>>()) as i32
    }

    /// [data1-3]: These are optional general-purpose fields whose content and
    /// presence depends on the handler kind.
    /// Relaxed loads are used since background compilers may read these fields
    /// concurrently.
    #[inline]
    pub unsafe fn data1(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        <TaggedMember<MaybeObject>>::relaxed_load::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >((Self::data(this) as *const TaggedMember<MaybeObject>).add(0))
    }

    #[inline]
    pub unsafe fn set_data1(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::store_heap_object_ptr_3(
            (Self::data_mut(this) as *mut TaggedMember<MaybeObject>).add(0),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data2(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        <TaggedMember<MaybeObject>>::relaxed_load::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >((Self::data(this) as *const TaggedMember<MaybeObject>).add(1))
    }

    #[inline]
    pub unsafe fn set_data2(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::store_heap_object_ptr_3(
            (Self::data_mut(this) as *mut TaggedMember<MaybeObject>).add(1),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data3(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        <TaggedMember<MaybeObject>>::relaxed_load::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >((Self::data(this) as *const TaggedMember<MaybeObject>).add(2))
    }

    #[inline]
    pub unsafe fn set_data3(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::store_heap_object_ptr_3(
            (Self::data_mut(this) as *mut TaggedMember<MaybeObject>).add(2),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn data4(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        <TaggedMember<MaybeObject>>::relaxed_load::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >((Self::data(this) as *const TaggedMember<MaybeObject>).add(3))
    }

    #[inline]
    pub unsafe fn set_data4(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::store_heap_object_ptr_3(
            (Self::data_mut(this) as *mut TaggedMember<MaybeObject>).add(3),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_data5(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::store_heap_object_ptr_3(
            (Self::data_mut(this) as *mut TaggedMember<MaybeObject>).add(4),
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}
