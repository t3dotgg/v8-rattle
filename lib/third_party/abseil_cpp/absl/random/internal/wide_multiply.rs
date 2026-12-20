// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/random/internal/wide_multiply.h

use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{op_mul, op_shr, uint128};

/// wide_multiply<T> multiplies two N-bit values to a 2N-bit result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct wide_multiply<UIntType> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<UIntType>,
}

impl wide_multiply<u8> {
    #[inline]
    pub unsafe fn multiply(a: u8, b: u8) -> u16 { (a as u16).wrapping_mul(b as u16) }

    #[inline]
    pub unsafe fn hi(r: u16) -> u8 { (r as i32 >> 8) as u8 }

    #[inline]
    pub unsafe fn lo(r: u16) -> u8 { r as u8 }
}

impl wide_multiply<u32> {
    #[inline]
    pub unsafe fn multiply_u32(a: u32, b: u32) -> usize { (a as usize).wrapping_mul(b as usize) }

    #[inline]
    pub unsafe fn hi_usize(r: usize) -> u32 { (r >> 32) as u32 }

    #[inline]
    pub unsafe fn lo_usize(r: usize) -> u32 { r as u32 }
}

impl wide_multiply<usize> {
    #[inline]
    pub unsafe fn multiply_usize(a: usize, b: usize) -> uint128 { op_mul(uint128::new_usize(a), uint128::new_usize(b)) }

    #[inline]
    pub unsafe fn hi_uint128(r: uint128) -> usize { op_shr(r, 64).to_usize() }

    #[inline]
    pub unsafe fn lo_uint128(r: uint128) -> usize { r.to_usize() }
}

impl wide_multiply<u16> {
    #[inline]
    pub unsafe fn multiply_u16(a: u16, b: u16) -> u32 { (a as u32).wrapping_mul(b as u32) }

    #[inline]
    pub unsafe fn hi_u32(r: u32) -> u16 { (r >> 16) as u16 }

    #[inline]
    pub unsafe fn lo_u32(r: u32) -> u16 { r as u16 }
}
