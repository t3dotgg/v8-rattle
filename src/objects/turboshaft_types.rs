// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/turboshaft-types-inl.h, src/objects/turboshaft-types.h

use crate::src::common::globals::kObjectAlignmentMask;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged_field::UnalignedDoubleMember;
use rt::offset_of;

impl TurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn set_from(this: *mut Self, value: u32) { (*this).from_ = value; }

    #[inline]
    pub unsafe fn set_to(this: *mut Self, value: u32) { (*this).to_ = value; }
}

impl TurboshaftWord32SetType {
    /// TurboshaftWord32SetType
    #[inline]
    pub unsafe fn set_size(this: *const Self) -> u32 { (*this).set_size_ }

    #[inline]
    pub unsafe fn set_set_size(this: *mut Self, value: u32) { (*this).set_size_ = value; }

    #[inline]
    pub unsafe fn set_elements(this: *mut Self, i: i32, value: u32) {
        *(Self::elements(this) as *mut u32).offset(i as isize) = value;
    }
}

impl TurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn set_from_high(this: *mut Self, value: u32) { (*this).from_high_ = value; }

    #[inline]
    pub unsafe fn set_from_low(this: *mut Self, value: u32) { (*this).from_low_ = value; }

    #[inline]
    pub unsafe fn set_to_high(this: *mut Self, value: u32) { (*this).to_high_ = value; }

    #[inline]
    pub unsafe fn set_to_low(this: *mut Self, value: u32) { (*this).to_low_ = value; }
}

impl TurboshaftWord64SetType {
    /// TurboshaftWord64SetType
    #[inline]
    pub unsafe fn set_size(this: *const Self) -> u32 { (*this).set_size_ }

    #[inline]
    pub unsafe fn set_set_size(this: *mut Self, value: u32) { (*this).set_size_ = value; }

    #[inline]
    pub unsafe fn set_elements_high(this: *mut Self, i: i32, value: u32) {
        *(Self::elements(this) as *mut u32).offset(i as isize) = value;
    }

    #[inline]
    pub unsafe fn set_elements_low(this: *mut Self, i: i32, value: u32) {
        *(Self::elements(this) as *mut u32).offset(Self::set_size(this).wrapping_add(i as u32) as isize) = value;
    }
}

impl TurboshaftFloat64Type {
    #[inline]
    pub unsafe fn set_special_values(this: *mut Self, value: TurboshaftFloatSpecialValues) {
        (*this).special_values_ = value;
    }
}

impl TurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn set_min(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).min_, value);
    }

    #[inline]
    pub unsafe fn set_max(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).max_, value);
    }
}

impl TurboshaftFloat64SetType {
    /// TurboshaftFloat64SetType
    #[inline]
    pub unsafe fn set_size(this: *const Self) -> u32 { (*this).set_size_ }

    #[inline]
    pub unsafe fn set_set_size(this: *mut Self, value: u32) { (*this).set_size_ = value; }

    #[inline]
    pub unsafe fn set_elements(this: *mut Self, i: i32, value: f64) {
        UnalignedDoubleMember::set_value(
            (Self::elements(this) as *mut UnalignedDoubleMember).offset(i as isize),
            value,
        );
    }
}

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloatSpecialValues {
    pub base: BitFieldGroup<TurboshaftFloatSpecialValues, u32>,
}

impl TurboshaftFloatSpecialValues {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftType {
    pub base: HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32Type {
    pub base: TurboshaftType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32RangeType {
    pub base: TurboshaftWord32Type,
    pub from_: u32,
    pub to_: u32,
}

impl TurboshaftWord32RangeType {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord32SetType {
    pub base: TurboshaftWord32Type,
    pub set_size_: u32,
    pub flexible_array_member_data_: [u32; 0],
}

impl TurboshaftWord32SetType {
    #[inline]
    pub unsafe fn OffsetOfDataStart_TurboshaftWord32SetType() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn elements(this: *mut Self) -> *mut [u32; 0] { &raw mut (*this).flexible_array_member_data_ }

    #[inline]
    pub unsafe fn SizeFor(set_size: i32) -> i32 {
        ((Self::OffsetOfDataStart_TurboshaftWord32SetType() as isize)
            .wrapping_add((set_size as isize).wrapping_mul(size_of::<u32>() as isize))
            .wrapping_add(kObjectAlignmentMask)
            & !kObjectAlignmentMask) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64Type {
    pub base: TurboshaftType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64RangeType {
    pub base: TurboshaftWord64Type,
    pub from_high_: u32,
    pub from_low_: u32,
    pub to_high_: u32,
    pub to_low_: u32,
}

impl TurboshaftWord64RangeType {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftWord64SetType {
    pub base: TurboshaftWord64Type,
    pub set_size_: u32,
    pub flexible_array_member_data_: [u32; 0],
}

impl TurboshaftWord64SetType {
    #[inline]
    pub unsafe fn OffsetOfDataStart_TurboshaftWord64SetType() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn elements(this: *mut Self) -> *mut [u32; 0] { &raw mut (*this).flexible_array_member_data_ }

    #[inline]
    pub unsafe fn SizeFor(set_size: i32) -> i32 {
        ((Self::OffsetOfDataStart_TurboshaftWord64SetType() as isize)
            .wrapping_add((2i32.wrapping_mul(set_size) as isize).wrapping_mul(size_of::<u32>() as isize))
            .wrapping_add(kObjectAlignmentMask)
            & !kObjectAlignmentMask) as i32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64Type {
    pub base: TurboshaftType,
    pub special_values_: TurboshaftFloatSpecialValues,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64RangeType {
    pub base: TurboshaftFloat64Type,
    /// Explicit padding to align `min_` / `max_` to an 8-byte boundary,
    /// matching the previous Torque-generated layout. The leading underscore
    /// mirrors the `_padding` field name in the .tq source, which is what
    /// the Torque-generated offset assertion compares against.
    pub _padding_: u32,
    pub min_: UnalignedDoubleMember,
    pub max_: UnalignedDoubleMember,
}

impl TurboshaftFloat64RangeType {
    #[inline]
    pub unsafe fn SizeFor() -> i32 { size_of::<Self>() as i32 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftFloat64SetType {
    pub base: TurboshaftFloat64Type,
    pub set_size_: u32,
    pub flexible_array_member_data_: [UnalignedDoubleMember; 0],
}

impl TurboshaftFloat64SetType {
    #[inline]
    pub unsafe fn OffsetOfDataStart_TurboshaftFloat64SetType() -> i32 {
        offset_of!(Self, flexible_array_member_data_) as i32
    }

    #[inline]
    pub unsafe fn elements(this: *mut Self) -> *mut [UnalignedDoubleMember; 0] {
        &raw mut (*this).flexible_array_member_data_
    }

    #[inline]
    pub unsafe fn SizeFor(set_size: i32) -> i32 {
        Self::OffsetOfDataStart_TurboshaftFloat64SetType().wrapping_add(set_size.wrapping_mul(size_of::<f64>() as i32))
    }
}
