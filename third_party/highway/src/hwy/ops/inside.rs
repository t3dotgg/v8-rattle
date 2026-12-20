// Copyright 2023 Google LLC
// SPDX-License-Identifier: Apache-2.0
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/highway/src/hwy/ops/inside-inl.h

use crate::third_party::highway::src::hwy::base::{
    LimitsMax_u16, LimitsMax_u8, SizeTag_2, SizeTag_4, TypeTag_u16_Relations_u16, TypeTag_u32_Relations_u32,
    TypeTag_u8_Relations_u8, UnsignedTag,
};
use crate::third_party::highway::src::hwy::ops::shared::{Simd_u16_8_0, Simd_u32_4_0};
use crate::third_party::highway::src::hwy::ops::x86_128::{
    And_u16_8, And_u32_4, BitCast_Simd_u16_8_0_u8, BitCast_Simd_u32_4_0_u16, Set_Simd_u16_8_0, Set_Simd_u32_4_0,
    ShiftRight_16_4, ShiftRight_8_8, Vec128_u16_8, Vec128_u32_4, Vec128_u8_16,
};

// Unsigned to unsigned PromoteEvenTo/PromoteOddTo
#[inline(always)]
pub unsafe fn PromoteEvenTo_2_Simd_u16_8_0_Vec128_u8_16(
    p1: UnsignedTag,
    p2: SizeTag_2,
    p3: UnsignedTag,
    d_to: Simd_u16_8_0,
    v: Vec128_u8_16,
) -> Vec128_u16_8 {
    // Simply need to zero out the upper bits of each lane of the bitcasted
    // vector.
    And_u16_8(BitCast_Simd_u16_8_0_u8(d_to, v), Set_Simd_u16_8_0(d_to, LimitsMax_u8() as u16))
}

#[inline(always)]
pub unsafe fn PromoteEvenTo_4_Simd_u32_4_0_Vec128_u16_8(
    p1: UnsignedTag,
    p2: SizeTag_4,
    p3: UnsignedTag,
    d_to: Simd_u32_4_0,
    v: Vec128_u16_8,
) -> Vec128_u32_4 {
    // Simply need to zero out the upper bits of each lane of the bitcasted
    // vector.
    And_u32_4(BitCast_Simd_u32_4_0_u16(d_to, v), Set_Simd_u32_4_0(d_to, LimitsMax_u16() as u32))
}

#[inline(always)]
pub unsafe fn PromoteOddTo_2_Simd_u16_8_0_Vec128_u8_16(
    p1: UnsignedTag,
    p2: SizeTag_2,
    p3: UnsignedTag,
    d_to: Simd_u16_8_0,
    v: Vec128_u8_16,
) -> Vec128_u16_8 {
    // The right shift below will zero out the upper kToLaneSize * 4 bits of the
    // result.
    ShiftRight_8_8(BitCast_Simd_u16_8_0_u8(d_to, v))
}

#[inline(always)]
pub unsafe fn PromoteOddTo_4_Simd_u32_4_0_Vec128_u16_8(
    p1: UnsignedTag,
    p2: SizeTag_4,
    p3: UnsignedTag,
    d_to: Simd_u32_4_0,
    v: Vec128_u16_8,
) -> Vec128_u32_4 {
    // The right shift below will zero out the upper kToLaneSize * 4 bits of the
    // result.
    ShiftRight_16_4(BitCast_Simd_u32_4_0_u16(d_to, v))
}

#[inline(always)]
pub unsafe fn PromoteEvenTo_Simd_u32_4_0_c84d(d: Simd_u32_4_0, v: Vec128_u16_8) -> Vec128_u32_4 {
    PromoteEvenTo_4_Simd_u32_4_0_Vec128_u16_8(
        TypeTag_u32_Relations_u32(),
        rt::zeroed!(SizeTag_4),
        TypeTag_u16_Relations_u16(),
        d,
        v,
    )
}

#[inline(always)]
pub unsafe fn PromoteEvenTo_Simd_u16_8_0_3f27(d: Simd_u16_8_0, v: Vec128_u8_16) -> Vec128_u16_8 {
    PromoteEvenTo_2_Simd_u16_8_0_Vec128_u8_16(
        TypeTag_u16_Relations_u16(),
        rt::zeroed!(SizeTag_2),
        TypeTag_u8_Relations_u8(),
        d,
        v,
    )
}

#[inline(always)]
pub unsafe fn PromoteOddTo_Simd_u32_4_0_5dd1(d: Simd_u32_4_0, v: Vec128_u16_8) -> Vec128_u32_4 {
    PromoteOddTo_4_Simd_u32_4_0_Vec128_u16_8(
        TypeTag_u32_Relations_u32(),
        rt::zeroed!(SizeTag_4),
        TypeTag_u16_Relations_u16(),
        d,
        v,
    )
}

#[inline(always)]
pub unsafe fn PromoteOddTo_Simd_u16_8_0_8043(d: Simd_u16_8_0, v: Vec128_u8_16) -> Vec128_u16_8 {
    PromoteOddTo_2_Simd_u16_8_0_Vec128_u8_16(
        TypeTag_u16_Relations_u16(),
        rt::zeroed!(SizeTag_2),
        TypeTag_u8_Relations_u8(),
        d,
        v,
    )
}
