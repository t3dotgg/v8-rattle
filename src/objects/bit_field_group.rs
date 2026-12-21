// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/bit-field-group.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_6, BitField};
use crate::src::objects::api_callbacks::AccessorInfoFlags;
use crate::src::objects::property_details::PropertyAttributes;
use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Base class for a struct that holds a base::BitField chain and is used as the
/// type of the object member storing those bits:
///
///   class Map {
///     struct Bits1 : BitFieldGroup<Bits1, uint8_t> {
///       using BitFieldGroup::BitFieldGroup;
///       using IsCallableBit = First<bool, 1>;
///       using IsUndetectableBit = IsCallableBit::Next<bool, 1>;
///       BIT_FIELD_GROUP_ACCESSORS(is_callable, IsCallableBit)
///       BIT_FIELD_GROUP_ACCESSORS(is_undetectable, IsUndetectableBit)
///     };
///     std::atomic<Bits1> bit_field;
///   };
///
/// Metagen recognizes members of such types and records the chain in the
/// layout JSON, from which Torque derives (or verifies) the corresponding
/// bitfield struct. Naming and layout requirements:
///  - Every type alias in the struct must be a base::BitField; they are read in
///    declaration order. Fields may overlap, but must fit the storage.
///  - The Torque field name is the alias name without its Bit/Bits suffix, in
///    snake_case (IsCallableBit -> is_callable). The getter names follow the
///    same convention.
///  - The Torque struct name is the C++ name with the enclosing class names
///    prepended (Map::Bits1 -> MapBits1).
///
/// Implicit conversions to and from U support Bit::decode(bit_field()) and
/// set_bit_field(Bit::update(bit_field(), v)). get<Bit>() reads a field;
/// with<Bit>(v) returns a copy with that field updated. The caller must store
/// the updated copy back to the member. value() returns the underlying integer.
///
/// Use SmiBitFieldMember<Group> for groups stored as Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldGroup<Derived, U> {
    pub value: U,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy> BitFieldGroup<Derived, u32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0, _of: PhantomData } }

    #[inline]
    pub unsafe fn value(self) -> u32 { self.value }
}

impl<Derived: Copy> BitFieldGroup<Derived, u8> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0, _of: PhantomData } }
}

impl<Derived: Copy, U: Copy> BitFieldGroup<Derived, U> {
    /// NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn from_value(value: U) -> Self { Self { value, _of: PhantomData } }

    #[inline]
    pub unsafe fn to_value(self) -> U { self.value }

    #[inline]
    pub unsafe fn get<T: Copy, const N: i32, const M: i32, const K: u32, const L: i32, const N2: u8>(self) -> T
    where
        BitField<T, N, M, U>: Decode<U, T, K, L, N2>,
    {
        <BitField<T, N, M, U> as Decode<U, T, K, L, N2>>::decode(self.value)
    }

    #[inline]
    pub unsafe fn with<
        T: Copy,
        const N: i32,
        const M: i32,
        const K: u32,
        const L: u32,
        const N2: i32,
        const N2_2: u8,
        const N2_3: u8,
    >(
        self,
        value: T,
    ) -> Derived
    where
        Derived: New<U>,
        BitField<T, N, M, U>: Update<U, T, K, L, N2, N2_2, N2_3>,
    {
        <Derived as New<U>>::new(<BitField<T, N, M, U> as Update<U, T, K, L, N2, N2_2, N2_3>>::update(
            self.value, value,
        ))
    }
}

impl BitFieldGroup<AccessorInfoFlags, u32> {
    #[inline]
    pub unsafe fn with_property_attributes(self, value: PropertyAttributes) -> AccessorInfoFlags {
        AccessorInfoFlags::from_u32(BitField::<u32, 6, 3, u32>::update_property_attributes::<
            { BitField::<u32, 6, 3, u32>::MASK_PROPERTY_ATTRIBUTES },
            { BIT_FIELD_SHIFT_6 },
        >(self.value, value))
    }
}

pub trait Decode<U, T, const N: u32, const M: i32, const K: u8>: Sized {
    unsafe fn decode(value: U) -> T;
}

pub trait Update<U, T, const N: u32, const M: u32, const K: i32, const L: u8, const N2: u8>: Sized {
    unsafe fn update(previous: U, value: T) -> U;
}

pub trait New<T>: Sized {
    unsafe fn new(p1: T) -> Self;
}
