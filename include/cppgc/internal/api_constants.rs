// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/api-constants.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Embedders should not rely on this code!

// Internal constants to avoid exposing internal types on the API surface.

pub const KB: usize = 1024;

pub const MB: usize = KB * 1024;

pub const GB: usize = MB * 1024;

/// Offset of the uint16_t bitfield from the payload contaning the
/// in-construction bit. This is subtracted from the payload pointer to get
/// to the right bitfield.
pub const FULLY_CONSTRUCTED_BIT_FIELD_OFFSET_FROM_PAYLOAD: usize = 2 * size_of::<u16>();

/// Mask for in-construction bit.
pub const FULLY_CONSTRUCTED_BIT_MASK: u16 = 1 << 15;

pub const PAGE_SIZE_BITS: usize = 17;

pub const PAGE_SIZE: usize = 1 << PAGE_SIZE_BITS;

pub const POINTER_COMPRESSION_SHIFT: u32 = 3;

pub const CAGED_HEAP_DEFAULT_RESERVATION_SIZE: usize = 4 * GB;

pub const CAGED_HEAP_MAX_RESERVATION_SIZE: usize = 1 << (31 + POINTER_COMPRESSION_SHIFT);

pub const CAGED_HEAP_RESERVATION_ALIGNMENT: usize = CAGED_HEAP_MAX_RESERVATION_SIZE;

/// Default cacheline size.
pub const CACHELINE_SIZE: usize = 64;
