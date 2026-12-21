// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/arguments-inl.h, src/objects/arguments.h

use crate::src::codegen::code_stub_assembler::OffsetOfDataStart;
use crate::src::common::globals::{RelaxedLoadTag, TAGGED_SIZE};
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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArgumentsObject {
    pub base: JSObject,
}

rt::derives!(JSArgumentsObject, base: JSObject);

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

rt::derives!(JSSloppyArgumentsObject, base: JSArgumentsObject);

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

rt::derives!(JSStrictArgumentsObject, base: JSArgumentsObject);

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

rt::derives!(AliasedArgumentsEntry, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsElements {
    pub base: TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>,
    /// length / optional_padding live in FixedArrayBase.
    pub context: TaggedMember<Context>,
    pub arguments: TaggedMember<Union<FixedArray, NumberDictionary>>,
    pub flexible_array_member_data: [TaggedMember<Union<Smi, Hole>>; 0],
}

rt::derives!(SloppyArgumentsElements, base: TaggedArrayBase<SloppyArgumentsElements, Union<Smi, Hole>>);

impl SloppyArgumentsElements {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn objects(&self) -> Ptr<[TaggedMember<Union<Smi, Hole>>; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn objects_mut(&self) -> Ptr<[TaggedMember<Union<Smi, Hole>>; 0]> { self.flexible_array_member_data.p() }
}

rt::forward!(SloppyArgumentsElements as OffsetOfDataStart: offset_of_data_start() -> i32 = Self::offset_of_data_start);

impl AliasedArgumentsEntry {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, aliased_context_slot: i32) {
        Struct::construct(self, witness.roots().aliased_arguments_entry_map());
        self.aliased_context_slot.construct_from_smi(Smi::from_int(aliased_context_slot));
    }

    #[inline]
    pub unsafe fn aliased_context_slot(&self) -> i32 { self.aliased_context_slot.load_smi().value() }
}

impl SloppyArgumentsElements {
    #[inline]
    pub unsafe fn context(&self) -> Tagged<Context> { self.context.load() }

    #[inline]
    pub unsafe fn set_context(&self, value: Tagged<Context>, mode: WriteBarrierMode) {
        self.context.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn arguments(&self) -> TaggedUnion<Union<FixedArray, NumberDictionary>> { self.arguments.load_2() }

    #[inline]
    pub unsafe fn set_arguments(
        &self,
        value: TaggedUnion<Union<FixedArray, NumberDictionary>>,
        mode: WriteBarrierMode,
    ) {
        self.arguments.store_heap_object_ptr(self.base.base.base.p(), value, mode);
    }

    /// Returns: Smi|TheHole.
    #[inline]
    // DCHECK_LT(index, ulength().value());
    pub unsafe fn mapped_entries(
        &self,
        index: u32,
        tag: RelaxedLoadTag,
    ) -> TaggedUnion<Union<Smi, Hole>, TaggedObject> {
        self.objects()
            .cast::<TaggedMember<Union<Smi, Hole>>>()
            .offset(index as isize)
            .relaxed_load::<TaggedUnion<Union<Smi, Hole>, TaggedObject>>()
    }

    #[inline]
    pub unsafe fn set_mapped_entries(&self, index: u32, value: TaggedUnion<Union<Smi, Hole>, TaggedObject>) {
        // DCHECK_LT(index, ulength().value());
        self.objects_mut().cast::<TaggedMember<Union<Smi, Hole>>>().offset(index as isize).store_heap_object_ptr_2(
            self.base.base.base.p(),
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
}
