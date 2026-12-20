// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/float16.h

use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float16 {
    pub bits_: u16,
}

impl Float16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits_: 0 } }

    #[inline]
    pub unsafe fn Read(source: usize) -> Self { Self::new_u16(base_ReadUnalignedValue_usize_28_77a81::<u16>(source)) }

    #[inline]
    pub unsafe fn Write(this: *mut Self, destination: usize) {
        base_WriteUnalignedValue_usize_T_53_e5471::<u16>(destination, (*this).bits_);
    }

    #[inline]
    pub unsafe fn FromFloat32(f32_: f32) -> Self { Self::new_u16(fp16_ieee_from_fp32_value(f32_)) }

    #[inline]
    pub unsafe fn FromBits(bits: u16) -> Self { Self::new_u16(bits) }

    #[inline]
    pub unsafe fn get_bits(self) -> u16 { self.bits_ }

    #[inline]
    pub unsafe fn ToFloat32(self) -> f32 { fp16_ieee_to_fp32_value(self.bits_) }

    #[inline]
    pub unsafe fn new_u16(raw_bits: u16) -> Self { Self { bits_: raw_bits } }
}

const _: () = assert!(size_of::<Float16>() == size_of::<u16>());
