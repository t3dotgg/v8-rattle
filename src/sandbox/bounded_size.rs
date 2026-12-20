// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/bounded-size-inl.h

use crate::include::v8_internal::kBoundedSizeShift;
use crate::src::base::memory::{ReadUnalignedValue_usize, WriteUnalignedValue_usize};

#[inline(always)]
pub unsafe fn ReadBoundedSizeField(field_address: usize) -> usize {
    let raw_value = ReadUnalignedValue_usize(field_address);
    raw_value.wrapping_shr(kBoundedSizeShift as u32)
}

#[inline(always)]
pub unsafe fn WriteBoundedSizeField(field_address: usize, value: usize) {
    let raw_value: usize = value.wrapping_shl(kBoundedSizeShift as u32);
    WriteUnalignedValue_usize(field_address, raw_value);
}
