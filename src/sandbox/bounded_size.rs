// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/bounded-size-inl.h

use crate::include::v8_internal::BOUNDED_SIZE_SHIFT;
use crate::src::base::memory::{read_unaligned_value, write_unaligned_value};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX};

//
// BoundedSize accessors.
//
// A BoundedSize is just a regular size_t when the sandbox is disabled.
// However, when the sandbox is enabled, a BoundedLength is guaranteed to be in
// the range [0, MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX]. This property is required to
// ensure safe access to variable-sized buffers, in particular ArrayBuffers and
// their views, located inside the sandbox.

// Include the non-inl header before the rest of the headers.

#[inline(always)]
pub unsafe fn read_bounded_size_field(field_address: usize) -> usize {
    let raw_value = read_unaligned_value::<usize>(field_address);
    raw_value >> BOUNDED_SIZE_SHIFT
}

#[inline(always)]
pub unsafe fn write_bounded_size_field(field_address: usize, value: usize) {
    rt::dcheck!(value <= MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX);
    let raw_value = value << BOUNDED_SIZE_SHIFT;
    write_unaligned_value(field_address, raw_value);
}
