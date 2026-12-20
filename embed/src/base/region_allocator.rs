// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/region-allocator.cc, src/base/region-allocator.h
// What libv8.so has in another form than src/base/region_allocator.rs, or alone.

use super::*;
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::cmp_ne_impl_u32;

impl RegionAllocator {
    /// Splits given |region| into two: one of |new_size| size and a new one
    /// having the rest. The new region is returned.
    pub unsafe fn split(
        this: *mut Self,
        region: *mut RegionAllocatorRegion,
        new_size: usize,
    ) -> *mut RegionAllocatorRegion {
        let _cmp = cmp_ne_impl_u32::<usize>(new_size, 0);
        rt::check!(_cmp, v8_fatal, c"new_size != 0");
        check_gt_2!((*region).base.size(), new_size, c"region->size() > new_size");
        if function_5::<*const __policy_storage, usize, usize>::to_bool(&raw const (*this).on_split) {
            function_5::<*const __policy_storage, usize, usize>::call_2(
                &raw const (*this).on_split,
                (*region).base.begin(),
                new_size,
            );
        }
        // Create new region and put it to the lists after the |region|.
        let state = RegionAllocatorRegion::state(region);
        let new_region = rt::new_at(
            rt::operator_new(size_of::<RegionAllocatorRegion>()) as *mut RegionAllocatorRegion,
            RegionAllocatorRegion::new(
                (*region).base.begin().wrapping_add(new_size),
                (*region).base.size().wrapping_sub(new_size),
                state,
            ),
        );
        if matches!(state, RegionState::Free) {
            // Remove region from the free list before updating it's size.
            Self::free_list_remove_region(this, region);
        }
        AddressRegion::set_size(region as *mut AddressRegion, new_size);
        SetRegionAllocatorRegionAddressEndOrder::insert_copy_region_allocator_region(
            &raw mut (*this).all_regions,
            &raw const new_region,
        );
        if matches!(state, RegionState::Free) {
            Self::free_list_add_region(this, region);
            Self::free_list_add_region(this, new_region);
        }
        new_region
    }
}
