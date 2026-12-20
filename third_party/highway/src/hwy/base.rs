// Copyright 2020 Google LLC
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
// From third_party/highway/src/hwy/base.h

// Empty struct used as a size tag type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnsignedTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeTag_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SignedTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeTag_2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeTag_4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitCastScalarSrcCastHelper_u16 {
    pub _empty: u8,
}

impl BitCastScalarSrcCastHelper_u16 {
    #[inline(always)]
    pub unsafe fn CastSrcValRef(val: *const u16) -> *const u16 { val }
}

#[inline(always)]
pub unsafe fn BitCastScalar_u16_u16(val: *const u16) -> u16 { *BitCastScalarSrcCastHelper_u16::CastSrcValRef(val) }

#[inline]
pub unsafe fn TypeTag_i16_Relations_i16() -> SignedTag { rt::zeroed!(SignedTag) }

#[inline]
pub unsafe fn TypeTag_i8_Relations_i8() -> SignedTag { rt::zeroed!(SignedTag) }

#[inline]
pub unsafe fn TypeTag_u8_Relations_u8() -> UnsignedTag { rt::zeroed!(UnsignedTag) }

#[inline]
pub unsafe fn TypeTag_u32_Relations_u32() -> UnsignedTag { rt::zeroed!(UnsignedTag) }

#[inline]
pub unsafe fn TypeTag_u16_Relations_u16() -> UnsignedTag { rt::zeroed!(UnsignedTag) }

#[inline(always)]
pub unsafe fn IsSigned_u8() -> bool { false }

#[inline(always)]
pub unsafe fn IsSigned_u16() -> bool { false }

// Largest/smallest representable integer values.
#[inline(always)]
pub unsafe fn LimitsMax_u8() -> u8 { (if IsSigned_u8() { !0u8 as i32 >> 1 } else { !0u8 as i32 }) as u8 }

#[inline(always)]
pub unsafe fn LimitsMax_u16() -> u16 { (if IsSigned_u16() { !0u16 as i32 >> 1 } else { !0u16 as i32 }) as u16 }

#[inline(always)]
pub unsafe fn Num0BitsBelowLS1Bit_Nonzero32(x: u32) -> usize { rt::ctz(x) as usize }

#[inline(always)]
pub unsafe fn Num0BitsAboveMS1Bit_Nonzero32(x: u32) -> usize { rt::clz(x) as usize }
