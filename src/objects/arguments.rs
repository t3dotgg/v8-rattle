// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/arguments-inl.h, src/objects/arguments.h

use crate::src::common::globals::{RelaxedLoadTag, kTaggedSize};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::TaggedArrayBase_bd90;
use crate::src::objects::heap_object::AllocationWitness;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::{UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged_803d, Tagged_HeapObject, Tagged_Union_Smi_Hole, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{
    TaggedMember_7e2d, TaggedMember_Context, TaggedMember_Smi, TaggedMember_Union_Smi_Hole,
};
use rt::offset_of;

impl AliasedArgumentsEntry {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, aliased_context_slot: i32) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).aliased_arguments_entry_map());
        TaggedMember_Smi::internal_ctor_Tagged_Smi_daa5d(
            &raw mut (*this).aliased_context_slot_,
            Smi::FromInt(aliased_context_slot),
        );
    }

    #[inline]
    pub unsafe fn aliased_context_slot(this: *const Self) -> i32 {
        (*this).aliased_context_slot_.internal_load_const_f32e3().value()
    }
}

impl SloppyArgumentsElements {
    #[inline]
    pub unsafe fn context(this: *const Self) -> internal_Tagged_c3d49<Context, Tagged_HeapObject> {
        (*this).context_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_context(
        this: *mut Self,
        value: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_Context::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).context_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn arguments(this: *const Self) -> Tagged_803d { (*this).arguments_.internal_load_const_f543d() }

    #[inline]
    pub unsafe fn set_arguments(this: *mut Self, value: Tagged_803d, mode: WriteBarrierMode) {
        TaggedMember_7e2d::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).arguments_,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    /// Returns: Smi|TheHole.
    #[inline]
    pub unsafe fn mapped_entries(this: *const Self, index: u32, tag: RelaxedLoadTag) -> Tagged_Union_Smi_Hole {
        TaggedMember_Union_Smi_Hole::internal_Relaxed_Load_const_9bd37(
            (Self::objects_const(this) as *const TaggedMember_Union_Smi_Hole).offset(index as isize),
        )
    }

    #[inline]
    pub unsafe fn set_mapped_entries(this: *mut Self, index: u32, value: Tagged_Union_Smi_Hole) {
        TaggedMember_Union_Smi_Hole::internal_store_HeapObject_ptr_T_WriteBarrierMode_98433(
            (Self::objects(this) as *mut TaggedMember_Union_Smi_Hole).offset(index as isize),
            &raw mut (*this).base.base.base,
            value,
            UPDATE_WRITE_BARRIER,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSArgumentsObject {
    pub base: JSObject,
}

impl JSArgumentsObject {
    pub const kHeaderSize: i32 = size_of::<Self>() as i32;
}

/// JSSloppyArgumentsObject is just a JSArgumentsObject with specific initial
/// map. This initial map adds in-object properties for "length" and "callee".
/// Shape-style: no own C++ storage; fields live in the parent
/// JSArgumentsObject's in-object property slots at fixed offsets past
/// JSArgumentsObject::kHeaderSize.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSloppyArgumentsObject {
    pub base: JSArgumentsObject,
}

impl JSSloppyArgumentsObject {
    /// Slot indices of the in-object properties, relative to the parent's
    /// kHeaderSize.
    pub const kLengthSlotIndex: i32 = 0;

    pub const kCalleeSlotIndex: i32 = 1;

    pub const kInObjectPropertyCount: i32 = 2;

    pub const kLengthOffset: i32 = JSArgumentsObject::kHeaderSize + Self::kLengthSlotIndex * kTaggedSize;

    pub const kCalleeOffset: i32 = JSArgumentsObject::kHeaderSize + Self::kCalleeSlotIndex * kTaggedSize;

    pub const kSize: i32 = JSArgumentsObject::kHeaderSize + Self::kInObjectPropertyCount * kTaggedSize;
}

/// JSStrictArgumentsObject is just a JSArgumentsObject with specific initial
/// map. This initial map adds an in-object property for "length".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStrictArgumentsObject {
    pub base: JSArgumentsObject,
}

impl JSStrictArgumentsObject {
    pub const kLengthSlotIndex: i32 = 0;

    pub const kInObjectPropertyCount: i32 = 1;

    pub const kLengthOffset: i32 = JSArgumentsObject::kHeaderSize + Self::kLengthSlotIndex * kTaggedSize;

    pub const kSize: i32 = JSArgumentsObject::kHeaderSize + Self::kInObjectPropertyCount * kTaggedSize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AliasedArgumentsEntry {
    pub base: Struct,
    pub aliased_context_slot_: TaggedMember_Smi,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SloppyArgumentsElements {
    pub base: TaggedArrayBase_bd90,
    /// length_ / optional_padding_ live in FixedArrayBase.
    pub context_: TaggedMember_Context,
    pub arguments_: TaggedMember_7e2d,
    pub flexible_array_member_data_: [TaggedMember_Union_Smi_Hole; 0],
}

impl SloppyArgumentsElements {
    #[inline]
    pub unsafe fn OffsetOfDataStart_SloppyArgumentsElements() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn objects_const(this: *const Self) -> *const [TaggedMember_Union_Smi_Hole; 0] {
        &raw const (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn objects(this: *mut Self) -> *mut [TaggedMember_Union_Smi_Hole; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}
