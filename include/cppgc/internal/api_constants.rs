// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/api-constants.h

// Embedders should not rely on this code!

// Internal constants to avoid exposing internal types on the API surface.

pub const kKB: usize = 1024;

pub const kMB: usize = kKB * 1024;

pub const kGB: usize = kMB * 1024;

/// Offset of the uint16_t bitfield from the payload contaning the
/// in-construction bit. This is subtracted from the payload pointer to get
/// to the right bitfield.
pub const kFullyConstructedBitFieldOffsetFromPayload: usize = 2 * size_of::<u16>();

/// Mask for in-construction bit.
pub const kFullyConstructedBitMask: u16 = 1 << 15;

pub const kPageSizeBits: usize = 17;

pub const kPageSize: usize = 1 << kPageSizeBits;

pub const kPointerCompressionShift: u32 = 3;

pub const kCagedHeapDefaultReservationSize: usize = 4 * kGB;

pub const kCagedHeapMaxReservationSize: usize = 1 << (31 + kPointerCompressionShift);

pub const kCagedHeapReservationAlignment: usize = kCagedHeapMaxReservationSize;

/// Default cacheline size.
pub const kCachelineSize: usize = 64;
