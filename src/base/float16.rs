// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/float16.h

use crate::include::v8_maybe::New;
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float16 {
    pub bits: u16,
}

impl Float16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }

    #[inline]
    pub unsafe fn read(source: usize) -> Self { Self::with_raw_bits(read_unaligned_value::<u16>(source)) }

    #[inline]
    pub unsafe fn write(&self, destination: usize) { write_unaligned_value(destination, self.bits); }

    #[inline]
    pub unsafe fn from_float32(f32_: f32) -> Self { Self::with_raw_bits(fp16_ieee_from_fp32_value(f32_)) }

    #[inline]
    pub unsafe fn from_bits(bits: u16) -> Self { Self::with_raw_bits(bits) }

    #[inline]
    pub unsafe fn get_bits(self) -> u16 { self.bits }

    #[inline]
    pub unsafe fn to_float32(self) -> f32 { fp16_ieee_to_fp32_value(self.bits) }

    #[inline]
    pub unsafe fn with_raw_bits(raw_bits: u16) -> Self { Self { bits: raw_bits } }
}

rt::forward!(Float16 as New: new() -> Self = Self::new);

const _: () = assert!(size_of::<Float16>() == size_of::<u16>());
