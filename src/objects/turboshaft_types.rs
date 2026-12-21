// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/turboshaft-types-inl.h, src/objects/turboshaft-types.h

use crate::src::common::globals::OBJECT_ALIGNMENT_MASK;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged_field::UnalignedDoubleMember;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloatSpecialValues {
    pub base: BitFieldGroup<TurboshaftFloatSpecialValues, u32>,
}

rt::derives!(TurboshaftFloatSpecialValues, base: BitFieldGroup<TurboshaftFloatSpecialValues, u32>);

impl TurboshaftFloatSpecialValues {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftType {
    pub base: HeapObject,
}

rt::derives!(TurboshaftType, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32Type {
    pub base: TurboshaftType,
}

rt::derives!(TurboshaftWord32Type, base: TurboshaftType);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32RangeType {
    pub base: TurboshaftWord32Type,
    pub from: u32,
    pub to: u32,
}

rt::derives!(TurboshaftWord32RangeType, base: TurboshaftWord32Type);

impl TurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32SetType {
    pub base: TurboshaftWord32Type,
    pub set_size: u32,
    pub flexible_array_member_data: [u32; 0],
}

rt::derives!(TurboshaftWord32SetType, base: TurboshaftWord32Type);

impl TurboshaftWord32SetType {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn elements(&self) -> Ptr<[u32; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn size_for(set_size: i32) -> i32 {
        ((Self::offset_of_data_start() as isize)
            .wrapping_add((set_size as isize).wrapping_mul(size_of::<u32>() as isize))
            .wrapping_add(OBJECT_ALIGNMENT_MASK)
            & !OBJECT_ALIGNMENT_MASK) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64Type {
    pub base: TurboshaftType,
}

rt::derives!(TurboshaftWord64Type, base: TurboshaftType);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64RangeType {
    pub base: TurboshaftWord64Type,
    pub from_high: u32,
    pub from_low: u32,
    pub to_high: u32,
    pub to_low: u32,
}

rt::derives!(TurboshaftWord64RangeType, base: TurboshaftWord64Type);

impl TurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64SetType {
    pub base: TurboshaftWord64Type,
    pub set_size: u32,
    pub flexible_array_member_data: [u32; 0],
}

rt::derives!(TurboshaftWord64SetType, base: TurboshaftWord64Type);

impl TurboshaftWord64SetType {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn elements(&self) -> Ptr<[u32; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn size_for(set_size: i32) -> i32 {
        ((Self::offset_of_data_start() as isize)
            .wrapping_add((2i32.wrapping_mul(set_size) as isize).wrapping_mul(size_of::<u32>() as isize))
            .wrapping_add(OBJECT_ALIGNMENT_MASK)
            & !OBJECT_ALIGNMENT_MASK) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64Type {
    pub base: TurboshaftType,
    pub special_values: TurboshaftFloatSpecialValues,
}

rt::derives!(TurboshaftFloat64Type, base: TurboshaftType);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64RangeType {
    pub base: TurboshaftFloat64Type,
    /// Explicit padding to align `min` / `max` to an 8-byte boundary,
    /// matching the previous Torque-generated layout. The leading underscore
    /// mirrors the `_padding` field name in the .tq source, which is what
    /// the Torque-generated offset assertion compares against.
    pub _padding: u32,
    pub min: UnalignedDoubleMember,
    pub max: UnalignedDoubleMember,
}

rt::derives!(TurboshaftFloat64RangeType, base: TurboshaftFloat64Type);

impl TurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn size_for() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64SetType {
    pub base: TurboshaftFloat64Type,
    pub set_size: u32,
    pub flexible_array_member_data: [UnalignedDoubleMember; 0],
}

rt::derives!(TurboshaftFloat64SetType, base: TurboshaftFloat64Type);

impl TurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn elements(&self) -> Ptr<[UnalignedDoubleMember; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn size_for(set_size: i32) -> i32 {
        Self::offset_of_data_start().wrapping_add(set_size.wrapping_mul(size_of::<f64>() as i32))
    }
}

impl TurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn set_from(&self, value: u32) { self.m().from = value; }

    #[inline]
    pub unsafe fn set_to(&self, value: u32) { self.m().to = value; }
}

impl TurboshaftWord32SetType {
    /// TurboshaftWord32SetType
    #[inline]
    pub unsafe fn set_size(&self) -> u32 { self.set_size }

    #[inline]
    pub unsafe fn set_set_size(&self, value: u32) { self.m().set_size = value; }

    #[inline]
    pub unsafe fn set_elements(&self, i: i32, value: u32) {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.set_size() as i32);
        *self.elements().cast::<u32>().offset(i as isize).m() = value;
    }
}

impl TurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn set_from_high(&self, value: u32) { self.m().from_high = value; }

    #[inline]
    pub unsafe fn set_from_low(&self, value: u32) { self.m().from_low = value; }

    #[inline]
    pub unsafe fn set_to_high(&self, value: u32) { self.m().to_high = value; }

    #[inline]
    pub unsafe fn set_to_low(&self, value: u32) { self.m().to_low = value; }
}

impl TurboshaftWord64SetType {
    /// TurboshaftWord64SetType
    #[inline]
    pub unsafe fn set_size(&self) -> u32 { self.set_size }

    #[inline]
    pub unsafe fn set_set_size(&self, value: u32) { self.m().set_size = value; }

    #[inline]
    pub unsafe fn set_elements_high(&self, i: i32, value: u32) {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.set_size() as i32);
        *self.elements().cast::<u32>().offset(i as isize).m() = value;
    }

    #[inline]
    pub unsafe fn set_elements_low(&self, i: i32, value: u32) {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.set_size() as i32);
        *self.elements().cast::<u32>().offset(self.set_size().wrapping_add(i as u32) as isize).m() = value;
    }
}

impl TurboshaftFloat64Type {
    #[inline]
    pub unsafe fn set_special_values(&self, value: TurboshaftFloatSpecialValues) { self.m().special_values = value; }
}

impl TurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn set_min(&self, value: f64) { self.min.set_value(value); }

    #[inline]
    pub unsafe fn set_max(&self, value: f64) { self.max.set_value(value); }
}

impl TurboshaftFloat64SetType {
    /// TurboshaftFloat64SetType
    #[inline]
    pub unsafe fn set_size(&self) -> u32 { self.set_size }

    #[inline]
    pub unsafe fn set_set_size(&self, value: u32) { self.m().set_size = value; }

    #[inline]
    pub unsafe fn set_elements(&self, i: i32, value: f64) {
        rt::dcheck!(i >= 0);
        rt::dcheck!(i < self.set_size() as i32);
        self.elements().cast::<UnalignedDoubleMember>().offset(i as isize).set_value(value);
    }
}
