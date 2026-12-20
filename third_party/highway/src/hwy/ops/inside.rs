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

use crate::third_party::highway::src::hwy::base::{SizeTag, limits_max_u16, limits_max_u8, type_tag};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{ShiftRight, Vec128, and, bit_cast, set_u16, set_u32};

pub trait PromoteEvenTo<const TO_LANE_SIZE: usize, T, const N: usize, U, const M: usize, D, V>: Sized {
    unsafe fn promote_even_to(p1: SizeTag<0>, p2: SizeTag<TO_LANE_SIZE>, p3: SizeTag<0>, d_to: D, v: V)
    -> Vec128<T, N>;
}

/// Unsigned to unsigned PromoteEvenTo/PromoteOddTo
#[inline(always)]
pub unsafe fn promote_even_to_unsigned_tag_2(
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
    and::<u16, 8>(bit_cast::<u16, 8, u8, 16>(d_to, v), set_u16(d_to, limits_max_u8() as u16))
}

#[inline(always)]
pub unsafe fn promote_even_to_unsigned_tag_4(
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
    and::<u32, 4>(bit_cast::<u32, 4, u16, 8>(d_to, v), set_u32(d_to, limits_max_u16() as u32))
}

impl PromoteEvenTo<2, u16, 8, u8, 16, Simd<u16, 8>, Vec128<u8, 16>> for SizeTag<0> {
    #[inline(always)]
    unsafe fn promote_even_to(
        p1: Self,
        p2: SizeTag<2>,
        p3: Self,
        d_to: Simd<u16, 8>,
        v: Vec128<u8, 16>,
    ) -> Vec128<u16, 8> {
        promote_even_to_unsigned_tag_2(p1, p2, p3, d_to, v)
    }
}

impl PromoteEvenTo<4, u32, 4, u16, 8, Simd<u32, 4>, Vec128<u16, 8>> for SizeTag<0> {
    #[inline(always)]
    unsafe fn promote_even_to(
        p1: Self,
        p2: SizeTag<4>,
        p3: Self,
        d_to: Simd<u32, 4>,
        v: Vec128<u16, 8>,
    ) -> Vec128<u32, 4> {
        promote_even_to_unsigned_tag_4(p1, p2, p3, d_to, v)
    }
}

#[inline(always)]
pub unsafe fn promote_odd_to_unsigned_tag<
    const TO_LANE_SIZE: usize,
    T: Copy,
    const N: usize,
    U: Copy,
    const M: usize,
    const K: i32,
>(
    p1: SizeTag<0>,
    p2: SizeTag<TO_LANE_SIZE>,
    p3: SizeTag<0>,
    d_to: Simd<T, N>,
    v: Vec128<U, M>,
) -> Vec128<T, N>
where
    Vec128<T, N>: ShiftRight<K>,
{
    // On little-endian targets, need to shift each lane of the bitcasted vector
    // right by kToLaneSize * 4 bits to get the bits of the odd source lanes into
    // the lower kToLaneSize * 4 bits of the result.

    // The right shift below will zero out the upper kToLaneSize * 4 bits of the
    // result.
    <Vec128<T, N> as ShiftRight<K>>::shift_right(bit_cast::<T, N, U, M>(d_to, v))
}

#[inline(always)]
pub unsafe fn promote_even_to<T: Copy, const N: usize, U: Copy, const M: usize, const K: usize>(
    d: Simd<T, N>,
    v: Vec128<U, M>,
) -> Vec128<T, N>
where
    SizeTag<0>: PromoteEvenTo<K, T, N, U, M, Simd<T, N>, Vec128<U, M>>,
{
    <SizeTag<0> as PromoteEvenTo<K, T, N, U, M, Simd<T, N>, Vec128<U, M>>>::promote_even_to(
        type_tag::<0>(),
        rt::zeroed::<SizeTag<K>>(),
        type_tag::<0>(),
        d,
        v,
    )
}

#[inline(always)]
pub unsafe fn promote_odd_to<T: Copy, const N: usize, U: Copy, const M: usize, const K: usize, const L: i32>(
    d: Simd<T, N>,
    v: Vec128<U, M>,
) -> Vec128<T, N>
where
    Vec128<T, N>: ShiftRight<L>,
{
    promote_odd_to_unsigned_tag::<K, T, N, U, M, L>(type_tag::<0>(), rt::zeroed::<SizeTag<K>>(), type_tag::<0>(), d, v)
}
