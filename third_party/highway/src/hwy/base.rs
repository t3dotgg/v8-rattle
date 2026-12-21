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

use rt::{Place as _, Ptr, Text as _};

/// Empty struct used as a size tag type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeTag<const N: usize> {
    pub _empty: u8,
}

pub type UnsignedTag = SizeTag<0>;

pub type SignedTag = SizeTag<256>;

#[inline(always)]
pub unsafe fn bit_cast_scalar(val: Ptr<u16>) -> u16 { *val }

#[inline]
pub unsafe fn type_tag<const N: usize>() -> SizeTag<N> { rt::zeroed::<SizeTag<N>>() }

#[inline(always)]
pub unsafe fn is_signed() -> bool { false }

/// Largest/smallest representable integer values.
#[inline(always)]
pub unsafe fn limits_max_u8() -> u8 { (if is_signed() { !0u8 as i32 >> 1 } else { !0u8 as i32 }) as u8 }

#[inline(always)]
pub unsafe fn limits_max_u16() -> u16 { (if is_signed() { !0u16 as i32 >> 1 } else { !0u16 as i32 }) as u16 }

/// Undefined results for x == 0.
#[inline(always)]
pub unsafe fn num0_bits_below_ls1_bit_nonzero32(x: u32) -> usize { rt::ctz(x) as usize }

/// Undefined results for x == 0.
#[inline(always)]
pub unsafe fn num0_bits_above_ms1_bit_nonzero32(x: u32) -> usize { rt::clz(x) as usize }
