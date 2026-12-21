// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_address_space.h

use crate::imports::zero_segment_size_;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// The feature is not applicable to 32-bit address space.

/// Utility class to calculate offset within a known pool.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PoolOffsetLookup {
    pub base_address: usize,
    pub base_mask: usize,
}

/// Manages PartitionAlloc address space, which is split into pools.
/// See `glossary.md`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionAddressSpace {
    pub _empty: u8,
}

impl PartitionAddressSpace {
    #[inline(always)]
    pub unsafe fn get_zero_segment_size() -> usize { *zero_segment_size_.p() }
}
