// Copyright 2019 Google LLC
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
// From third_party/highway/src/hwy/ops/x86_128-inl.h

use crate::third_party::highway::src::hwy::base::{
    BitCastScalar_u16_u16, LimitsMax_u16, LimitsMax_u8, Num0BitsAboveMS1Bit_Nonzero32, Num0BitsBelowLS1Bit_Nonzero32,
    SizeTag, TypeTag,
};
use crate::third_party::highway::src::hwy::ops::shared::{Simd, kPrivateLanes};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vec128<T, const N: usize> {
    pub raw: rt::x86::__m128i,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mask128<T, const N: usize> {
    // Lanes are either FF..FF or 0.
    pub raw: rt::x86::__m128i,
    pub _of: std::marker::PhantomData<T>,
}

// ------------------------------ Zero

/// Use HWY_MAX_LANES_D here because VFromD is defined in terms of Zero.
#[inline(always)]
pub unsafe fn Zero<T: Copy, const N: usize>(p1: Simd<T, N>) -> Vec128<T, N> {
    Vec128::<T, N> { raw: rt::x86::_mm_setzero_si128(), _of: std::marker::PhantomData }
}

// ------------------------------ BitCast

#[inline(always)]
pub unsafe fn BitCastToInteger(v: rt::x86::__m128i) -> rt::x86::__m128i { v }

#[inline(always)]
pub unsafe fn BitCastToByte<T: Copy, const N: usize>(v: Vec128<T, N>) -> Vec128<u8, 16> {
    Vec128::<u8, 16> { raw: BitCastToInteger(v.raw), _of: std::marker::PhantomData }
}

/// Cannot rely on function overloading because return types differ.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitCastFromInteger128<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> BitCastFromInteger128<T> {
    #[inline(always)]
    pub unsafe fn call(this: *mut Self, v: rt::x86::__m128i) -> rt::x86::__m128i { v }
}

#[inline(always)]
pub unsafe fn BitCastFromByte<T: Copy, const N: usize>(p1: Simd<T, N>, v: Vec128<u8, 16>) -> Vec128<T, N> {
    Vec128::<T, N> {
        raw: BitCastFromInteger128::<T>::call(&mut rt::zeroed::<BitCastFromInteger128<T>>(), v.raw),
        _of: std::marker::PhantomData,
    }
}

#[inline(always)]
pub unsafe fn BitCast<T: Copy, const N: usize, FromT: Copy, const M: usize>(
    d: Simd<T, N>,
    v: Vec128<FromT, M>,
) -> Vec128<T, N> {
    BitCastFromByte::<T, N>(d, BitCastToByte::<FromT, M>(v))
}

// ------------------------------ Set

#[inline(always)]
pub unsafe fn Set_Simd_i8_16_0(p1: Simd<i8, 16>, t: i8) -> Vec128<i8, 16> {
    // NOLINT
    Vec128::<i8, 16> { raw: rt::x86::_mm_set1_epi8(t), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn Set_Simd_u8_16_0(p1: Simd<u8, 16>, t: u8) -> Vec128<u8, 16> {
    // NOLINT
    Vec128::<u8, 16> { raw: rt::x86::_mm_set1_epi8(t as i8), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn Set_Simd_i16_8_0(p1: Simd<i16, 8>, t: i16) -> Vec128<i16, 8> {
    // NOLINT
    Vec128::<i16, 8> { raw: rt::x86::_mm_set1_epi16(t), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn Set_Simd_u16_8_0(p1: Simd<u16, 8>, t: u16) -> Vec128<u16, 8> {
    // NOLINT
    Vec128::<u16, 8> { raw: rt::x86::_mm_set1_epi16(t as i16), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn Set_Simd_u32_4_0(p1: Simd<u32, 4>, t: u32) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_set1_epi32(t as i32), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn GetLane_u16_8(v: Vec128<u16, 8>) -> u16 {
    let du = rt::room!(Simd<u16, 8>);
    let bits = (rt::x86::_mm_cvtsi128_si32(BitCast::<u16, 8, u16, 8>(du, v).raw) & 0xFFFF) as u16;
    BitCastScalar_u16_u16(&raw const bits)
}

#[inline(always)]
pub unsafe fn GetLane_u32_4(v: Vec128<u32, 4>) -> u32 { rt::x86::_mm_cvtsi128_si32(v.raw) as u32 }

#[inline(always)]
pub unsafe fn Dup128VecFromValues_Simd_i16_8_0(
    p1: Simd<i16, 8>,
    t0: i16,
    t1: i16,
    t2: i16,
    t3: i16,
    t4: i16,
    t5: i16,
    t6: i16,
    t7: i16,
) -> Vec128<i16, 8> {
    Vec128::<i16, 8> { raw: rt::x86::_mm_setr_epi16(t0, t1, t2, t3, t4, t5, t6, t7), _of: std::marker::PhantomData }
}

// ================================================== LOGICAL

// ------------------------------ And

#[inline(always)]
pub unsafe fn And<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N> {
    let d = rt::room::<Simd<T, N>>(); // for float16_t
    let du = rt::room::<Simd<T, N>>();
    BitCast::<T, N, T, N>(
        d,
        Vec128::<T, N> {
            raw: rt::x86::_mm_and_si128(BitCast::<T, N, T, N>(du, a).raw, BitCast::<T, N, T, N>(du, b).raw),
            _of: std::marker::PhantomData,
        },
    )
}

// ------------------------------ Or

#[inline(always)]
pub unsafe fn Or<T: Copy, const N: usize, U: Copy>(a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N> {
    let d = rt::room::<Simd<T, N>>(); // for float16_t
    let du = rt::room::<Simd<U, N>>();
    BitCast::<T, N, U, N>(
        d,
        Vec128::<U, N> {
            raw: rt::x86::_mm_or_si128(BitCast::<U, N, T, N>(du, a).raw, BitCast::<U, N, T, N>(du, b).raw),
            _of: std::marker::PhantomData,
        },
    )
}

// ------------------------------ Xor

#[inline(always)]
pub unsafe fn Xor<T: Copy, const N: usize, U: Copy>(a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N> {
    let d = rt::room::<Simd<T, N>>(); // for float16_t
    let du = rt::room::<Simd<U, N>>();
    BitCast::<T, N, U, N>(
        d,
        Vec128::<U, N> {
            raw: rt::x86::_mm_xor_si128(BitCast::<U, N, T, N>(du, a).raw, BitCast::<U, N, T, N>(du, b).raw),
            _of: std::marker::PhantomData,
        },
    )
}

/// ------------------------------ Not
#[inline(always)]
pub unsafe fn Not_Vec128_i8_16(v: Vec128<i8, 16>) -> Vec128<i8, 16> {
    let d = rt::room!(Simd<i8, 16>);
    let di = rt::room!(Simd<i8, 16>);
    Xor::<i8, 16, u8>(v, BitCast::<i8, 16, i8, 16>(d, Set_Simd_i8_16_0(di, -1)))
}

// ------------------------------ Mask

/// Mask and Vec are the same (true = FF..FF).
#[inline(always)]
pub unsafe fn MaskFromVec<T: Copy, const N: usize>(v: Vec128<T, N>) -> Mask128<T, N> {
    Mask128::<T, N> { raw: v.raw, _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn VecFromMask<T: Copy, const N: usize>(v: Mask128<T, N>) -> Vec128<T, N> {
    Vec128::<T, N> { raw: v.raw, _of: std::marker::PhantomData }
}

/// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn VecFromMask_T<T: Copy, const N: usize>(p1: Simd<T, N>, v: Mask128<T, N>) -> Vec128<T, N> {
    VecFromMask::<T, N>(v)
}

// ------------------------------ Mask logical

#[inline(always)]
pub unsafe fn Not_i8_16(m: Mask128<i8, 16>) -> Mask128<i8, 16> {
    let d = rt::room!(Simd<i8, 16>);
    MaskFromVec::<i8, 16>(Not_Vec128_i8_16(VecFromMask_T::<i8, 16>(d, m)))
}

#[inline(always)]
pub unsafe fn Or_1978<T: Copy, const N: usize>(a: Mask128<T, N>, b: Mask128<T, N>) -> Mask128<T, N> {
    let d = rt::room::<Simd<T, N>>();
    MaskFromVec::<T, N>(Or::<T, N, T>(VecFromMask_T::<T, N>(d, a), VecFromMask_T::<T, N>(d, b)))
}

// ------------------------------ ShiftRight

#[inline(always)]
pub unsafe fn ShiftRight_8_8(v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    Vec128::<u16, 8> { raw: rt::x86::_mm_srli_epi16(v.raw, 8i32), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn ShiftRight_16_4(v: Vec128<u32, 4>) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_srli_epi32(v.raw, 16i32), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn LoadU<T: Copy, const N: usize>(p1: Simd<T, N>, p: *const T) -> Vec128<T, N> {
    Vec128::<T, N> { raw: rt::x86::_mm_loadu_si128(p as *const rt::x86::__m128i), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn StoreU_Simd_i8_16_0(v: Vec128<i8, 16>, p2: Simd<i8, 16>, p: *mut i8) {
    rt::x86::_mm_storeu_si128(p as *mut rt::x86::__m128i, v.raw);
}

// ================================================== SWIZZLE (1)

/// ------------------------------ TableLookupBytes
#[inline(always)]
pub unsafe fn TableLookupBytes_u16_8_i16_8(bytes: Vec128<u16, 8>, from: Vec128<i16, 8>) -> Vec128<i16, 8> {
    let d = rt::room!(Simd<i16, 8>);
    let du8 = rt::room!(Simd<u8, 16>);
    let du8_bytes = rt::room!(Simd<u8, 16>);
    BitCast::<i16, 8, u8, 16>(
        d,
        Vec128::<u8, 16> {
            raw: rt::x86::_mm_shuffle_epi8(
                BitCast::<u8, 16, u16, 8>(du8_bytes, bytes).raw,
                BitCast::<u8, 16, i16, 8>(du8, from).raw,
            ),
            _of: std::marker::PhantomData,
        },
    )
}

// ------------------------------ Shuffles (ShiftRight, TableLookupBytes)

// Notation: let Vec128<int32_t> have lanes 3,2,1,0 (0 is least-significant).
// Shuffle0321 rotates one lane to the right (the previous least-significant
// lane is now most-significant). These could also be implemented via
// CombineShiftRightBytes but the shuffle_abcd notation is more convenient.

/// Swap 32-bit halves in 64-bit halves.
#[inline(always)]
pub unsafe fn Shuffle2301_u32_4(v: Vec128<u32, 4>) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_shuffle_epi32::<0xb1>(v.raw), _of: std::marker::PhantomData }
}

/// Reverse
#[inline(always)]
pub unsafe fn Shuffle0123(v: Vec128<u32, 4>) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_shuffle_epi32::<0x1b>(v.raw), _of: std::marker::PhantomData }
}

// Comparisons fill a lane with 1-bits if the condition is true, else 0.

#[inline(always)]
pub unsafe fn RebindMask<T: Copy, const NFrom: usize, TFrom: Copy>(
    dto: Simd<T, NFrom>,
    m: Mask128<TFrom, NFrom>,
) -> Mask128<T, NFrom> {
    let d = rt::room::<Simd<TFrom, NFrom>>();
    MaskFromVec::<T, NFrom>(BitCast::<T, NFrom, TFrom, NFrom>(dto, VecFromMask_T::<TFrom, NFrom>(d, m)))
}

// ------------------------------ Equality

/// Unsigned
#[inline(always)]
pub unsafe fn op_eq_16(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> {
    Mask128::<u8, 16> { raw: rt::x86::_mm_cmpeq_epi8(a.raw, b.raw), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn op_eq_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> {
    Mask128::<u16, 8> { raw: rt::x86::_mm_cmpeq_epi16(a.raw, b.raw), _of: std::marker::PhantomData }
}

// ------------------------------ Strict inequality

#[inline(always)]
pub unsafe fn Gt_16(p1: SizeTag<256>, a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> {
    Mask128::<i8, 16> { raw: rt::x86::_mm_cmpgt_epi8(a.raw, b.raw), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn Gt_8(p1: SizeTag<256>, a: Vec128<i16, 8>, b: Vec128<i16, 8>) -> Mask128<i16, 8> {
    Mask128::<i16, 8> { raw: rt::x86::_mm_cmpgt_epi16(a.raw, b.raw), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn Gt_u8_16(p1: SizeTag<0>, a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> {
    let du = rt::room!(Simd<u8, 16>);
    let di = rt::room!(Simd<i8, 16>);
    let msb = Set_Simd_u8_16_0(du, (LimitsMax_u8() as i32 >> 1).wrapping_add(1) as u8);
    let sa = BitCast::<i8, 16, u8, 16>(di, Xor::<u8, 16, u8>(a, msb));
    let sb = BitCast::<i8, 16, u8, 16>(di, Xor::<u8, 16, u8>(b, msb));
    RebindMask::<u8, 16, i8>(du, Gt_16(rt::zeroed!(SizeTag<256>), sa, sb))
}

#[inline(always)]
pub unsafe fn Gt_u16_8(p1: SizeTag<0>, a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> {
    let du = rt::room!(Simd<u16, 8>);
    let di = rt::room!(Simd<i16, 8>);
    let msb = Set_Simd_u16_8_0(du, (LimitsMax_u16() as i32 >> 1).wrapping_add(1) as u16);
    let sa = BitCast::<i16, 8, u16, 8>(di, Xor::<u16, 8, u16>(a, msb));
    let sb = BitCast::<i16, 8, u16, 8>(di, Xor::<u16, 8, u16>(b, msb));
    RebindMask::<u16, 8, i16>(du, Gt_8(rt::zeroed!(SizeTag<256>), sa, sb))
}

#[inline(always)]
pub unsafe fn op_gt_i16_8(a: Vec128<i16, 8>, b: Vec128<i16, 8>) -> Mask128<i16, 8> { Gt_8(TypeTag::<256>(), a, b) }

#[inline(always)]
pub unsafe fn op_gt_i8_16(a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> { Gt_16(TypeTag::<256>(), a, b) }

#[inline(always)]
pub unsafe fn op_gt_u8_16(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> { Gt_u8_16(TypeTag::<0>(), a, b) }

#[inline(always)]
pub unsafe fn op_gt_u16_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> { Gt_u16_8(TypeTag::<0>(), a, b) }

// ------------------------------ Weak inequality

#[inline(always)]
pub unsafe fn Ge_i8_16(tag: SizeTag<256>, a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> {
    Not_i8_16(Gt_16(tag, b, a))
}

#[inline(always)]
pub unsafe fn op_ge_i8_16(a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> { Ge_i8_16(TypeTag::<256>(), a, b) }

// ------------------------------ Reversed comparisons

#[inline(always)]
pub unsafe fn op_lt_i16_8(a: Vec128<i16, 8>, b: Vec128<i16, 8>) -> Mask128<i16, 8> { op_gt_i16_8(b, a) }

#[inline(always)]
pub unsafe fn op_lt_i8_16(a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> { op_gt_i8_16(b, a) }

#[inline(always)]
pub unsafe fn op_lt_u8_16(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> { op_gt_u8_16(b, a) }

#[inline(always)]
pub unsafe fn op_lt_u16_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> { op_gt_u16_8(b, a) }

// ------------------------------ Iota (Load)

#[inline(always)]
pub unsafe fn Iota0_Simd_i8_16_0(p1: Simd<i8, 16>) -> Vec128<i8, 16> {
    Vec128::<i8, 16> {
        raw: rt::x86::_mm_set_epi8(
            15i8, 14i8, 13i8, 12i8, 11i8, 10i8, 9i8, 8i8, 7i8, 6i8, 5i8, 4i8, 3i8, 2i8, 1i8, 0i8,
        ),
        _of: std::marker::PhantomData,
    }
}

#[inline(always)]
pub unsafe fn Iota0_Simd_i16_8_0(p1: Simd<i16, 8>) -> Vec128<i16, 8> {
    Vec128::<i16, 8> {
        raw: rt::x86::_mm_set_epi16(7i16, 6i16, 5i16, 4i16, 3i16, 2i16, 1i16, 0i16),
        _of: std::marker::PhantomData,
    }
}

// ------------------------------ FirstN (Iota, Lt)

#[inline(always)]
pub unsafe fn FirstN_Simd_u8_16_0_Mask128_u8_16(d: Simd<u8, 16>, mut num: usize) -> Mask128<u8, 16> {
    let kN: usize = 16;
    // For AVX3, this ensures `num` <= 255 as required by bzhi, which only looks
    // at the lower 8 bits; for AVX2 and below, this ensures `num` fits in TI.
    num = if num < kN { num } else { kN };
    let di = rt::room!(Simd<i8, 16>); // Signed comparisons are cheaper.
    RebindMask::<u8, 16, i8>(d, op_lt_i8_16(Iota0_Simd_i8_16_0(di), Set_Simd_i8_16_0(di, num as i8)))
}

#[inline(always)]
pub unsafe fn FirstN_Simd_u16_8_0_Mask128_u16_8(d: Simd<u16, 8>, mut num: usize) -> Mask128<u16, 8> {
    let kN: usize = 8;
    // For AVX3, this ensures `num` <= 255 as required by bzhi, which only looks
    // at the lower 8 bits; for AVX2 and below, this ensures `num` fits in TI.
    num = if num < kN { num } else { kN };
    let di = rt::room!(Simd<i16, 8>); // Signed comparisons are cheaper.
    RebindMask::<u16, 8, i16>(d, op_lt_i16_8(Iota0_Simd_i16_8_0(di), Set_Simd_i16_8_0(di, num as i16)))
}

#[inline(always)]
pub unsafe fn op_add_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Vec128<u16, 8> {
    Vec128::<u16, 8> { raw: rt::x86::_mm_add_epi16(a.raw, b.raw), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn op_add_4(a: Vec128<u32, 4>, b: Vec128<u32, 4>) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_add_epi32(a.raw, b.raw), _of: std::marker::PhantomData }
}

// ------------------------------ Subtraction

/// Unsigned
#[inline(always)]
pub unsafe fn op_sub_16(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Vec128<u8, 16> {
    Vec128::<u8, 16> { raw: rt::x86::_mm_sub_epi8(a.raw, b.raw), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn op_sub_8(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Vec128<u16, 8> {
    Vec128::<u16, 8> { raw: rt::x86::_mm_sub_epi16(a.raw, b.raw), _of: std::marker::PhantomData }
}

/// Generic for all vector lengths (128-bit sufficient if SSE2).
#[inline(always)]
pub unsafe fn Reverse2_Simd_u16_8_0(d: Simd<u16, 8>, v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    let di = rt::room!(Simd<i16, 8>);
    let shuffle = Dup128VecFromValues_Simd_i16_8_0(di, 0x0302, 0x0100, 0x0706, 0x0504, 0x0B0A, 0x0908, 0x0F0E, 0x0D0C);
    BitCast::<u16, 8, i16, 8>(d, TableLookupBytes_u16_8_i16_8(v, shuffle))
}

/// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn Reverse2_Simd_u32_4_0(p1: Simd<u32, 4>, v: Vec128<u32, 4>) -> Vec128<u32, 4> { Shuffle2301_u32_4(v) }

// ------------------------------ Reverse4

#[inline(always)]
pub unsafe fn Reverse4_Simd_u16_8_0(d: Simd<u16, 8>, v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    let du = rt::room!(Simd<u16, 8>);
    let vu = BitCast::<u16, 8, u16, 8>(du, v); // for float16_t
    // 4x 16-bit: a single shufflelo suffices.
    let kN: usize = 8;
    if kN <= 4 {
        return BitCast::<u16, 8, u16, 8>(
            d,
            Vec128::<u16, 8> { raw: rt::x86::_mm_shufflelo_epi16::<0x1b>(vu.raw), _of: std::marker::PhantomData },
        );
    }
    let di = rt::room!(Simd<i16, 8>);
    let shuffle = Dup128VecFromValues_Simd_i16_8_0(di, 0x0706, 0x0504, 0x0302, 0x0100, 0x0F0E, 0x0D0C, 0x0B0A, 0x0908);
    BitCast::<u16, 8, i16, 8>(d, TableLookupBytes_u16_8_i16_8(v, shuffle))
}

/// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn Reverse4_Simd_u32_4_0(p1: Simd<u32, 4>, v: Vec128<u32, 4>) -> Vec128<u32, 4> { Shuffle0123(v) }

// ------------------------------ Reverse8

#[inline(always)]
pub unsafe fn Reverse8_Simd_u16_8_0(d: Simd<u16, 8>, v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    let di = rt::room!(Simd<i16, 8>);
    let shuffle = Dup128VecFromValues_Simd_i16_8_0(di, 0x0F0E, 0x0D0C, 0x0B0A, 0x0908, 0x0706, 0x0504, 0x0302, 0x0100);
    BitCast::<u16, 8, i16, 8>(d, TableLookupBytes_u16_8_i16_8(v, shuffle))
}

/// A bit for each lane of a mask. For lanes of 16 bits C++ packs them first, by an instruction that saturates. Rattle has that one only as a part of this.
#[inline(always)]
pub unsafe fn BitsFromMask_Simd_i8_16_0(d: Simd<i8, 16>, mask: Mask128<i8, 16>) -> usize {
    let size = size_of::<i8>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd::<i8, 16>::MaxLanes::<{ kPrivateLanes }>(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

#[inline(always)]
pub unsafe fn BitsFromMask_Simd_u8_16_0(d: Simd<u8, 16>, mask: Mask128<u8, 16>) -> usize {
    let size = size_of::<u8>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd::<u8, 16>::MaxLanes::<{ kPrivateLanes }>(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

/// A bit for each lane of a mask. For lanes of 16 bits C++ packs them first, by an instruction that saturates. Rattle has that one only as a part of this.
#[inline(always)]
pub unsafe fn BitsFromMask_Simd_u16_8_0(d: Simd<u16, 8>, mask: Mask128<u16, 8>) -> usize {
    let size = size_of::<u16>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd::<u16, 8>::MaxLanes::<{ Simd::<u16, 8>::kPrivateLanes }>(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

// ------------------------------ Mask testing

#[inline(always)]
pub unsafe fn AllFalse_Simd_u8_16_0(d: Simd<u8, 16>, mask: Mask128<u8, 16>) -> bool {
    // Cheaper than PTEST, which is 2 uop / 3L.
    BitsFromMask_Simd_u8_16_0(d, mask) == 0
}

#[inline(always)]
pub unsafe fn AllFalse_Simd_u16_8_0(d: Simd<u16, 8>, mask: Mask128<u16, 8>) -> bool {
    // Cheaper than PTEST, which is 2 uop / 3L.
    BitsFromMask_Simd_u16_8_0(d, mask) == 0
}

#[inline(always)]
pub unsafe fn AllTrue_Simd_i8_16_0(d: Simd<i8, 16>, mask: Mask128<i8, 16>) -> bool {
    let kAllBits: usize = 65535;
    BitsFromMask_Simd_i8_16_0(d, mask) == kAllBits
}

#[inline(always)]
pub unsafe fn AllTrue_Simd_u16_8_0(d: Simd<u16, 8>, mask: Mask128<u16, 8>) -> bool {
    let kAllBits: usize = 255;
    BitsFromMask_Simd_u16_8_0(d, mask) == kAllBits
}

#[inline(always)]
pub unsafe fn FindKnownFirstTrue_Simd_u8_16_0(d: Simd<u8, 16>, mask: Mask128<u8, 16>) -> usize {
    Num0BitsBelowLS1Bit_Nonzero32(BitsFromMask_Simd_u8_16_0(d, mask) as u32)
}

#[inline(always)]
pub unsafe fn FindKnownFirstTrue_Simd_u16_8_0(d: Simd<u16, 8>, mask: Mask128<u16, 8>) -> usize {
    Num0BitsBelowLS1Bit_Nonzero32(BitsFromMask_Simd_u16_8_0(d, mask) as u32)
}

#[inline(always)]
pub unsafe fn FindKnownLastTrue_Simd_u8_16_0(d: Simd<u8, 16>, mask: Mask128<u8, 16>) -> usize {
    31usize.wrapping_sub(Num0BitsAboveMS1Bit_Nonzero32(BitsFromMask_Simd_u8_16_0(d, mask) as u32))
}

#[inline(always)]
pub unsafe fn FindKnownLastTrue_Simd_u16_8_0(d: Simd<u16, 8>, mask: Mask128<u16, 8>) -> usize {
    31usize.wrapping_sub(Num0BitsAboveMS1Bit_Nonzero32(BitsFromMask_Simd_u16_8_0(d, mask) as u32))
}
