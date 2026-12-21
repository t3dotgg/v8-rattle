// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/build_config.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub const RETURN_ADDRESS_STACK_SLOT_COUNT: i32 = 1;

/// Arm64 supports up to 64k OS pages on Linux, however 4k pages are more common
/// so we keep the V8 page size at 256k. Nonetheless, we need to make sure we
/// don't decrease it further in the future due to reserving 3 OS pages for every
/// executable V8 page.
pub const PAGE_SIZE_BITS: i32 = 18;

pub const REGULAR_PAGE_SIZE: i32 = 1 << PAGE_SIZE_BITS;

/// Everything else uses 4kB pages.
pub const MINIMUM_OS_PAGE_SIZE: i32 = 4 * 1024;
