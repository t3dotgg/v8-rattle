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
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanTypeLowBits {
    pub base: BitFieldGroup<TurbofanTypeLowBits, u32>,
}

rt::derives!(TurbofanTypeLowBits, base: BitFieldGroup<TurbofanTypeLowBits, u32>);

impl TurbofanTypeLowBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanTypeHighBits {
    pub base: BitFieldGroup<TurbofanTypeHighBits, u32>,
}

rt::derives!(TurbofanTypeHighBits, base: BitFieldGroup<TurbofanTypeHighBits, u32>);

impl TurbofanTypeHighBits {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanType {
    pub base: HeapObject,
}

rt::derives!(TurbofanType, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurbofanBitsetType {
    pub base: TurbofanType,
    pub bitset_low: TurbofanTypeLowBits,
    pub bitset_high: TurbofanTypeHighBits,
}

rt::derives!(TurbofanBitsetType, base: TurbofanType);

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

rt::derives!(TurbofanUnionType, base: TurbofanType);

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

rt::derives!(TurbofanRangeType, base: TurbofanType);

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

rt::derives!(TurbofanHeapConstantType, base: TurbofanType);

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

rt::derives!(TurbofanOtherNumberConstantType, base: TurbofanType);

impl TurbofanOtherNumberConstantType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

impl TurbofanBitsetType {
    #[inline]
    pub unsafe fn set_bitset_low(&self, value: TurbofanTypeLowBits) { self.m().bitset_low = value; }

    #[inline]
    pub unsafe fn set_bitset_high(&self, value: TurbofanTypeHighBits) { self.m().bitset_high = value; }
}

impl TurbofanUnionType {
    #[inline]
    pub unsafe fn set_type1(&self, value: Tagged<TurbofanType>, mode: WriteBarrierMode) {
        self.type1.store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn set_type2(&self, value: Tagged<TurbofanType>, mode: WriteBarrierMode) {
        self.type2.store(self.base.base.p(), value, mode);
    }
}

impl TurbofanRangeType {
    #[inline]
    pub unsafe fn set_min(&self, value: f64) { self.min.set_value(value); }

    #[inline]
    pub unsafe fn set_max(&self, value: f64) { self.max.set_value(value); }
}

impl TurbofanHeapConstantType {
    #[inline]
    pub unsafe fn set_constant(&self, value: TaggedHeapObject, mode: WriteBarrierMode) {
        self.constant.store_heap_object(self.base.base.p(), value, mode);
    }
}

impl TurbofanOtherNumberConstantType {
    #[inline]
    pub unsafe fn set_constant(&self, value: f64) { self.constant.set_value(value); }
}
