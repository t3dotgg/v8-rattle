// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/bounded-size-inl.h

use crate::include::v8_internal::kBoundedSizeShift;
use crate::src::base::memory::{base_ReadUnalignedValue_usize_28_77a81, base_WriteUnalignedValue_usize_T_53_e5471};

//
// BoundedSize accessors.
//
// A BoundedSize is just a regular size_t when the sandbox is disabled.
// However, when the sandbox is enabled, a BoundedLength is guaranteed to be in
// the range [0, kMaxSafeBufferSizeForSandbox]. This property is required to
// ensure safe access to variable-sized buffers, in particular ArrayBuffers and
// their views, located inside the sandbox.
//

// Include the non-inl header before the rest of the headers.

#[inline(always)]
pub unsafe fn ReadBoundedSizeField(field_address: usize) -> usize {
    let raw_value = base_ReadUnalignedValue_usize_28_77a81::<usize>(field_address);
    raw_value.wrapping_shr(kBoundedSizeShift as u32)
}

#[inline(always)]
pub unsafe fn WriteBoundedSizeField(field_address: usize, value: usize) {
    let raw_value = value.wrapping_shl(kBoundedSizeShift as u32);
    base_WriteUnalignedValue_usize_T_53_e5471::<usize>(field_address, raw_value);
}
