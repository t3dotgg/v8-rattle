// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/turbofan-types-inl.h, src/objects/turbofan-types.h

use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::tagged_field::{TaggedMember, UnalignedDoubleMember};

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanTypeLowBits {
    pub base: BitFieldGroup<TurbofanTypeLowBits, u32>,
}

impl TurbofanTypeLowBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanTypeHighBits {
    pub base: BitFieldGroup<TurbofanTypeHighBits, u32>,
}

impl TurbofanTypeHighBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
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
    pub bitset_low: TurbofanTypeLowBits,
    pub bitset_high: TurbofanTypeHighBits,
}

impl TurbofanBitsetType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanUnionType {
    pub base: TurbofanType,
    pub type1: TaggedMember<TurbofanType>,
    pub type2: TaggedMember<TurbofanType>,
}

impl TurbofanUnionType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanRangeType {
    pub base: TurbofanType,
    pub min: UnalignedDoubleMember,
    pub max: UnalignedDoubleMember,
}

impl TurbofanRangeType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanHeapConstantType {
    pub base: TurbofanType,
    pub constant: TaggedMember<HeapObject>,
}

impl TurbofanHeapConstantType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanOtherNumberConstantType {
    pub base: TurbofanType,
    pub constant: UnalignedDoubleMember,
}

impl TurbofanOtherNumberConstantType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

impl TurbofanBitsetType {
    #[inline]
    pub unsafe fn set_bitset_low(this: *mut Self, value: TurbofanTypeLowBits) { (*this).bitset_low = value; }

    #[inline]
    pub unsafe fn set_bitset_high(this: *mut Self, value: TurbofanTypeHighBits) { (*this).bitset_high = value; }
}

impl TurbofanUnionType {
    #[inline]
    pub unsafe fn set_type1(this: *mut Self, value: Tagged<TurbofanType>, mode: WriteBarrierMode) {
        <TaggedMember<TurbofanType>>::store(&raw mut (*this).type1, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn set_type2(this: *mut Self, value: Tagged<TurbofanType>, mode: WriteBarrierMode) {
        <TaggedMember<TurbofanType>>::store(&raw mut (*this).type2, &raw mut (*this).base.base, value, mode);
    }
}

impl TurbofanRangeType {
    #[inline]
    pub unsafe fn set_min(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).min, value);
    }

    #[inline]
    pub unsafe fn set_max(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).max, value);
    }
}

impl TurbofanHeapConstantType {
    #[inline]
    pub unsafe fn set_constant(this: *mut Self, value: TaggedHeapObject, mode: WriteBarrierMode) {
        <TaggedMember<HeapObject>>::store_heap_object(
            &raw mut (*this).constant,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl TurbofanOtherNumberConstantType {
    #[inline]
    pub unsafe fn set_constant(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).constant, value);
    }
}
