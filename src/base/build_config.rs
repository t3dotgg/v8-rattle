// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/build_config.h

pub const kReturnAddressStackSlotCount: i32 = 1;

/// Arm64 supports up to 64k OS pages on Linux, however 4k pages are more common
/// so we keep the V8 page size at 256k. Nonetheless, we need to make sure we
/// don't decrease it further in the future due to reserving 3 OS pages for every
/// executable V8 page.
pub const kPageSizeBits: i32 = 18;

pub const kRegularPageSize: i32 = 1 << kPageSizeBits;

/// Everything else uses 4kB pages.
pub const kMinimumOSPageSize: i32 = 4 * 1024;
