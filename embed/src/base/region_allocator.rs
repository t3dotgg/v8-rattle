// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/region-allocator.cc, src/base/region-allocator.h
// What libv8.so has in another form than src/base/region_allocator.rs, or alone.

use super::*;
use crate::lib::functional::__policy_func;

/// Helper class for managing used/free regions within [address, address+size)
/// region. Minimum allocation unit is |page_size|. Requested allocation size
/// is rounded up to |page_size|.
/// The region allocation algorithm implements best-fit with coalescing strategy:
/// it tries to find a smallest suitable free region upon allocation and tries
/// to merge region with its neighbors upon freeing.
///
/// This class does not perform any actual region reservation.
/// Not thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocator {
    /// The whole region.
    pub whole_region: RegionAllocatorRegion,
    /// Number of |page_size| in the whole region.
    pub region_size_in_pages: usize,
    /// If the free size is less than this value - stop trying to randomize the
    /// allocation addresses.
    pub max_load_for_randomization: usize,
    /// Size of all free regions.
    pub free_size: usize,
    /// Minimum region size. Must be a pow of 2.
    pub page_size: usize,
    pub all_regions: SetRegionAllocatorRegionAddressEndOrder,
    /// Free regions ordered by sizes and addresses.
    pub free_regions: SetRegionAllocatorRegionSizeAddressOrder,
    /// Callbacks called when regions are split or merged.
    pub on_split: function_5<__policy_func<unsafe fn(*const __policy_storage, usize, usize)>>,
    pub on_merge: function_5<__policy_func<unsafe fn(*const __policy_storage, usize, usize)>>,
}
