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

use crate::third_party::highway::src::hwy::base::{SizeTag, TypeTag};
use crate::third_party::highway::src::hwy::ops::inside::{
    PromoteEvenTo_Simd_u16_8_0_3f27, PromoteEvenTo_Simd_u32_4_0_c84d, PromoteOddTo_Simd_u16_8_0_8043,
    PromoteOddTo_Simd_u32_4_0_5dd1,
};
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    GetLane_u16_8, GetLane_u32_4, Mask128, Reverse2_Simd_u16_8_0, Reverse2_Simd_u32_4_0, Reverse4_Simd_u16_8_0,
    Reverse4_Simd_u32_4_0, Reverse8_Simd_u16_8_0, Vec128, op_add_4, op_add_8, op_eq_16, op_eq_8, op_ge_i8_16,
    op_gt_u16_8, op_lt_u16_8, op_lt_u8_16, op_sub_16, op_sub_8,
};

// ------------------------------ Reductions

// Targets follow one of two strategies. If HWY_NATIVE_REDUCE_SCALAR is toggled,
// they (RVV/SVE/Armv8/Emu128) implement ReduceSum and SumOfLanes via Set.
// Otherwise, they (Armv7/PPC/scalar/WASM/x86) define zero to most of the
// SumOfLanes overloads. For the latter group, we here define the remaining
// overloads, plus ReduceSum which uses them plus GetLane.

/// Allows reusing the same shuffle code for SumOfLanes/MinOfLanes/MaxOfLanes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddFunc {
    pub _empty: u8,
}

impl AddFunc {
    #[inline]
    pub unsafe fn call_Vec128_u32_4(self, a: Vec128<u32, 4>, b: Vec128<u32, 4>) -> Vec128<u32, 4> {
        Add_Vec128_u32_4(a, b)
    }

    #[inline]
    pub unsafe fn call_Vec128_u16_8(self, a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Vec128<u16, 8> {
        Add_Vec128_u16_8(a, b)
    }
}

/// No-op for vectors of at most one block.
#[inline(always)]
pub unsafe fn ReduceAcrossBlocks<T: Copy, const N: usize>(
    p1: Simd<T, N>,
    p2: AddFunc,
    v: Vec128<T, N>,
) -> Vec128<T, N> {
    v
}

#[inline(always)]
pub unsafe fn ReduceWithinBlocks_Simd_u32_4_0_AddFunc(
    d: Simd<u32, 4>,
    f: AddFunc,
    v3210: Vec128<u32, 4>,
) -> Vec128<u32, 4> {
    let v0123 = Reverse4_Simd_u32_4_0(d, v3210);
    let v03_12_12_03 = f.call_Vec128_u32_4(v3210, v0123);
    let v12_03_03_12 = Reverse2_Simd_u32_4_0(d, v03_12_12_03);
    f.call_Vec128_u32_4(v03_12_12_03, v12_03_03_12)
}

#[inline(always)]
pub unsafe fn ReduceWithinBlocks_Simd_u16_8_0_AddFunc(
    d: Simd<u16, 8>,
    f: AddFunc,
    v76543210: Vec128<u16, 8>,
) -> Vec128<u16, 8> {
    // The upper half is reversed from the lower half; omit for brevity.
    let v34_25_16_07 = f.call_Vec128_u16_8(v76543210, Reverse8_Simd_u16_8_0(d, v76543210));
    let v0347_1625_1625_0347 = f.call_Vec128_u16_8(v34_25_16_07, Reverse4_Simd_u16_8_0(d, v34_25_16_07));
    f.call_Vec128_u16_8(v0347_1625_1625_0347, Reverse2_Simd_u16_8_0(d, v0347_1625_1625_0347))
}

#[inline(always)]
pub unsafe fn SumOfLanes_Simd_u32_4_0(d: Simd<u32, 4>, mut v: Vec128<u32, 4>) -> Vec128<u32, 4> {
    let f = rt::room!(AddFunc);
    v = ReduceAcrossBlocks::<u32, 4>(d, f, v);
    ReduceWithinBlocks_Simd_u32_4_0_AddFunc(d, f, v)
}

#[inline(always)]
pub unsafe fn SumOfLanes_Simd_u16_8_0(d: Simd<u16, 8>, mut v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    let f = rt::room!(AddFunc);
    v = ReduceAcrossBlocks::<u16, 8>(d, f, v);
    ReduceWithinBlocks_Simd_u16_8_0_AddFunc(d, f, v)
}

#[inline(always)]
pub unsafe fn ReduceSum_Simd_u32_4_0(d: Simd<u32, 4>, v: Vec128<u32, 4>) -> u32 {
    GetLane_u32_4(SumOfLanes_Simd_u32_4_0(d, v))
}

#[inline(always)]
pub unsafe fn ReduceSum_Simd_u16_8_0(d: Simd<u16, 8>, v: Vec128<u16, 8>) -> u16 {
    GetLane_u16_8(SumOfLanes_Simd_u16_8_0(d, v))
}

// ------------------------------ SumsOf2

#[inline(always)]
pub unsafe fn SumsOf2_UnsignedTag_1_Vec128_u8_16(p1: SizeTag<0>, p2: SizeTag<1>, v: Vec128<u8, 16>) -> Vec128<u16, 8> {
    let dw = rt::room!(Simd<u16, 8>);
    Add_Vec128_u16_8(PromoteEvenTo_Simd_u16_8_0_3f27(dw, v), PromoteOddTo_Simd_u16_8_0_8043(dw, v))
}

#[inline(always)]
pub unsafe fn SumsOf2_UnsignedTag_2_Vec128_u16_8(p1: SizeTag<0>, p2: SizeTag<2>, v: Vec128<u16, 8>) -> Vec128<u32, 4> {
    let dw = rt::room!(Simd<u32, 4>);
    Add_Vec128_u32_4(PromoteEvenTo_Simd_u32_4_0_c84d(dw, v), PromoteOddTo_Simd_u32_4_0_5dd1(dw, v))
}

#[inline(always)]
pub unsafe fn SumsOf2_Vec128_u8_16(v: Vec128<u8, 16>) -> Vec128<u16, 8> {
    SumsOf2_UnsignedTag_1_Vec128_u8_16(TypeTag::<0>(), rt::zeroed!(SizeTag<1>), v)
}

#[inline(always)]
pub unsafe fn SumsOf2_Vec128_u16_8(v: Vec128<u16, 8>) -> Vec128<u32, 4> {
    SumsOf2_UnsignedTag_2_Vec128_u16_8(TypeTag::<0>(), rt::zeroed!(SizeTag<2>), v)
}

// ================================================== Operator wrapper

// SVE* and RVV currently cannot define operators and have already defined
// (only) the corresponding functions such as Add.

#[inline(always)]
pub unsafe fn Add_Vec128_u32_4(a: Vec128<u32, 4>, b: Vec128<u32, 4>) -> Vec128<u32, 4> { op_add_4(a, b) }

#[inline(always)]
pub unsafe fn Add_Vec128_u16_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Vec128<u16, 8> { op_add_8(a, b) }

#[inline(always)]
pub unsafe fn Sub_Vec128_u8_16(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Vec128<u8, 16> { op_sub_16(a, b) }

#[inline(always)]
pub unsafe fn Sub_Vec128_u16_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Vec128<u16, 8> { op_sub_8(a, b) }

#[inline(always)]
pub unsafe fn Eq_Vec128_u8_16(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> { op_eq_16(a, b) }

#[inline(always)]
pub unsafe fn Eq_Vec128_u16_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> { op_eq_8(a, b) }

#[inline(always)]
pub unsafe fn Lt_Vec128_u8_16(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> { op_lt_u8_16(a, b) }

#[inline(always)]
pub unsafe fn Lt_Vec128_u16_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> { op_lt_u16_8(a, b) }

#[inline(always)]
pub unsafe fn Gt_Vec128_u16_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> { op_gt_u16_8(a, b) }

#[inline(always)]
pub unsafe fn Ge_Vec128_i8_16(a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> { op_ge_i8_16(a, b) }
