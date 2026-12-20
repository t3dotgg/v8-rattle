// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/turbofan-types-inl.h, src/objects/turbofan-types.h

use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedMember_HeapObject, TaggedMember_TurbofanType, UnalignedDoubleMember};

impl TurbofanBitsetType {
    #[inline]
    pub unsafe fn set_bitset_low(this: *mut Self, value: TurbofanTypeLowBits) { (*this).bitset_low_ = value; }

    #[inline]
    pub unsafe fn set_bitset_high(this: *mut Self, value: TurbofanTypeHighBits) { (*this).bitset_high_ = value; }
}

impl TurbofanUnionType {
    #[inline]
    pub unsafe fn set_type1(
        this: *mut Self,
        value: internal_Tagged_c3d49<TurbofanType, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_TurbofanType::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).type1_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_type2(
        this: *mut Self,
        value: internal_Tagged_c3d49<TurbofanType, Tagged_HeapObject>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_TurbofanType::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).type2_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl TurbofanRangeType {
    #[inline]
    pub unsafe fn set_min(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).min_, value);
    }

    #[inline]
    pub unsafe fn set_max(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).max_, value);
    }
}

impl TurbofanHeapConstantType {
    #[inline]
    pub unsafe fn set_constant(this: *mut Self, value: Tagged_HeapObject, mode: WriteBarrierMode) {
        TaggedMember_HeapObject::store_Tagged_HeapObject(
            &raw mut (*this).constant_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl TurbofanOtherNumberConstantType {
    #[inline]
    pub unsafe fn set_constant(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).constant_, value);
    }
}

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanTypeLowBits {
    pub base: BitFieldGroup<TurbofanTypeLowBits, u32>,
}

impl TurbofanTypeLowBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanTypeHighBits {
    pub base: BitFieldGroup<TurbofanTypeHighBits, u32>,
}

impl TurbofanTypeHighBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanType {
    pub base: HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanBitsetType {
    pub base: TurbofanType,
    pub bitset_low_: TurbofanTypeLowBits,
    pub bitset_high_: TurbofanTypeHighBits,
}

impl TurbofanBitsetType {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanUnionType {
    pub base: TurbofanType,
    pub type1_: TaggedMember_TurbofanType,
    pub type2_: TaggedMember_TurbofanType,
}

impl TurbofanUnionType {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanRangeType {
    pub base: TurbofanType,
    pub min_: UnalignedDoubleMember,
    pub max_: UnalignedDoubleMember,
}

impl TurbofanRangeType {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanHeapConstantType {
    pub base: TurbofanType,
    pub constant_: TaggedMember_HeapObject,
}

impl TurbofanHeapConstantType {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanOtherNumberConstantType {
    pub base: TurbofanType,
    pub constant_: UnalignedDoubleMember,
}

impl TurbofanOtherNumberConstantType {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}
