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

use crate::third_party::highway::src::hwy::base::{LimitsMax_u16, LimitsMax_u8, SizeTag, TypeTag};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    And, BitCast, Set_Simd_u16_8_0, Set_Simd_u32_4_0, ShiftRight_16_4, ShiftRight_8_8, Vec128,
};

/// Unsigned to unsigned PromoteEvenTo/PromoteOddTo
#[inline(always)]
pub unsafe fn PromoteEvenTo_2_Simd_u16_8_0_Vec128_u8_16(
    p1: SizeTag<0>,
    p2: SizeTag<2>,
    p3: SizeTag<0>,
    d_to: Simd<u16, 8>,
    v: Vec128<u8, 16>,
) -> Vec128<u16, 8> {
    // On little-endian targets, the bits of the even source lanes are already
    // in the lower kToLaneSize * 4 bits of the lanes of the bitcasted vector.

    // Simply need to zero out the upper bits of each lane of the bitcasted
    // vector.
    And::<u16, 8>(BitCast::<u16, 8, u8, 16>(d_to, v), Set_Simd_u16_8_0(d_to, LimitsMax_u8() as u16))
}

#[inline(always)]
pub unsafe fn PromoteEvenTo_4_Simd_u32_4_0_Vec128_u16_8(
    p1: SizeTag<0>,
    p2: SizeTag<4>,
    p3: SizeTag<0>,
    d_to: Simd<u32, 4>,
    v: Vec128<u16, 8>,
) -> Vec128<u32, 4> {
    // On little-endian targets, the bits of the even source lanes are already
    // in the lower kToLaneSize * 4 bits of the lanes of the bitcasted vector.

    // Simply need to zero out the upper bits of each lane of the bitcasted
    // vector.
    And::<u32, 4>(BitCast::<u32, 4, u16, 8>(d_to, v), Set_Simd_u32_4_0(d_to, LimitsMax_u16() as u32))
}

#[inline(always)]
pub unsafe fn PromoteOddTo_2_Simd_u16_8_0_Vec128_u8_16(
    p1: SizeTag<0>,
    p2: SizeTag<2>,
    p3: SizeTag<0>,
    d_to: Simd<u16, 8>,
    v: Vec128<u8, 16>,
) -> Vec128<u16, 8> {
    // On little-endian targets, need to shift each lane of the bitcasted vector
    // right by kToLaneSize * 4 bits to get the bits of the odd source lanes into
    // the lower kToLaneSize * 4 bits of the result.

    // The right shift below will zero out the upper kToLaneSize * 4 bits of the
    // result.
    ShiftRight_8_8(BitCast::<u16, 8, u8, 16>(d_to, v))
}

#[inline(always)]
pub unsafe fn PromoteOddTo_4_Simd_u32_4_0_Vec128_u16_8(
    p1: SizeTag<0>,
    p2: SizeTag<4>,
    p3: SizeTag<0>,
    d_to: Simd<u32, 4>,
    v: Vec128<u16, 8>,
) -> Vec128<u32, 4> {
    // On little-endian targets, need to shift each lane of the bitcasted vector
    // right by kToLaneSize * 4 bits to get the bits of the odd source lanes into
    // the lower kToLaneSize * 4 bits of the result.

    // The right shift below will zero out the upper kToLaneSize * 4 bits of the
    // result.
    ShiftRight_16_4(BitCast::<u32, 4, u16, 8>(d_to, v))
}

#[inline(always)]
pub unsafe fn PromoteEvenTo_Simd_u32_4_0_c84d(d: Simd<u32, 4>, v: Vec128<u16, 8>) -> Vec128<u32, 4> {
    PromoteEvenTo_4_Simd_u32_4_0_Vec128_u16_8(TypeTag::<0>(), rt::zeroed!(SizeTag<4>), TypeTag::<0>(), d, v)
}

#[inline(always)]
pub unsafe fn PromoteEvenTo_Simd_u16_8_0_3f27(d: Simd<u16, 8>, v: Vec128<u8, 16>) -> Vec128<u16, 8> {
    PromoteEvenTo_2_Simd_u16_8_0_Vec128_u8_16(TypeTag::<0>(), rt::zeroed!(SizeTag<2>), TypeTag::<0>(), d, v)
}

#[inline(always)]
pub unsafe fn PromoteOddTo_Simd_u32_4_0_5dd1(d: Simd<u32, 4>, v: Vec128<u16, 8>) -> Vec128<u32, 4> {
    PromoteOddTo_4_Simd_u32_4_0_Vec128_u16_8(TypeTag::<0>(), rt::zeroed!(SizeTag<4>), TypeTag::<0>(), d, v)
}

#[inline(always)]
pub unsafe fn PromoteOddTo_Simd_u16_8_0_8043(d: Simd<u16, 8>, v: Vec128<u8, 16>) -> Vec128<u16, 8> {
    PromoteOddTo_2_Simd_u16_8_0_Vec128_u8_16(TypeTag::<0>(), rt::zeroed!(SizeTag<2>), TypeTag::<0>(), d, v)
}
