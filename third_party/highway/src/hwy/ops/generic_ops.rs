// Copyright 2021 Google LLC
// Copyright 2023,2024 Arm Limited and/or
// its affiliates <open-source-office@arm.com>
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: BSD-3-Clause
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
// From third_party/highway/src/hwy/ops/generic_ops-inl.h

use crate::third_party::highway::src::hwy::base::{SizeTag, UnsignedTag, type_tag};
use crate::third_party::highway::src::hwy::ops::inside::{PromoteEvenTo, ShiftRight, promote_even_to, promote_odd_to};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    Gt, Mask128, Vec128, ge_i8, gt_vec128, lt_2, reverse2, reverse2_u32, reverse4, reverse4_u32, reverse8,
};

// ------------------------------ Reductions

// Targets follow one of two strategies. If HWY_NATIVE_REDUCE_SCALAR is toggled,
// they (RVV/SVE/Armv8/Emu128) implement reduce_sum and sum_of_lanes via Set.
// Otherwise, they (Armv7/PPC/scalar/WASM/x86) define zero to most of the
// sum_of_lanes overloads. For the latter group, we here define the remaining
// overloads, plus reduce_sum which uses them plus GetLane.

/// Allows reusing the same shuffle code for SumOfLanes/MinOfLanes/MaxOfLanes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddFunc {
    pub _empty: u8,
}

impl AddFunc {
    #[inline]
    pub unsafe fn call<T: Copy, const N: usize>(self, a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N>
    where
        Vec128<T, N>: Add,
    {
        add::<T, N>(a, b)
    }
}

/// No-op for vectors of at most one block.
#[inline(always)]
pub unsafe fn reduce_across_blocks<T: Copy, const N: usize>(
    p1: Simd<T, N>,
    p2: AddFunc,
    v: Vec128<T, N>,
) -> Vec128<T, N> {
    v
}

#[inline(always)]
pub unsafe fn reduce_within_blocks(d: Simd<u32, 4>, f: AddFunc, v3210: Vec128<u32, 4>) -> Vec128<u32, 4> {
    let v0123 = reverse4_u32(d, v3210);
    let v03_12_12_03 = f.call::<u32, 4>(v3210, v0123);
    let v12_03_03_12 = reverse2_u32(d, v03_12_12_03);
    f.call::<u32, 4>(v03_12_12_03, v12_03_03_12)
}

rt::forward!(Simd<u32, 4> as ReduceWithinBlocks<u32, 4>: reduce_within_blocks(d: Self, f: AddFunc, v3210: Vec128<u32, 4>) -> Vec128<u32, 4> = reduce_within_blocks);

#[inline(always)]
pub unsafe fn reduce_within_blocks_u16(d: Simd<u16, 8>, f: AddFunc, v76543210: Vec128<u16, 8>) -> Vec128<u16, 8> {
    // The upper half is reversed from the lower half; omit for brevity.
    let v34_25_16_07 = f.call::<u16, 8>(v76543210, reverse8(d, v76543210));
    let v0347_1625_1625_0347 = f.call::<u16, 8>(v34_25_16_07, reverse4(d, v34_25_16_07));
    f.call::<u16, 8>(v0347_1625_1625_0347, reverse2(d, v0347_1625_1625_0347))
}

rt::forward!(Simd<u16, 8> as ReduceWithinBlocks<u16, 8>: reduce_within_blocks(d: Self, f: AddFunc, v76543210: Vec128<u16, 8>) -> Vec128<u16, 8> = reduce_within_blocks_u16);

pub trait ReduceWithinBlocks<T, const N: usize>: Sized {
    unsafe fn reduce_within_blocks(d: Self, f: AddFunc, v3210: Vec128<T, N>) -> Vec128<T, N>;
}

#[inline(always)]
pub unsafe fn sum_of_lanes<T: Copy, const N: usize>(d: Simd<T, N>, mut v: Vec128<T, N>) -> Vec128<T, N>
where
    Simd<T, N>: ReduceWithinBlocks<T, N>,
{
    let f = rt::room!(AddFunc);
    v = reduce_across_blocks::<T, N>(d, f, v);
    <Simd<T, N> as ReduceWithinBlocks<T, N>>::reduce_within_blocks(d, f, v)
}

#[inline(always)]
pub unsafe fn reduce_sum<T: Copy, const N: usize>(d: Simd<T, N>, v: Vec128<T, N>) -> T
where
    Vec128<T, N>: GetLane<T>,
    Simd<T, N>: ReduceWithinBlocks<T, N>,
{
    <Vec128<T, N> as GetLane<T>>::get_lane(sum_of_lanes::<T, N>(d, v))
}

pub trait GetLane<T>: Sized {
    unsafe fn get_lane(v: Self) -> T;
}

// ------------------------------ sums_of2

#[inline(always)]
pub unsafe fn sums_of2_unsigned_tag<
    const LANE_SIZE: usize,
    T: Copy,
    const N: usize,
    U: Copy,
    const M: usize,
    const K: usize,
    const L: i32,
>(
    p1: UnsignedTag,
    p2: SizeTag<LANE_SIZE>,
    v: Vec128<T, N>,
) -> Vec128<U, M>
where
    Vec128<U, M>: Add + ShiftRight<L>,
    UnsignedTag: PromoteEvenTo<K, U, M, T, N, Simd<U, M>, Vec128<T, N>>,
{
    let dw = rt::room::<Simd<U, M>>();
    add::<U, M>(promote_even_to::<U, M, T, N, K>(dw, v), promote_odd_to::<U, M, T, N, K, L>(dw, v))
}

#[inline(always)]
pub unsafe fn sums_of2<
    T: Copy,
    const N: usize,
    U: Copy,
    const M: usize,
    const K: usize,
    const L: usize,
    const N2: i32,
>(
    v: Vec128<T, N>,
) -> Vec128<U, M>
where
    Vec128<U, M>: Add + ShiftRight<N2>,
    UnsignedTag: PromoteEvenTo<L, U, M, T, N, Simd<U, M>, Vec128<T, N>>,
{
    sums_of2_unsigned_tag::<K, T, N, U, M, L, N2>(type_tag::<0>(), rt::zeroed::<SizeTag<K>>(), v)
}

// ================================================== Operator wrapper

// SVE* and RVV currently cannot define operators and have already defined
// (only) the corresponding functions such as Add.

#[inline(always)]
pub unsafe fn add<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N>
where
    Vec128<T, N>: Add,
{
    <Vec128<T, N> as Add>::add(a, b)
}

pub trait Add: Sized {
    unsafe fn add(a: Self, b: Self) -> Self;
}

#[inline(always)]
pub unsafe fn sub<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N>
where
    Vec128<T, N>: Sub,
{
    <Vec128<T, N> as Sub>::sub(a, b)
}

pub trait Sub: Sized {
    unsafe fn sub(a: Self, b: Self) -> Self;
}

#[inline(always)]
pub unsafe fn eq<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Mask128<T, N>
where
    Vec128<T, N>: Eq<T, N>,
{
    <Vec128<T, N> as Eq<T, N>>::eq(a, b)
}

pub trait Eq<T, const N: usize>: Sized {
    unsafe fn eq(a: Self, b: Self) -> Mask128<T, N>;
}

#[inline(always)]
pub unsafe fn lt<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Mask128<T, N>
where
    UnsignedTag: Gt<T, N>,
{
    lt_2::<T, N>(a, b)
}

#[inline(always)]
pub unsafe fn gt(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> { gt_vec128::<u16, 8>(a, b) }

#[inline(always)]
pub unsafe fn ge(a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> { ge_i8(a, b) }
