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
    SignedTag, TypeTag_i16_Relations_i16, TypeTag_i8_Relations_i8, TypeTag_u16_Relations_u16, TypeTag_u8_Relations_u8,
    UnsignedTag,
};
use crate::third_party::highway::src::hwy::ops::shared::{
    Simd_i16_8_0, Simd_i8_16_0, Simd_u16_8_0, Simd_u32_4_0, Simd_u8_16_0,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vec128_i16_8 {
    pub raw: rt::x86::__m128i,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vec128_i8_16 {
    pub raw: rt::x86::__m128i,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vec128_u8_16 {
    pub raw: rt::x86::__m128i,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vec128_u32_4 {
    pub raw: rt::x86::__m128i,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vec128_u16_8 {
    pub raw: rt::x86::__m128i,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mask128_i16_8 {
    pub raw: rt::x86::__m128i,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mask128_i8_16 {
    pub raw: rt::x86::__m128i,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mask128_u8_16 {
    pub raw: rt::x86::__m128i,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mask128_u16_8 {
    pub raw: rt::x86::__m128i,
}

// Use HWY_MAX_LANES_D here because VFromD is defined in terms of Zero.
#[inline(always)]
pub unsafe fn Zero_Simd_i8_16_0(p1: Simd_i8_16_0) -> Vec128_i8_16 { Vec128_i8_16 { raw: rt::x86::_mm_setzero_si128() } }

#[inline(always)]
pub unsafe fn Zero_Simd_u8_16_0(p1: Simd_u8_16_0) -> Vec128_u8_16 { Vec128_u8_16 { raw: rt::x86::_mm_setzero_si128() } }

#[inline(always)]
pub unsafe fn Zero_Simd_u16_8_0(p1: Simd_u16_8_0) -> Vec128_u16_8 { Vec128_u16_8 { raw: rt::x86::_mm_setzero_si128() } }

#[inline(always)]
pub unsafe fn BitCastToInteger(v: rt::x86::__m128i) -> rt::x86::__m128i { v }

#[inline(always)]
pub unsafe fn BitCastToByte_i16_8(v: Vec128_i16_8) -> Vec128_u8_16 { Vec128_u8_16 { raw: BitCastToInteger(v.raw) } }

#[inline(always)]
pub unsafe fn BitCastToByte_i8_16(v: Vec128_i8_16) -> Vec128_u8_16 { Vec128_u8_16 { raw: BitCastToInteger(v.raw) } }

#[inline(always)]
pub unsafe fn BitCastToByte_u8_16(v: Vec128_u8_16) -> Vec128_u8_16 { Vec128_u8_16 { raw: BitCastToInteger(v.raw) } }

#[inline(always)]
pub unsafe fn BitCastToByte_u32_4(v: Vec128_u32_4) -> Vec128_u8_16 { Vec128_u8_16 { raw: BitCastToInteger(v.raw) } }

#[inline(always)]
pub unsafe fn BitCastToByte_u16_8(v: Vec128_u16_8) -> Vec128_u8_16 { Vec128_u8_16 { raw: BitCastToInteger(v.raw) } }

// Cannot rely on function overloading because return types differ.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitCastFromInteger128_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitCastFromInteger128_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitCastFromInteger128_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitCastFromInteger128_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitCastFromInteger128_u16 {
    pub _empty: u8,
}

impl BitCastFromInteger128_i16 {
    #[inline(always)]
    pub unsafe fn call(this: *mut Self, v: rt::x86::__m128i) -> rt::x86::__m128i { v }
}

impl BitCastFromInteger128_i8 {
    #[inline(always)]
    pub unsafe fn call(this: *mut Self, v: rt::x86::__m128i) -> rt::x86::__m128i { v }
}

impl BitCastFromInteger128_u8 {
    #[inline(always)]
    pub unsafe fn call(this: *mut Self, v: rt::x86::__m128i) -> rt::x86::__m128i { v }
}

impl BitCastFromInteger128_u32 {
    #[inline(always)]
    pub unsafe fn call(this: *mut Self, v: rt::x86::__m128i) -> rt::x86::__m128i { v }
}

impl BitCastFromInteger128_u16 {
    #[inline(always)]
    pub unsafe fn call(this: *mut Self, v: rt::x86::__m128i) -> rt::x86::__m128i { v }
}

#[inline(always)]
pub unsafe fn BitCastFromByte_Simd_i16_8_0(p1: Simd_i16_8_0, v: Vec128_u8_16) -> Vec128_i16_8 {
    Vec128_i16_8 { raw: BitCastFromInteger128_i16::call(&mut rt::zeroed!(BitCastFromInteger128_i16), v.raw) }
}

#[inline(always)]
pub unsafe fn BitCastFromByte_Simd_i8_16_0(p1: Simd_i8_16_0, v: Vec128_u8_16) -> Vec128_i8_16 {
    Vec128_i8_16 { raw: BitCastFromInteger128_i8::call(&mut rt::zeroed!(BitCastFromInteger128_i8), v.raw) }
}

#[inline(always)]
pub unsafe fn BitCastFromByte_Simd_u8_16_0(p1: Simd_u8_16_0, v: Vec128_u8_16) -> Vec128_u8_16 {
    Vec128_u8_16 { raw: BitCastFromInteger128_u8::call(&mut rt::zeroed!(BitCastFromInteger128_u8), v.raw) }
}

#[inline(always)]
pub unsafe fn BitCastFromByte_Simd_u32_4_0(p1: Simd_u32_4_0, v: Vec128_u8_16) -> Vec128_u32_4 {
    Vec128_u32_4 { raw: BitCastFromInteger128_u32::call(&mut rt::zeroed!(BitCastFromInteger128_u32), v.raw) }
}

#[inline(always)]
pub unsafe fn BitCastFromByte_Simd_u16_8_0(p1: Simd_u16_8_0, v: Vec128_u8_16) -> Vec128_u16_8 {
    Vec128_u16_8 { raw: BitCastFromInteger128_u16::call(&mut rt::zeroed!(BitCastFromInteger128_u16), v.raw) }
}

#[inline(always)]
pub unsafe fn BitCast_Simd_i16_8_0_u8(d: Simd_i16_8_0, v: Vec128_u8_16) -> Vec128_i16_8 {
    BitCastFromByte_Simd_i16_8_0(d, BitCastToByte_u8_16(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_i16_8_0_u16(d: Simd_i16_8_0, v: Vec128_u16_8) -> Vec128_i16_8 {
    BitCastFromByte_Simd_i16_8_0(d, BitCastToByte_u16_8(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_i8_16_0_i8(d: Simd_i8_16_0, v: Vec128_i8_16) -> Vec128_i8_16 {
    BitCastFromByte_Simd_i8_16_0(d, BitCastToByte_i8_16(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_i8_16_0_u8(d: Simd_i8_16_0, v: Vec128_u8_16) -> Vec128_i8_16 {
    BitCastFromByte_Simd_i8_16_0(d, BitCastToByte_u8_16(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u8_16_0_i16(d: Simd_u8_16_0, v: Vec128_i16_8) -> Vec128_u8_16 {
    BitCastFromByte_Simd_u8_16_0(d, BitCastToByte_i16_8(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u8_16_0_i8(d: Simd_u8_16_0, v: Vec128_i8_16) -> Vec128_u8_16 {
    BitCastFromByte_Simd_u8_16_0(d, BitCastToByte_i8_16(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u8_16_0_u8(d: Simd_u8_16_0, v: Vec128_u8_16) -> Vec128_u8_16 {
    BitCastFromByte_Simd_u8_16_0(d, BitCastToByte_u8_16(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u8_16_0_u16(d: Simd_u8_16_0, v: Vec128_u16_8) -> Vec128_u8_16 {
    BitCastFromByte_Simd_u8_16_0(d, BitCastToByte_u16_8(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u32_4_0_u32(d: Simd_u32_4_0, v: Vec128_u32_4) -> Vec128_u32_4 {
    BitCastFromByte_Simd_u32_4_0(d, BitCastToByte_u32_4(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u32_4_0_u16(d: Simd_u32_4_0, v: Vec128_u16_8) -> Vec128_u32_4 {
    BitCastFromByte_Simd_u32_4_0(d, BitCastToByte_u16_8(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u16_8_0_i16(d: Simd_u16_8_0, v: Vec128_i16_8) -> Vec128_u16_8 {
    BitCastFromByte_Simd_u16_8_0(d, BitCastToByte_i16_8(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u16_8_0_u8(d: Simd_u16_8_0, v: Vec128_u8_16) -> Vec128_u16_8 {
    BitCastFromByte_Simd_u16_8_0(d, BitCastToByte_u8_16(v))
}

#[inline(always)]
pub unsafe fn BitCast_Simd_u16_8_0_u16(d: Simd_u16_8_0, v: Vec128_u16_8) -> Vec128_u16_8 {
    BitCastFromByte_Simd_u16_8_0(d, BitCastToByte_u16_8(v))
}

#[inline(always)]
pub unsafe fn Set_Simd_i8_16_0(p1: Simd_i8_16_0, t: i8) -> Vec128_i8_16 {
    Vec128_i8_16 { raw: rt::x86::_mm_set1_epi8(t) }
}

#[inline(always)]
pub unsafe fn Set_Simd_u8_16_0(p1: Simd_u8_16_0, t: u8) -> Vec128_u8_16 {
    Vec128_u8_16 { raw: rt::x86::_mm_set1_epi8(t as i8) }
}

#[inline(always)]
pub unsafe fn Set_Simd_i16_8_0(p1: Simd_i16_8_0, t: i16) -> Vec128_i16_8 {
    Vec128_i16_8 { raw: rt::x86::_mm_set1_epi16(t) }
}

#[inline(always)]
pub unsafe fn Set_Simd_u16_8_0(p1: Simd_u16_8_0, t: u16) -> Vec128_u16_8 {
    Vec128_u16_8 { raw: rt::x86::_mm_set1_epi16(t as i16) }
}

#[inline(always)]
pub unsafe fn Set_Simd_u32_4_0(p1: Simd_u32_4_0, t: u32) -> Vec128_u32_4 {
    Vec128_u32_4 { raw: rt::x86::_mm_set1_epi32(t as i32) }
}

#[inline(always)]
pub unsafe fn GetLane_u16_8(v: Vec128_u16_8) -> u16 {
    let du = rt::room!(Simd_u16_8_0);
    let bits = (rt::x86::_mm_cvtsi128_si32(BitCast_Simd_u16_8_0_u16(du, v).raw) & 0xFFFF) as u16;
    BitCastScalar_u16_u16(&raw const bits)
}

#[inline(always)]
pub unsafe fn GetLane_u32_4(v: Vec128_u32_4) -> u32 { rt::x86::_mm_cvtsi128_si32(v.raw) as u32 }

#[inline(always)]
pub unsafe fn Dup128VecFromValues_Simd_i16_8_0(
    p1: Simd_i16_8_0,
    t0: i16,
    t1: i16,
    t2: i16,
    t3: i16,
    t4: i16,
    t5: i16,
    t6: i16,
    t7: i16,
) -> Vec128_i16_8 {
    Vec128_i16_8 { raw: rt::x86::_mm_setr_epi16(t0, t1, t2, t3, t4, t5, t6, t7) }
}

#[inline(always)]
pub unsafe fn And_u32_4(a: Vec128_u32_4, b: Vec128_u32_4) -> Vec128_u32_4 {
    let d = rt::room!(Simd_u32_4_0);
    let du = rt::room!(Simd_u32_4_0);
    BitCast_Simd_u32_4_0_u32(
        d,
        Vec128_u32_4 {
            raw: rt::x86::_mm_and_si128(BitCast_Simd_u32_4_0_u32(du, a).raw, BitCast_Simd_u32_4_0_u32(du, b).raw),
        },
    )
}

#[inline(always)]
pub unsafe fn And_u16_8(a: Vec128_u16_8, b: Vec128_u16_8) -> Vec128_u16_8 {
    let d = rt::room!(Simd_u16_8_0);
    let du = rt::room!(Simd_u16_8_0);
    BitCast_Simd_u16_8_0_u16(
        d,
        Vec128_u16_8 {
            raw: rt::x86::_mm_and_si128(BitCast_Simd_u16_8_0_u16(du, a).raw, BitCast_Simd_u16_8_0_u16(du, b).raw),
        },
    )
}

#[inline(always)]
pub unsafe fn Or_i8_16(a: Vec128_i8_16, b: Vec128_i8_16) -> Vec128_i8_16 {
    let d = rt::room!(Simd_i8_16_0);
    let du = rt::room!(Simd_u8_16_0);
    BitCast_Simd_i8_16_0_u8(
        d,
        Vec128_u8_16 {
            raw: rt::x86::_mm_or_si128(BitCast_Simd_u8_16_0_i8(du, a).raw, BitCast_Simd_u8_16_0_i8(du, b).raw),
        },
    )
}

#[inline(always)]
pub unsafe fn Or_u8_16(a: Vec128_u8_16, b: Vec128_u8_16) -> Vec128_u8_16 {
    let d = rt::room!(Simd_u8_16_0);
    let du = rt::room!(Simd_u8_16_0);
    BitCast_Simd_u8_16_0_u8(
        d,
        Vec128_u8_16 {
            raw: rt::x86::_mm_or_si128(BitCast_Simd_u8_16_0_u8(du, a).raw, BitCast_Simd_u8_16_0_u8(du, b).raw),
        },
    )
}

#[inline(always)]
pub unsafe fn Or_u16_8(a: Vec128_u16_8, b: Vec128_u16_8) -> Vec128_u16_8 {
    let d = rt::room!(Simd_u16_8_0);
    let du = rt::room!(Simd_u16_8_0);
    BitCast_Simd_u16_8_0_u16(
        d,
        Vec128_u16_8 {
            raw: rt::x86::_mm_or_si128(BitCast_Simd_u16_8_0_u16(du, a).raw, BitCast_Simd_u16_8_0_u16(du, b).raw),
        },
    )
}

#[inline(always)]
pub unsafe fn Xor_i8_16(a: Vec128_i8_16, b: Vec128_i8_16) -> Vec128_i8_16 {
    let d = rt::room!(Simd_i8_16_0);
    let du = rt::room!(Simd_u8_16_0);
    BitCast_Simd_i8_16_0_u8(
        d,
        Vec128_u8_16 {
            raw: rt::x86::_mm_xor_si128(BitCast_Simd_u8_16_0_i8(du, a).raw, BitCast_Simd_u8_16_0_i8(du, b).raw),
        },
    )
}

#[inline(always)]
pub unsafe fn Xor_u8_16(a: Vec128_u8_16, b: Vec128_u8_16) -> Vec128_u8_16 {
    let d = rt::room!(Simd_u8_16_0);
    let du = rt::room!(Simd_u8_16_0);
    BitCast_Simd_u8_16_0_u8(
        d,
        Vec128_u8_16 {
            raw: rt::x86::_mm_xor_si128(BitCast_Simd_u8_16_0_u8(du, a).raw, BitCast_Simd_u8_16_0_u8(du, b).raw),
        },
    )
}

#[inline(always)]
pub unsafe fn Xor_u16_8(a: Vec128_u16_8, b: Vec128_u16_8) -> Vec128_u16_8 {
    let d = rt::room!(Simd_u16_8_0);
    let du = rt::room!(Simd_u16_8_0);
    BitCast_Simd_u16_8_0_u16(
        d,
        Vec128_u16_8 {
            raw: rt::x86::_mm_xor_si128(BitCast_Simd_u16_8_0_u16(du, a).raw, BitCast_Simd_u16_8_0_u16(du, b).raw),
        },
    )
}

// ------------------------------ Not
#[inline(always)]
pub unsafe fn Not_Vec128_i8_16(v: Vec128_i8_16) -> Vec128_i8_16 {
    let d = rt::room!(Simd_i8_16_0);
    let di = rt::room!(Simd_i8_16_0);
    Xor_i8_16(v, BitCast_Simd_i8_16_0_i8(d, Set_Simd_i8_16_0(di, -1)))
}

// Mask and Vec are the same (true = FF..FF).
#[inline(always)]
pub unsafe fn MaskFromVec_i8_16(v: Vec128_i8_16) -> Mask128_i8_16 { Mask128_i8_16 { raw: v.raw } }

#[inline(always)]
pub unsafe fn MaskFromVec_u8_16(v: Vec128_u8_16) -> Mask128_u8_16 { Mask128_u8_16 { raw: v.raw } }

#[inline(always)]
pub unsafe fn MaskFromVec_u16_8(v: Vec128_u16_8) -> Mask128_u16_8 { Mask128_u16_8 { raw: v.raw } }

#[inline(always)]
pub unsafe fn VecFromMask_i16_8(v: Mask128_i16_8) -> Vec128_i16_8 { Vec128_i16_8 { raw: v.raw } }

#[inline(always)]
pub unsafe fn VecFromMask_i8_16(v: Mask128_i8_16) -> Vec128_i8_16 { Vec128_i8_16 { raw: v.raw } }

#[inline(always)]
pub unsafe fn VecFromMask_u8_16(v: Mask128_u8_16) -> Vec128_u8_16 { Vec128_u8_16 { raw: v.raw } }

#[inline(always)]
pub unsafe fn VecFromMask_u16_8(v: Mask128_u16_8) -> Vec128_u16_8 { Vec128_u16_8 { raw: v.raw } }

// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn VecFromMask_Simd_i16_8_0(p1: Simd_i16_8_0, v: Mask128_i16_8) -> Vec128_i16_8 { VecFromMask_i16_8(v) }

#[inline(always)]
pub unsafe fn VecFromMask_Simd_i8_16_0(p1: Simd_i8_16_0, v: Mask128_i8_16) -> Vec128_i8_16 { VecFromMask_i8_16(v) }

#[inline(always)]
pub unsafe fn VecFromMask_Simd_u8_16_0(p1: Simd_u8_16_0, v: Mask128_u8_16) -> Vec128_u8_16 { VecFromMask_u8_16(v) }

#[inline(always)]
pub unsafe fn VecFromMask_Simd_u16_8_0(p1: Simd_u16_8_0, v: Mask128_u16_8) -> Vec128_u16_8 { VecFromMask_u16_8(v) }

#[inline(always)]
pub unsafe fn Not_i8_16(m: Mask128_i8_16) -> Mask128_i8_16 {
    let d = rt::room!(Simd_i8_16_0);
    MaskFromVec_i8_16(Not_Vec128_i8_16(VecFromMask_Simd_i8_16_0(d, m)))
}

#[inline(always)]
pub unsafe fn Or_u8_16_Mask128_u8_16(a: Mask128_u8_16, b: Mask128_u8_16) -> Mask128_u8_16 {
    let d = rt::room!(Simd_u8_16_0);
    MaskFromVec_u8_16(Or_u8_16(VecFromMask_Simd_u8_16_0(d, a), VecFromMask_Simd_u8_16_0(d, b)))
}

#[inline(always)]
pub unsafe fn Or_u16_8_Mask128_u16_8(a: Mask128_u16_8, b: Mask128_u16_8) -> Mask128_u16_8 {
    let d = rt::room!(Simd_u16_8_0);
    MaskFromVec_u16_8(Or_u16_8(VecFromMask_Simd_u16_8_0(d, a), VecFromMask_Simd_u16_8_0(d, b)))
}

#[inline(always)]
pub unsafe fn ShiftRight_8_8(v: Vec128_u16_8) -> Vec128_u16_8 {
    Vec128_u16_8 { raw: rt::x86::_mm_srli_epi16(v.raw, 8i32) }
}

#[inline(always)]
pub unsafe fn ShiftRight_16_4(v: Vec128_u32_4) -> Vec128_u32_4 {
    Vec128_u32_4 { raw: rt::x86::_mm_srli_epi32(v.raw, 16i32) }
}

#[inline(always)]
pub unsafe fn LoadU_Simd_i8_16_0(p1: Simd_i8_16_0, p: *const i8) -> Vec128_i8_16 {
    Vec128_i8_16 { raw: rt::x86::_mm_loadu_si128(p as *const rt::x86::__m128i) }
}

#[inline(always)]
pub unsafe fn LoadU_Simd_u8_16_0(p1: Simd_u8_16_0, p: *const u8) -> Vec128_u8_16 {
    Vec128_u8_16 { raw: rt::x86::_mm_loadu_si128(p as *const rt::x86::__m128i) }
}

#[inline(always)]
pub unsafe fn LoadU_Simd_u16_8_0(p1: Simd_u16_8_0, p: *const u16) -> Vec128_u16_8 {
    Vec128_u16_8 { raw: rt::x86::_mm_loadu_si128(p as *const rt::x86::__m128i) }
}

#[inline(always)]
pub unsafe fn StoreU_Simd_i8_16_0(v: Vec128_i8_16, p2: Simd_i8_16_0, p: *mut i8) {
    rt::x86::_mm_storeu_si128(p as *mut rt::x86::__m128i, v.raw);
}

// ------------------------------ TableLookupBytes
#[inline(always)]
pub unsafe fn TableLookupBytes_u16_8_i16_8(bytes: Vec128_u16_8, from: Vec128_i16_8) -> Vec128_i16_8 {
    let d = rt::room!(Simd_i16_8_0);
    let du8 = rt::room!(Simd_u8_16_0);
    let du8_bytes = rt::room!(Simd_u8_16_0);
    BitCast_Simd_i16_8_0_u8(
        d,
        Vec128_u8_16 {
            raw: rt::x86::_mm_shuffle_epi8(
                BitCast_Simd_u8_16_0_u16(du8_bytes, bytes).raw,
                BitCast_Simd_u8_16_0_i16(du8, from).raw,
            ),
        },
    )
}

// Swap 32-bit halves in 64-bit halves.
#[inline(always)]
pub unsafe fn Shuffle2301_u32_4(v: Vec128_u32_4) -> Vec128_u32_4 {
    Vec128_u32_4 { raw: rt::x86::_mm_shuffle_epi32::<0xb1>(v.raw) }
}

#[inline(always)]
pub unsafe fn Shuffle0123(v: Vec128_u32_4) -> Vec128_u32_4 {
    Vec128_u32_4 { raw: rt::x86::_mm_shuffle_epi32::<0x1b>(v.raw) }
}

#[inline(always)]
pub unsafe fn RebindMask_Simd_u8_16_0_i8_16(dto: Simd_u8_16_0, m: Mask128_i8_16) -> Mask128_u8_16 {
    let d = rt::room!(Simd_i8_16_0);
    MaskFromVec_u8_16(BitCast_Simd_u8_16_0_i8(dto, VecFromMask_Simd_i8_16_0(d, m)))
}

#[inline(always)]
pub unsafe fn RebindMask_Simd_u16_8_0_i16_8(dto: Simd_u16_8_0, m: Mask128_i16_8) -> Mask128_u16_8 {
    let d = rt::room!(Simd_i16_8_0);
    MaskFromVec_u16_8(BitCast_Simd_u16_8_0_i16(dto, VecFromMask_Simd_i16_8_0(d, m)))
}

// Unsigned
#[inline(always)]
pub unsafe fn op_eq_16(a: Vec128_u8_16, b: Vec128_u8_16) -> Mask128_u8_16 {
    Mask128_u8_16 { raw: rt::x86::_mm_cmpeq_epi8(a.raw, b.raw) }
}

#[inline(always)]
pub unsafe fn op_eq_8(a: Vec128_u16_8, b: Vec128_u16_8) -> Mask128_u16_8 {
    Mask128_u16_8 { raw: rt::x86::_mm_cmpeq_epi16(a.raw, b.raw) }
}

#[inline(always)]
pub unsafe fn Gt_16(p1: SignedTag, a: Vec128_i8_16, b: Vec128_i8_16) -> Mask128_i8_16 {
    Mask128_i8_16 { raw: rt::x86::_mm_cmpgt_epi8(a.raw, b.raw) }
}

#[inline(always)]
pub unsafe fn Gt_8(p1: SignedTag, a: Vec128_i16_8, b: Vec128_i16_8) -> Mask128_i16_8 {
    Mask128_i16_8 { raw: rt::x86::_mm_cmpgt_epi16(a.raw, b.raw) }
}

#[inline(always)]
pub unsafe fn Gt_u8_16(p1: UnsignedTag, a: Vec128_u8_16, b: Vec128_u8_16) -> Mask128_u8_16 {
    let du = rt::room!(Simd_u8_16_0);
    let di = rt::room!(Simd_i8_16_0);
    let msb = Set_Simd_u8_16_0(du, (LimitsMax_u8() as i32 >> 1).wrapping_add(1) as u8);
    let sa = BitCast_Simd_i8_16_0_u8(di, Xor_u8_16(a, msb));
    let sb = BitCast_Simd_i8_16_0_u8(di, Xor_u8_16(b, msb));
    RebindMask_Simd_u8_16_0_i8_16(du, Gt_16(rt::zeroed!(SignedTag), sa, sb))
}

#[inline(always)]
pub unsafe fn Gt_u16_8(p1: UnsignedTag, a: Vec128_u16_8, b: Vec128_u16_8) -> Mask128_u16_8 {
    let du = rt::room!(Simd_u16_8_0);
    let di = rt::room!(Simd_i16_8_0);
    let msb = Set_Simd_u16_8_0(du, (LimitsMax_u16() as i32 >> 1).wrapping_add(1) as u16);
    let sa = BitCast_Simd_i16_8_0_u16(di, Xor_u16_8(a, msb));
    let sb = BitCast_Simd_i16_8_0_u16(di, Xor_u16_8(b, msb));
    RebindMask_Simd_u16_8_0_i16_8(du, Gt_8(rt::zeroed!(SignedTag), sa, sb))
}

#[inline(always)]
pub unsafe fn op_gt_i16_8(a: Vec128_i16_8, b: Vec128_i16_8) -> Mask128_i16_8 { Gt_8(TypeTag_i16_Relations_i16(), a, b) }

#[inline(always)]
pub unsafe fn op_gt_i8_16(a: Vec128_i8_16, b: Vec128_i8_16) -> Mask128_i8_16 { Gt_16(TypeTag_i8_Relations_i8(), a, b) }

#[inline(always)]
pub unsafe fn op_gt_u8_16(a: Vec128_u8_16, b: Vec128_u8_16) -> Mask128_u8_16 {
    Gt_u8_16(TypeTag_u8_Relations_u8(), a, b)
}

#[inline(always)]
pub unsafe fn op_gt_u16_8(a: Vec128_u16_8, b: Vec128_u16_8) -> Mask128_u16_8 {
    Gt_u16_8(TypeTag_u16_Relations_u16(), a, b)
}

#[inline(always)]
pub unsafe fn Ge_i8_16(tag: SignedTag, a: Vec128_i8_16, b: Vec128_i8_16) -> Mask128_i8_16 {
    Not_i8_16(Gt_16(tag, b, a))
}

#[inline(always)]
pub unsafe fn op_ge_i8_16(a: Vec128_i8_16, b: Vec128_i8_16) -> Mask128_i8_16 {
    Ge_i8_16(TypeTag_i8_Relations_i8(), a, b)
}

#[inline(always)]
pub unsafe fn op_lt_i16_8(a: Vec128_i16_8, b: Vec128_i16_8) -> Mask128_i16_8 { op_gt_i16_8(b, a) }

#[inline(always)]
pub unsafe fn op_lt_i8_16(a: Vec128_i8_16, b: Vec128_i8_16) -> Mask128_i8_16 { op_gt_i8_16(b, a) }

#[inline(always)]
pub unsafe fn op_lt_u8_16(a: Vec128_u8_16, b: Vec128_u8_16) -> Mask128_u8_16 { op_gt_u8_16(b, a) }

#[inline(always)]
pub unsafe fn op_lt_u16_8(a: Vec128_u16_8, b: Vec128_u16_8) -> Mask128_u16_8 { op_gt_u16_8(b, a) }

#[inline(always)]
pub unsafe fn Iota0_Simd_i8_16_0(p1: Simd_i8_16_0) -> Vec128_i8_16 {
    Vec128_i8_16 {
        raw: rt::x86::_mm_set_epi8(
            15i8, 14i8, 13i8, 12i8, 11i8, 10i8, 9i8, 8i8, 7i8, 6i8, 5i8, 4i8, 3i8, 2i8, 1i8, 0i8,
        ),
    }
}

#[inline(always)]
pub unsafe fn Iota0_Simd_i16_8_0(p1: Simd_i16_8_0) -> Vec128_i16_8 {
    Vec128_i16_8 { raw: rt::x86::_mm_set_epi16(7i16, 6i16, 5i16, 4i16, 3i16, 2i16, 1i16, 0i16) }
}

#[inline(always)]
pub unsafe fn FirstN_Simd_u8_16_0_Mask128_u8_16(d: Simd_u8_16_0, mut num: usize) -> Mask128_u8_16 {
    let kN: usize = 16;
    // For AVX3, this ensures `num` <= 255 as required by bzhi, which only looks
    // at the lower 8 bits; for AVX2 and below, this ensures `num` fits in TI.
    num = if num < kN { num } else { kN };
    let di = rt::room!(Simd_i8_16_0);
    RebindMask_Simd_u8_16_0_i8_16(d, op_lt_i8_16(Iota0_Simd_i8_16_0(di), Set_Simd_i8_16_0(di, num as i8)))
}

#[inline(always)]
pub unsafe fn FirstN_Simd_u16_8_0_Mask128_u16_8(d: Simd_u16_8_0, mut num: usize) -> Mask128_u16_8 {
    let kN: usize = 8;
    // For AVX3, this ensures `num` <= 255 as required by bzhi, which only looks
    // at the lower 8 bits; for AVX2 and below, this ensures `num` fits in TI.
    num = if num < kN { num } else { kN };
    let di = rt::room!(Simd_i16_8_0);
    RebindMask_Simd_u16_8_0_i16_8(d, op_lt_i16_8(Iota0_Simd_i16_8_0(di), Set_Simd_i16_8_0(di, num as i16)))
}

#[inline(always)]
pub unsafe fn op_add_8(a: Vec128_u16_8, b: Vec128_u16_8) -> Vec128_u16_8 {
    Vec128_u16_8 { raw: rt::x86::_mm_add_epi16(a.raw, b.raw) }
}

#[inline(always)]
pub unsafe fn op_add_4(a: Vec128_u32_4, b: Vec128_u32_4) -> Vec128_u32_4 {
    Vec128_u32_4 { raw: rt::x86::_mm_add_epi32(a.raw, b.raw) }
}

// Unsigned
#[inline(always)]
pub unsafe fn op_sub_16(a: Vec128_u8_16, b: Vec128_u8_16) -> Vec128_u8_16 {
    Vec128_u8_16 { raw: rt::x86::_mm_sub_epi8(a.raw, b.raw) }
}

#[inline(always)]
pub unsafe fn op_sub_8(a: Vec128_u16_8, b: Vec128_u16_8) -> Vec128_u16_8 {
    Vec128_u16_8 { raw: rt::x86::_mm_sub_epi16(a.raw, b.raw) }
}

// Generic for all vector lengths (128-bit sufficient if SSE2).
#[inline(always)]
pub unsafe fn Reverse2_Simd_u16_8_0(d: Simd_u16_8_0, v: Vec128_u16_8) -> Vec128_u16_8 {
    let di = rt::room!(Simd_i16_8_0);
    let shuffle = Dup128VecFromValues_Simd_i16_8_0(di, 0x0302, 0x0100, 0x0706, 0x0504, 0x0B0A, 0x0908, 0x0F0E, 0x0D0C);
    BitCast_Simd_u16_8_0_i16(d, TableLookupBytes_u16_8_i16_8(v, shuffle))
}

// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn Reverse2_Simd_u32_4_0(p1: Simd_u32_4_0, v: Vec128_u32_4) -> Vec128_u32_4 { Shuffle2301_u32_4(v) }

#[inline(always)]
pub unsafe fn Reverse4_Simd_u16_8_0(d: Simd_u16_8_0, v: Vec128_u16_8) -> Vec128_u16_8 {
    let du = rt::room!(Simd_u16_8_0);
    let vu = BitCast_Simd_u16_8_0_u16(du, v);
    // 4x 16-bit: a single shufflelo suffices.
    let kN: usize = 8;
    if kN <= 4 {
        return BitCast_Simd_u16_8_0_u16(d, Vec128_u16_8 { raw: rt::x86::_mm_shufflelo_epi16::<0x1b>(vu.raw) });
    }
    let di = rt::room!(Simd_i16_8_0);
    let shuffle = Dup128VecFromValues_Simd_i16_8_0(di, 0x0706, 0x0504, 0x0302, 0x0100, 0x0F0E, 0x0D0C, 0x0B0A, 0x0908);
    BitCast_Simd_u16_8_0_i16(d, TableLookupBytes_u16_8_i16_8(v, shuffle))
}

// Generic for all vector lengths.
#[inline(always)]
pub unsafe fn Reverse4_Simd_u32_4_0(p1: Simd_u32_4_0, v: Vec128_u32_4) -> Vec128_u32_4 { Shuffle0123(v) }

#[inline(always)]
pub unsafe fn Reverse8_Simd_u16_8_0(d: Simd_u16_8_0, v: Vec128_u16_8) -> Vec128_u16_8 {
    let di = rt::room!(Simd_i16_8_0);
    let shuffle = Dup128VecFromValues_Simd_i16_8_0(di, 0x0F0E, 0x0D0C, 0x0B0A, 0x0908, 0x0706, 0x0504, 0x0302, 0x0100);
    BitCast_Simd_u16_8_0_i16(d, TableLookupBytes_u16_8_i16_8(v, shuffle))
}

/// A bit for each lane of a mask. For lanes of 16 bits C++ packs them first, by an instruction that saturates. Rattle has that one only as a part of this.
#[inline(always)]
pub unsafe fn BitsFromMask_Simd_i8_16_0(d: Simd_i8_16_0, mask: Mask128_i8_16) -> usize {
    let size = size_of::<i8>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd_i8_16_0::MaxLanes(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

#[inline(always)]
pub unsafe fn BitsFromMask_Simd_u8_16_0(d: Simd_u8_16_0, mask: Mask128_u8_16) -> usize {
    let size = size_of::<u8>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd_u8_16_0::MaxLanes(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

/// A bit for each lane of a mask. For lanes of 16 bits C++ packs them first, by an instruction that saturates. Rattle has that one only as a part of this.
#[inline(always)]
pub unsafe fn BitsFromMask_Simd_u16_8_0(d: Simd_u16_8_0, mask: Mask128_u16_8) -> usize {
    let size = size_of::<u16>();
    let bits = match size {
        1 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i8, 16>>(mask.raw)),
        2 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i16, 8>>(mask.raw)),
        4 => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i32, 4>>(mask.raw)),
        _ => rt::vector::movemask(rt::bit_cast::<_, rt::Vector<i64, 2>>(mask.raw)),
    } as usize;
    // Only those of the lanes that a shorter vector has.
    let lanes = Simd_u16_8_0::MaxLanes(d);
    if lanes * size >= 16 { bits } else { bits & ((1 << lanes) - 1) }
}

#[inline(always)]
pub unsafe fn AllFalse_Simd_u8_16_0(d: Simd_u8_16_0, mask: Mask128_u8_16) -> bool {
    // Cheaper than PTEST, which is 2 uop / 3L.
    BitsFromMask_Simd_u8_16_0(d, mask) == 0
}

#[inline(always)]
pub unsafe fn AllFalse_Simd_u16_8_0(d: Simd_u16_8_0, mask: Mask128_u16_8) -> bool {
    // Cheaper than PTEST, which is 2 uop / 3L.
    BitsFromMask_Simd_u16_8_0(d, mask) == 0
}

#[inline(always)]
pub unsafe fn AllTrue_Simd_i8_16_0(d: Simd_i8_16_0, mask: Mask128_i8_16) -> bool {
    let kAllBits: usize = 65535;
    BitsFromMask_Simd_i8_16_0(d, mask) == kAllBits
}

#[inline(always)]
pub unsafe fn AllTrue_Simd_u16_8_0(d: Simd_u16_8_0, mask: Mask128_u16_8) -> bool {
    let kAllBits: usize = 255;
    BitsFromMask_Simd_u16_8_0(d, mask) == kAllBits
}

#[inline(always)]
pub unsafe fn FindKnownFirstTrue_Simd_u8_16_0(d: Simd_u8_16_0, mask: Mask128_u8_16) -> usize {
    Num0BitsBelowLS1Bit_Nonzero32(BitsFromMask_Simd_u8_16_0(d, mask) as u32)
}

#[inline(always)]
pub unsafe fn FindKnownFirstTrue_Simd_u16_8_0(d: Simd_u16_8_0, mask: Mask128_u16_8) -> usize {
    Num0BitsBelowLS1Bit_Nonzero32(BitsFromMask_Simd_u16_8_0(d, mask) as u32)
}

#[inline(always)]
pub unsafe fn FindKnownLastTrue_Simd_u8_16_0(d: Simd_u8_16_0, mask: Mask128_u8_16) -> usize {
    31usize.wrapping_sub(Num0BitsAboveMS1Bit_Nonzero32(BitsFromMask_Simd_u8_16_0(d, mask) as u32))
}

#[inline(always)]
pub unsafe fn FindKnownLastTrue_Simd_u16_8_0(d: Simd_u16_8_0, mask: Mask128_u16_8) -> usize {
    31usize.wrapping_sub(Num0BitsAboveMS1Bit_Nonzero32(BitsFromMask_Simd_u16_8_0(d, mask) as u32))
}
