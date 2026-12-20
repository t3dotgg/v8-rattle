// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/arguments-inl.h, src/objects/arguments.h

use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::common::globals::{RelaxedLoadTag, TAGGED_SIZE};
use crate::src::heap::factory_base::ConstructWithIndex;
use crate::src::objects::contexts::Context;
use crate::src::objects::dictionary::NumberDictionary;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::hole::Hole;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArgumentsObject {
    pub base: JSObject,
}

impl JSArgumentsObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}

/// JSSloppyArgumentsObject is just a JSArgumentsObject with specific initial
/// map. This initial map adds in-object properties for "length" and "callee".
/// Shape-style: no own C++ storage; fields live in the parent
/// JSArgumentsObject's in-object property slots at fixed offsets past
/// JSArgumentsObject::HEADER_SIZE.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSloppyArgumentsObject {
    pub base: JSArgumentsObject,
}

impl JSSloppyArgumentsObject {
    /// Slot indices of the in-object properties, relative to the parent's
    /// HEADER_SIZE.
    pub const LENGTH_SLOT_INDEX: i32 = 0;

    pub const CALLEE_SLOT_INDEX: i32 = 1;

    pub const IN_OBJECT_PROPERTY_COUNT: i32 = 2;

    pub const LENGTH_OFFSET: i32 = JSArgumentsObject::HEADER_SIZE + Self::LENGTH_SLOT_INDEX * TAGGED_SIZE;

    pub const CALLEE_OFFSET: i32 = JSArgumentsObject::HEADER_SIZE + Self::CALLEE_SLOT_INDEX * TAGGED_SIZE;

    pub const SIZE: i32 = JSArgumentsObject::HEADER_SIZE + Self::IN_OBJECT_PROPERTY_COUNT * TAGGED_SIZE;
}

/// JSStrictArgumentsObject is just a JSArgumentsObject with specific initial
/// map. This initial map adds an in-object property for "length".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStrictArgumentsObject {
    pub base: JSArgumentsObject,
}

impl JSStrictArgumentsObject {
    pub const LENGTH_SLOT_INDEX: i32 = 0;

    pub const IN_OBJECT_PROPERTY_COUNT: i32 = 1;

    pub const LENGTH_OFFSET: i32 = JSArgumentsObject::HEADER_SIZE + Self::LENGTH_SLOT_INDEX * TAGGED_SIZE;

    pub const SIZE: i32 = JSArgumentsObject::HEADER_SIZE + Self::IN_OBJECT_PROPERTY_COUNT * TAGGED_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AliasedArgumentsEntry {
    pub base: Struct,
    pub aliased_context_slot: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsElements {
    pub base: TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>,
    /// length / optional_padding live in FixedArrayBase.
    pub context: TaggedMember<Context>,
    pub arguments: TaggedMember<Union<FixedArray, NumberDictionary>>,
    pub flexible_array_member_data: [TaggedMember<Union<Smi, Hole>>; 0],
}

impl SloppyArgumentsElements {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(this: *const Self) -> *const [TaggedMember<Union<Smi, Hole>>; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn objects_mut(this: *mut Self) -> *mut [TaggedMember<Union<Smi, Hole>>; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

rt::forward!(SloppyArgumentsElements as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

impl AliasedArgumentsEntry {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, aliased_context_slot: i32) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).aliased_arguments_entry_map());
        <TaggedMember<Smi>>::construct_from_smi(
            &raw mut (*this).aliased_context_slot,
            Smi::from_int(aliased_context_slot),
        );
    }
}

rt::forward!(AliasedArgumentsEntry as ConstructWithIndex<i32>: construct(this: *mut Self, witness: *const AllocationWitness, aliased_context_slot: i32) = Self::construct);

impl AliasedArgumentsEntry {
    #[inline]
    pub unsafe fn aliased_context_slot(this: *const Self) -> i32 { (*this).aliased_context_slot.load_smi().value() }
}

impl SloppyArgumentsElements {
    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged<Context> { (*this).context.load() }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged<Context>, mode: WriteBarrierMode) {
        <TaggedMember<Context>>::store(&raw mut (*this).context, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn arguments(this: *const Self) -> TaggedUnion<Union<FixedArray, NumberDictionary>> {
        (*this).arguments.load_2()
    }

    #[inline]
    pub unsafe fn set_arguments(
        this: *mut Self,
        value: TaggedUnion<Union<FixedArray, NumberDictionary>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Union<FixedArray, NumberDictionary>>>::store_heap_object_ptr(
            &raw mut (*this).arguments,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    /// Returns: Smi|TheHole.
    #[inline]
    pub unsafe fn mapped_entries(
        this: *const Self,
        index: u32,
        tag: RelaxedLoadTag,
    ) -> TaggedUnion<Union<Smi, Hole>, TaggedObject> {
        <TaggedMember<Union<Smi, Hole>>>::relaxed_load::<TaggedUnion<Union<Smi, Hole>, TaggedObject>>(
            (Self::objects(this) as *const TaggedMember<Union<Smi, Hole>>).offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_mapped_entries(this: *mut Self, index: u32, value: TaggedUnion<Union<Smi, Hole>, TaggedObject>) {
        <TaggedMember<Union<Smi, Hole>>>::store_heap_object_ptr_2(
            (Self::objects_mut(this) as *mut TaggedMember<Union<Smi, Hole>>).offset(index as isize),
            &raw mut (*this).base.base.base,
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}
