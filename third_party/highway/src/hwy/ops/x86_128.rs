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
    SizeTag, bit_cast_scalar, limits_max_u16, limits_max_u8, num0_bits_above_ms1_bit_nonzero32,
    num0_bits_below_ls1_bit_nonzero32, type_tag,
};
use crate::third_party::highway::src::hwy::ops::shared::{PRIVATE_LANES, Simd};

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
pub unsafe fn zero<T: Copy, const N: usize>(p1: Simd<T, N>) -> Vec128<T, N> {
    Vec128::<T, N> { raw: rt::x86::_mm_setzero_si128(), _of: std::marker::PhantomData }
}

// ------------------------------ bit_cast

#[inline(always)]
pub unsafe fn bit_cast_to_integer(v: rt::x86::__m128i) -> rt::x86::__m128i { v }

#[inline(always)]
pub unsafe fn bit_cast_to_byte<T: Copy, const N: usize>(v: Vec128<T, N>) -> Vec128<u8, 16> {
    Vec128::<u8, 16> { raw: bit_cast_to_integer(v.raw), _of: std::marker::PhantomData }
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
pub unsafe fn bit_cast_from_byte<T: Copy, const N: usize>(p1: Simd<T, N>, v: Vec128<u8, 16>) -> Vec128<T, N> {
    Vec128::<T, N> {
        raw: BitCastFromInteger128::<T>::call(&mut rt::zeroed::<BitCastFromInteger128<T>>(), v.raw),
        _of: std::marker::PhantomData,
    }
}

#[inline(always)]
pub unsafe fn bit_cast<T: Copy, const N: usize, FromT: Copy, const M: usize>(
    d: Simd<T, N>,
    v: Vec128<FromT, M>,
) -> Vec128<T, N> {
    bit_cast_from_byte::<T, N>(d, bit_cast_to_byte::<FromT, M>(v))
}

// ------------------------------ Set

#[inline(always)]
pub unsafe fn set_i8(p1: Simd<i8, 16>, t: i8) -> Vec128<i8, 16> {
    // NOLINT
    Vec128::<i8, 16> { raw: rt::x86::_mm_set1_epi8(t), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn set_u8(p1: Simd<u8, 16>, t: u8) -> Vec128<u8, 16> {
    // NOLINT
    Vec128::<u8, 16> { raw: rt::x86::_mm_set1_epi8(t as i8), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn set_i16(p1: Simd<i16, 8>, t: i16) -> Vec128<i16, 8> {
    // NOLINT
    Vec128::<i16, 8> { raw: rt::x86::_mm_set1_epi16(t), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn set_u16(p1: Simd<u16, 8>, t: u16) -> Vec128<u16, 8> {
    // NOLINT
    Vec128::<u16, 8> { raw: rt::x86::_mm_set1_epi16(t as i16), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn set_u32(p1: Simd<u32, 4>, t: u32) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_set1_epi32(t as i32), _of: std::marker::PhantomData }
}

pub trait GetLane<T>: Sized {
    unsafe fn get_lane(v: Self) -> T;
}

#[inline(always)]
pub unsafe fn get_lane(v: Vec128<u16, 8>) -> u16 {
    let du = rt::room!(Simd<u16, 8>);
    let bits = (rt::x86::_mm_cvtsi128_si32(bit_cast::<u16, 8, u16, 8>(du, v).raw) & 0xFFFF) as u16;
    bit_cast_scalar(&raw const bits)
}

impl GetLane<u16> for Vec128<u16, 8> {
    #[inline(always)]
    unsafe fn get_lane(v: Self) -> u16 { get_lane(v) }
}

#[inline(always)]
pub unsafe fn get_lane_u32(v: Vec128<u32, 4>) -> u32 { rt::x86::_mm_cvtsi128_si32(v.raw) as u32 }

impl GetLane<u32> for Vec128<u32, 4> {
    #[inline(always)]
    unsafe fn get_lane(v: Self) -> u32 { get_lane_u32(v) }
}

#[inline(always)]
pub unsafe fn dup128_vec_from_values(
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
pub unsafe fn and<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N> {
    let d = rt::room::<Simd<T, N>>(); // for float16_t
    let du = rt::room::<Simd<T, N>>();
    bit_cast::<T, N, T, N>(
        d,
        Vec128::<T, N> {
            raw: rt::x86::_mm_and_si128(bit_cast::<T, N, T, N>(du, a).raw, bit_cast::<T, N, T, N>(du, b).raw),
            _of: std::marker::PhantomData,
        },
    )
}

// ------------------------------ Or

#[inline(always)]
pub unsafe fn or<T: Copy, const N: usize, U: Copy>(a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N> {
    let d = rt::room::<Simd<T, N>>(); // for float16_t
    let du = rt::room::<Simd<U, N>>();
    bit_cast::<T, N, U, N>(
        d,
        Vec128::<U, N> {
            raw: rt::x86::_mm_or_si128(bit_cast::<U, N, T, N>(du, a).raw, bit_cast::<U, N, T, N>(du, b).raw),
            _of: std::marker::PhantomData,
        },
    )
}

// ------------------------------ Xor

#[inline(always)]
pub unsafe fn xor<T: Copy, const N: usize, U: Copy>(a: Vec128<T, N>, b: Vec128<T, N>) -> Vec128<T, N> {
    let d = rt::room::<Simd<T, N>>(); // for float16_t
    let du = rt::room::<Simd<U, N>>();
    bit_cast::<T, N, U, N>(
        d,
        Vec128::<U, N> {
            raw: rt::x86::_mm_xor_si128(bit_cast::<U, N, T, N>(du, a).raw, bit_cast::<U, N, T, N>(du, b).raw),
            _of: std::marker::PhantomData,
        },
    )
}

/// ------------------------------ Not
#[inline(always)]
pub unsafe fn not(v: Vec128<i8, 16>) -> Vec128<i8, 16> {
    let d = rt::room!(Simd<i8, 16>);
    let di = rt::room!(Simd<i8, 16>);
    xor::<i8, 16, u8>(v, bit_cast::<i8, 16, i8, 16>(d, set_i8(di, -1)))
}

// ------------------------------ Mask

/// Mask and Vec are the same (true = FF..FF).
#[inline(always)]
pub unsafe fn mask_from_vec<T: Copy, const N: usize>(v: Vec128<T, N>) -> Mask128<T, N> {
    Mask128::<T, N> { raw: v.raw, _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn vec_from_mask<T: Copy, const N: usize>(v: Mask128<T, N>) -> Vec128<T, N> {
    Vec128::<T, N> { raw: v.raw, _of: std::marker::PhantomData }
}

/// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn vec_from_mask_simd<T: Copy, const N: usize>(p1: Simd<T, N>, v: Mask128<T, N>) -> Vec128<T, N> {
    vec_from_mask::<T, N>(v)
}

// ------------------------------ Mask logical

#[inline(always)]
pub unsafe fn not_mask128(m: Mask128<i8, 16>) -> Mask128<i8, 16> {
    let d = rt::room!(Simd<i8, 16>);
    mask_from_vec::<i8, 16>(not(vec_from_mask_simd::<i8, 16>(d, m)))
}

#[inline(always)]
pub unsafe fn or_mask128<T: Copy, const N: usize>(a: Mask128<T, N>, b: Mask128<T, N>) -> Mask128<T, N> {
    let d = rt::room::<Simd<T, N>>();
    mask_from_vec::<T, N>(or::<T, N, T>(vec_from_mask_simd::<T, N>(d, a), vec_from_mask_simd::<T, N>(d, b)))
}

pub trait ShiftRight<const BITS: i32>: Sized {
    unsafe fn shift_right(v: Self) -> Self;
}

// ------------------------------ ShiftRight

#[inline(always)]
pub unsafe fn shift_right(v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    Vec128::<u16, 8> { raw: rt::x86::_mm_srli_epi16(v.raw, 8i32), _of: std::marker::PhantomData }
}

impl ShiftRight<8> for Vec128<u16, 8> {
    #[inline(always)]
    unsafe fn shift_right(v: Self) -> Self { shift_right(v) }
}

#[inline(always)]
pub unsafe fn shift_right_u32(v: Vec128<u32, 4>) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_srli_epi32(v.raw, 16i32), _of: std::marker::PhantomData }
}

impl ShiftRight<16> for Vec128<u32, 4> {
    #[inline(always)]
    unsafe fn shift_right(v: Self) -> Self { shift_right_u32(v) }
}

#[inline(always)]
pub unsafe fn load_u<T: Copy, const N: usize>(p1: Simd<T, N>, p: *const T) -> Vec128<T, N> {
    Vec128::<T, N> { raw: rt::x86::_mm_loadu_si128(p as *const rt::x86::__m128i), _of: std::marker::PhantomData }
}

#[inline(always)]
pub unsafe fn store_u(v: Vec128<i8, 16>, p2: Simd<i8, 16>, p: *mut i8) {
    rt::x86::_mm_storeu_si128(p as *mut rt::x86::__m128i, v.raw);
}

// ================================================== SWIZZLE (1)

/// ------------------------------ table_lookup_bytes
#[inline(always)]
pub unsafe fn table_lookup_bytes(bytes: Vec128<u16, 8>, from: Vec128<i16, 8>) -> Vec128<i16, 8> {
    let d = rt::room!(Simd<i16, 8>);
    let du8 = rt::room!(Simd<u8, 16>);
    let du8_bytes = rt::room!(Simd<u8, 16>);
    bit_cast::<i16, 8, u8, 16>(
        d,
        Vec128::<u8, 16> {
            raw: rt::x86::_mm_shuffle_epi8(
                bit_cast::<u8, 16, u16, 8>(du8_bytes, bytes).raw,
                bit_cast::<u8, 16, i16, 8>(du8, from).raw,
            ),
            _of: std::marker::PhantomData,
        },
    )
}

// ------------------------------ Shuffles (ShiftRight, table_lookup_bytes)

// Notation: let Vec128<int32_t> have lanes 3,2,1,0 (0 is least-significant).
// Shuffle0321 rotates one lane to the right (the previous least-significant
// lane is now most-significant). These could also be implemented via
// CombineShiftRightBytes but the shuffle_abcd notation is more convenient.

/// Swap 32-bit halves in 64-bit halves.
#[inline(always)]
pub unsafe fn shuffle2301(v: Vec128<u32, 4>) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_shuffle_epi32::<0xb1>(v.raw), _of: std::marker::PhantomData }
}

/// Reverse
#[inline(always)]
pub unsafe fn shuffle0123(v: Vec128<u32, 4>) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_shuffle_epi32::<0x1b>(v.raw), _of: std::marker::PhantomData }
}

// Comparisons fill a lane with 1-bits if the condition is true, else 0.

#[inline(always)]
pub unsafe fn rebind_mask<T: Copy, const N_FROM: usize, TFrom: Copy>(
    dto: Simd<T, N_FROM>,
    m: Mask128<TFrom, N_FROM>,
) -> Mask128<T, N_FROM> {
    let d = rt::room::<Simd<TFrom, N_FROM>>();
    mask_from_vec::<T, N_FROM>(bit_cast::<T, N_FROM, TFrom, N_FROM>(dto, vec_from_mask_simd::<TFrom, N_FROM>(d, m)))
}

pub trait Eq<T, const N: usize>: Sized {
    unsafe fn eq(a: Self, b: Self) -> Mask128<T, N>;
}

// ------------------------------ Equality

/// Unsigned
#[inline(always)]
pub unsafe fn eq(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> {
    Mask128::<u8, 16> { raw: rt::x86::_mm_cmpeq_epi8(a.raw, b.raw), _of: std::marker::PhantomData }
}

impl Eq<u8, 16> for Vec128<u8, 16> {
    #[inline(always)]
    unsafe fn eq(a: Self, b: Self) -> Mask128<u8, 16> { eq(a, b) }
}

#[inline(always)]
pub unsafe fn eq_u16(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> {
    Mask128::<u16, 8> { raw: rt::x86::_mm_cmpeq_epi16(a.raw, b.raw), _of: std::marker::PhantomData }
}

impl Eq<u16, 8> for Vec128<u16, 8> {
    #[inline(always)]
    unsafe fn eq(a: Self, b: Self) -> Mask128<u16, 8> { eq_u16(a, b) }
}

pub trait Gt_2<T, const N: usize>: Sized {
    unsafe fn gt(p1: SizeTag<256>, a: Vec128<T, N>, b: Vec128<T, N>) -> Mask128<T, N>;
}

// ------------------------------ Strict inequality

#[inline(always)]
pub unsafe fn gt(p1: SizeTag<256>, a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> {
    Mask128::<i8, 16> { raw: rt::x86::_mm_cmpgt_epi8(a.raw, b.raw), _of: std::marker::PhantomData }
}

impl Gt_2<i8, 16> for SizeTag<256> {
    #[inline(always)]
    unsafe fn gt(p1: Self, a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> { gt(p1, a, b) }
}

#[inline(always)]
pub unsafe fn gt_i16(p1: SizeTag<256>, a: Vec128<i16, 8>, b: Vec128<i16, 8>) -> Mask128<i16, 8> {
    Mask128::<i16, 8> { raw: rt::x86::_mm_cmpgt_epi16(a.raw, b.raw), _of: std::marker::PhantomData }
}

impl Gt_2<i16, 8> for SizeTag<256> {
    #[inline(always)]
    unsafe fn gt(p1: Self, a: Vec128<i16, 8>, b: Vec128<i16, 8>) -> Mask128<i16, 8> { gt_i16(p1, a, b) }
}

pub trait Gt<T, const N: usize>: Sized {
    unsafe fn gt(p1: SizeTag<0>, a: Vec128<T, N>, b: Vec128<T, N>) -> Mask128<T, N>;
}

#[inline(always)]
pub unsafe fn gt_unsigned_tag_u8(p1: SizeTag<0>, a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> {
    let du = rt::room!(Simd<u8, 16>);
    let di = rt::room!(Simd<i8, 16>);
    let msb = set_u8(du, ((limits_max_u8() as i32 >> 1) + 1) as u8);
    let sa = bit_cast::<i8, 16, u8, 16>(di, xor::<u8, 16, u8>(a, msb));
    let sb = bit_cast::<i8, 16, u8, 16>(di, xor::<u8, 16, u8>(b, msb));
    rebind_mask::<u8, 16, i8>(du, gt(rt::zeroed!(SizeTag<256>), sa, sb))
}

#[inline(always)]
pub unsafe fn gt_unsigned_tag_u16(p1: SizeTag<0>, a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> {
    let du = rt::room!(Simd<u16, 8>);
    let di = rt::room!(Simd<i16, 8>);
    let msb = set_u16(du, ((limits_max_u16() as i32 >> 1) + 1) as u16);
    let sa = bit_cast::<i16, 8, u16, 8>(di, xor::<u16, 8, u16>(a, msb));
    let sb = bit_cast::<i16, 8, u16, 8>(di, xor::<u16, 8, u16>(b, msb));
    rebind_mask::<u16, 8, i16>(du, gt_i16(rt::zeroed!(SizeTag<256>), sa, sb))
}

impl Gt<u8, 16> for SizeTag<0> {
    #[inline(always)]
    unsafe fn gt(p1: Self, a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Mask128<u8, 16> { gt_unsigned_tag_u8(p1, a, b) }
}

impl Gt<u16, 8> for SizeTag<0> {
    #[inline(always)]
    unsafe fn gt(p1: Self, a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Mask128<u16, 8> { gt_unsigned_tag_u16(p1, a, b) }
}

#[inline(always)]
pub unsafe fn gt_vec128_2<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Mask128<T, N>
where
    SizeTag<256>: Gt_2<T, N>,
{
    <SizeTag<256> as Gt_2<T, N>>::gt(type_tag::<256>(), a, b)
}

#[inline(always)]
pub unsafe fn gt_vec128<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Mask128<T, N>
where
    SizeTag<0>: Gt<T, N>,
{
    <SizeTag<0> as Gt<T, N>>::gt(type_tag::<0>(), a, b)
}

// ------------------------------ Weak inequality

#[inline(always)]
pub unsafe fn ge(tag: SizeTag<256>, a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> {
    not_mask128(gt(tag, b, a))
}

#[inline(always)]
pub unsafe fn ge_i8(a: Vec128<i8, 16>, b: Vec128<i8, 16>) -> Mask128<i8, 16> { ge(type_tag::<256>(), a, b) }

// ------------------------------ Reversed comparisons

#[inline(always)]
pub unsafe fn lt<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Mask128<T, N>
where
    SizeTag<256>: Gt_2<T, N>,
{
    gt_vec128_2::<T, N>(b, a)
}

#[inline(always)]
pub unsafe fn lt_2<T: Copy, const N: usize>(a: Vec128<T, N>, b: Vec128<T, N>) -> Mask128<T, N>
where
    SizeTag<0>: Gt<T, N>,
{
    gt_vec128::<T, N>(b, a)
}

// ------------------------------ Iota (Load)

#[inline(always)]
pub unsafe fn iota0(p1: Simd<i8, 16>) -> Vec128<i8, 16> {
    Vec128::<i8, 16> {
        raw: rt::x86::_mm_set_epi8(
            15i8, 14i8, 13i8, 12i8, 11i8, 10i8, 9i8, 8i8, 7i8, 6i8, 5i8, 4i8, 3i8, 2i8, 1i8, 0i8,
        ),
        _of: std::marker::PhantomData,
    }
}

#[inline(always)]
pub unsafe fn iota0_i16(p1: Simd<i16, 8>) -> Vec128<i16, 8> {
    Vec128::<i16, 8> {
        raw: rt::x86::_mm_set_epi16(7i16, 6i16, 5i16, 4i16, 3i16, 2i16, 1i16, 0i16),
        _of: std::marker::PhantomData,
    }
}

// ------------------------------ first_n (Iota, Lt)

#[inline(always)]
pub unsafe fn first_n_u8(d: Simd<u8, 16>, mut num: usize) -> Mask128<u8, 16> {
    let n: usize = 16;
    // For AVX3, this ensures `num` <= 255 as required by bzhi, which only looks
    // at the lower 8 bits; for AVX2 and below, this ensures `num` fits in TI.
    num = if num < n { num } else { n };
    let di = rt::room!(Simd<i8, 16>); // Signed comparisons are cheaper.
    rebind_mask::<u8, 16, i8>(d, lt::<i8, 16>(iota0(di), set_i8(di, num as i8)))
}

#[inline(always)]
pub unsafe fn first_n_u16(d: Simd<u16, 8>, mut num: usize) -> Mask128<u16, 8> {
    let n: usize = 8;
    // For AVX3, this ensures `num` <= 255 as required by bzhi, which only looks
    // at the lower 8 bits; for AVX2 and below, this ensures `num` fits in TI.
    num = if num < n { num } else { n };
    let di = rt::room!(Simd<i16, 8>); // Signed comparisons are cheaper.
    rebind_mask::<u16, 8, i16>(d, lt::<i16, 8>(iota0_i16(di), set_i16(di, num as i16)))
}

pub trait Add: Sized {
    unsafe fn add(a: Self, b: Self) -> Self;
}

#[inline(always)]
pub unsafe fn add(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Vec128<u16, 8> {
    Vec128::<u16, 8> { raw: rt::x86::_mm_add_epi16(a.raw, b.raw), _of: std::marker::PhantomData }
}

impl Add for Vec128<u16, 8> {
    #[inline(always)]
    unsafe fn add(a: Self, b: Self) -> Self { add(a, b) }
}

#[inline(always)]
pub unsafe fn add_u32(a: Vec128<u32, 4>, b: Vec128<u32, 4>) -> Vec128<u32, 4> {
    Vec128::<u32, 4> { raw: rt::x86::_mm_add_epi32(a.raw, b.raw), _of: std::marker::PhantomData }
}

impl Add for Vec128<u32, 4> {
    #[inline(always)]
    unsafe fn add(a: Self, b: Self) -> Self { add_u32(a, b) }
}

pub trait Sub: Sized {
    unsafe fn sub(a: Self, b: Self) -> Self;
}

// ------------------------------ Subtraction

/// Unsigned
#[inline(always)]
pub unsafe fn sub(a: Vec128<u8, 16>, b: Vec128<u8, 16>) -> Vec128<u8, 16> {
    Vec128::<u8, 16> { raw: rt::x86::_mm_sub_epi8(a.raw, b.raw), _of: std::marker::PhantomData }
}

impl Sub for Vec128<u8, 16> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> Self { sub(a, b) }
}

#[inline(always)]
pub unsafe fn sub_u16(a: Vec128<u16, 8>, b: Vec128<u16, 8>) -> Vec128<u16, 8> {
    Vec128::<u16, 8> { raw: rt::x86::_mm_sub_epi16(a.raw, b.raw), _of: std::marker::PhantomData }
}

impl Sub for Vec128<u16, 8> {
    #[inline(always)]
    unsafe fn sub(a: Self, b: Self) -> Self { sub_u16(a, b) }
}

/// Generic for all vector lengths (128-bit sufficient if SSE2).
#[inline(always)]
pub unsafe fn reverse2(d: Simd<u16, 8>, v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    let di = rt::room!(Simd<i16, 8>);
    let shuffle = dup128_vec_from_values(di, 0x0302, 0x0100, 0x0706, 0x0504, 0x0B0A, 0x0908, 0x0F0E, 0x0D0C);
    bit_cast::<u16, 8, i16, 8>(d, table_lookup_bytes(v, shuffle))
}

/// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn reverse2_u32(p1: Simd<u32, 4>, v: Vec128<u32, 4>) -> Vec128<u32, 4> { shuffle2301(v) }

// ------------------------------ Reverse4

#[inline(always)]
pub unsafe fn reverse4(d: Simd<u16, 8>, v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    let du = rt::room!(Simd<u16, 8>);
    let vu = bit_cast::<u16, 8, u16, 8>(du, v); // for float16_t
    // 4x 16-bit: a single shufflelo suffices.
    let n: usize = 8;
    if n <= 4 {
        return bit_cast::<u16, 8, u16, 8>(
            d,
            Vec128::<u16, 8> { raw: rt::x86::_mm_shufflelo_epi16::<0x1b>(vu.raw), _of: std::marker::PhantomData },
        );
    }
    let di = rt::room!(Simd<i16, 8>);
    let shuffle = dup128_vec_from_values(di, 0x0706, 0x0504, 0x0302, 0x0100, 0x0F0E, 0x0D0C, 0x0B0A, 0x0908);
    bit_cast::<u16, 8, i16, 8>(d, table_lookup_bytes(v, shuffle))
}

/// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn reverse4_u32(p1: Simd<u32, 4>, v: Vec128<u32, 4>) -> Vec128<u32, 4> { shuffle0123(v) }

// ------------------------------ Reverse8

#[inline(always)]
pub unsafe fn reverse8(d: Simd<u16, 8>, v: Vec128<u16, 8>) -> Vec128<u16, 8> {
    let di = rt::room!(Simd<i16, 8>);
    let shuffle = dup128_vec_from_values(di, 0x0F0E, 0x0D0C, 0x0B0A, 0x0908, 0x0706, 0x0504, 0x0302, 0x0100);
    bit_cast::<u16, 8, i16, 8>(d, table_lookup_bytes(v, shuffle))
}

pub trait BitsFromMask<T, const N: usize>: Sized {
    unsafe fn bits_from_mask(d: Self, mask: Mask128<T, N>) -> usize;
}

/// A bit for each lane of a mask. For lanes of 16 bits C++ packs them first, by an instruction that saturates. Rattle has that one only as a part of this.
#[inline(always)]
pub unsafe fn bits_from_mask_i8(d: Simd<i8, 16>, mask: Mask128<i8, 16>) -> usize {
    let size = size_of::<i8>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd::<i8, 16>::max_lanes::<{ PRIVATE_LANES }>(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

#[inline(always)]
pub unsafe fn bits_from_mask_u8(d: Simd<u8, 16>, mask: Mask128<u8, 16>) -> usize {
    let size = size_of::<u8>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd::<u8, 16>::max_lanes::<{ PRIVATE_LANES }>(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

impl BitsFromMask<i8, 16> for Simd<i8, 16> {
    #[inline(always)]
    unsafe fn bits_from_mask(d: Self, mask: Mask128<i8, 16>) -> usize { bits_from_mask_i8(d, mask) }
}

impl BitsFromMask<u8, 16> for Simd<u8, 16> {
    #[inline(always)]
    unsafe fn bits_from_mask(d: Self, mask: Mask128<u8, 16>) -> usize { bits_from_mask_u8(d, mask) }
}

/// A bit for each lane of a mask. For lanes of 16 bits C++ packs them first, by an instruction that saturates. Rattle has that one only as a part of this.
#[inline(always)]
pub unsafe fn bits_from_mask_u16(d: Simd<u16, 8>, mask: Mask128<u16, 8>) -> usize {
    let size = size_of::<u16>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd::<u16, 8>::max_lanes::<{ Simd::<u16, 8>::PRIVATE_LANES }>(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

impl BitsFromMask<u16, 8> for Simd<u16, 8> {
    #[inline(always)]
    unsafe fn bits_from_mask(d: Self, mask: Mask128<u16, 8>) -> usize { bits_from_mask_u16(d, mask) }
}

// ------------------------------ Mask testing

#[inline(always)]
pub unsafe fn all_false<T: Copy, const N: usize>(d: Simd<T, N>, mask: Mask128<T, N>) -> bool
where
    Simd<T, N>: BitsFromMask<T, N>,
{
    // Cheaper than PTEST, which is 2 uop / 3L.
    <Simd<T, N> as BitsFromMask<T, N>>::bits_from_mask(d, mask) == 0
}

#[inline(always)]
pub unsafe fn all_true<T: Copy, const N: usize, const M: usize>(d: Simd<T, N>, mask: Mask128<T, N>) -> bool
where
    Simd<T, N>: BitsFromMask<T, N>,
{
    let all_bits: usize = M;
    <Simd<T, N> as BitsFromMask<T, N>>::bits_from_mask(d, mask) == all_bits
}

#[inline(always)]
pub unsafe fn find_known_first_true<T: Copy, const N: usize>(d: Simd<T, N>, mask: Mask128<T, N>) -> usize
where
    Simd<T, N>: BitsFromMask<T, N>,
{
    num0_bits_below_ls1_bit_nonzero32(<Simd<T, N> as BitsFromMask<T, N>>::bits_from_mask(d, mask) as u32)
}

#[inline(always)]
pub unsafe fn find_known_last_true<T: Copy, const N: usize>(d: Simd<T, N>, mask: Mask128<T, N>) -> usize
where
    Simd<T, N>: BitsFromMask<T, N>,
{
    31usize.wrapping_sub(num0_bits_above_ms1_bit_nonzero32(
        <Simd<T, N> as BitsFromMask<T, N>>::bits_from_mask(d, mask) as u32
    ))
}
