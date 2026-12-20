// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/region-allocator.cc, src/base/region-allocator.h

use crate::include::v8_maybe::Destroy;
use crate::lib::functional::{__policy_storage, function_5};
use crate::lib::ios::ios_base;
use crate::lib::iterator::{next, prev};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::{SetRegionAllocatorRegionAddressEndOrder, SetRegionAllocatorRegionSizeAddressOrder};
use crate::lib::tree::{__tree_const_iterator, __tree_node, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bits::is_power_of_two_usize;
use crate::src::base::logging::{check, check_gt_2, check_lt_3, v8_fatal};
use crate::src::base::macros::{is_aligned, round_up_usize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::cmp_ne_impl_usize_i32;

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
    pub on_split: function_5<*const __policy_storage, usize, usize>,
    pub on_merge: function_5<*const __policy_storage, usize, usize>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegionState {
    /// The region can be allocated from.
    Free,
    /// The region has been carved out of the wider area and is not allocatable.
    Excluded,
    /// The region has been allocated and is managed by a RegionAllocator.
    Allocated,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationStrategy {
    /// Allocates in the first large enough free region.
    FirstFit,
    /// Allocates in the largest free region.
    LargestFit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocatorRegion {
    pub base: AddressRegion,
    pub state: RegionState,
}

impl RegionAllocatorRegion {
    #[inline]
    pub unsafe fn new(address: usize, size: usize, state: RegionState) -> Self {
        Self { base: AddressRegion::with_address(address, size), state }
    }

    #[inline]
    pub unsafe fn is_free(this: *const Self) -> bool { matches!((*this).state, RegionState::Free) }

    #[inline]
    pub unsafe fn is_allocated(this: *const Self) -> bool { matches!((*this).state, RegionState::Allocated) }

    #[inline]
    pub unsafe fn is_excluded(this: *const Self) -> bool { matches!((*this).state, RegionState::Excluded) }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> RegionState { (*this).state }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, state: RegionState) { (*this).state = state; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressEndOrder {
    pub _empty: u8,
}

impl AddressEndOrder {
    #[inline]
    pub unsafe fn call(self, a: *const RegionAllocatorRegion, b: *const RegionAllocatorRegion) -> bool {
        (*a).base.end() < (*b).base.end()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeAddressOrder {
    pub _empty: u8,
}

impl SizeAddressOrder {
    #[inline]
    pub unsafe fn call(self, a: *const RegionAllocatorRegion, b: *const RegionAllocatorRegion) -> bool {
        if (*a).base.size() != (*b).base.size() {
            return (*a).base.size() < (*b).base.size();
        }
        (*a).base.begin() < (*b).base.begin()
    }
}

impl RegionAllocator {
    pub const ALLOCATION_FAILURE: usize = usize::MAX;

    /// Frees region at given |address|, returns the size of the region.
    /// There must be a used region starting at given address otherwise nothing
    /// will be freed and 0 will be returned.
    /// If |free_region| is given, it receives the free region that the freed
    /// region became part of, after merging with any free neighbours.
    #[inline]
    pub unsafe fn free_region(this: *mut Self, address: usize, free_region: *mut AddressRegion) -> usize {
        Self::trim_region(this, address, 0, free_region)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> usize { (*this).whole_region.base.begin() }

    #[inline]
    pub unsafe fn end(this: *const Self) -> usize { (*this).whole_region.base.end() }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).whole_region.base.size() }

    #[inline]
    pub unsafe fn contains(this: *const Self, address: usize, size: usize) -> bool {
        (*this).whole_region.base.contains_with_size(address, size)
    }

    /// Total size of not yet acquired regions.
    #[inline]
    pub unsafe fn free_size(this: *const Self) -> usize { (*this).free_size }

    /// The alignment of the allocated region's addresses and granularity of
    /// the allocated region's sizes.
    #[inline]
    pub unsafe fn page_size(this: *const Self) -> usize { (*this).page_size }
}

impl rt::Destroy for RegionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegionAllocator) { RegionAllocator::destroy(this) }
}

/// If |free_size| < |region_size| * |MAX_LOAD_FACTOR_FOR_RANDOMIZATION| stop trying
/// to randomize region allocation.
pub const MAX_LOAD_FACTOR_FOR_RANDOMIZATION: f64 = 0.40;

/// Max number of attempts to allocate page at random address.
pub const MAX_RANDOMIZATION_ATTEMPTS: i32 = 3;

impl RegionAllocator {
    pub unsafe fn construct(this: *mut Self, memory_region_begin: usize, memory_region_size: usize, page_size: usize) {
        (*this).whole_region = RegionAllocatorRegion::new(memory_region_begin, memory_region_size, RegionState::Free);
        (*this).region_size_in_pages = rt::div(Self::size(this), page_size);
        (*this).max_load_for_randomization =
            rt::f64_to_usize(Self::size(this) as f64 * MAX_LOAD_FACTOR_FOR_RANDOMIZATION);
        (*this).free_size = 0;
        (*this).page_size = page_size;
        SetRegionAllocatorRegionAddressEndOrder::construct(&raw mut (*this).all_regions);
        SetRegionAllocatorRegionSizeAddressOrder::construct(&raw mut (*this).free_regions);
        (*this).on_split = function_5::<*const __policy_storage, usize, usize>::new();
        (*this).on_merge = function_5::<*const __policy_storage, usize, usize>::new();
        check_lt_3!(Self::begin(this), Self::end(this), c"begin() < end()");
        check!(is_power_of_two_usize((*this).page_size), c"base::bits::IsPowerOfTwo(page_size_)");
        check!(is_aligned(Self::size(this), (*this).page_size), c"IsAligned(size(), page_size_)");
        check!(is_aligned(Self::begin(this), (*this).page_size), c"IsAligned(begin(), page_size_)");
        // Initial region.
        let region = rt::new_at(
            rt::operator_new(size_of::<RegionAllocatorRegion>()) as *mut RegionAllocatorRegion,
            (*this).whole_region,
        );
        SetRegionAllocatorRegionAddressEndOrder::insert_copy_region_allocator_region(
            &raw mut (*this).all_regions,
            &raw const region,
        );
        Self::free_list_add_region(this, region);
    }

    pub unsafe fn destroy(this: *mut Self) {
        // TODO(chromium:1218005) either (D)CHECK that all allocated regions have
        // been freed again (and thus merged into a single region) or do that now.
        let mut begin = SetRegionAllocatorRegionAddressEndOrder::begin_mut(&raw mut (*this).all_regions);
        let end = SetRegionAllocatorRegionAddressEndOrder::end_mut(&raw mut (*this).all_regions);
        while ne_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(begin, end)
        {
            let region = *__tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::deref::<*mut RegionAllocatorRegion>(&raw const begin);
            if !region.is_null() {
                rt::operator_delete(region as *mut rt::c_void);
            }
            __tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::inc(&raw mut begin);
        }
        function_5::<*const __policy_storage, usize, usize>::destroy(&raw mut (*this).on_merge);
        function_5::<*const __policy_storage, usize, usize>::destroy(&raw mut (*this).on_split);
        SetRegionAllocatorRegionSizeAddressOrder::destroy(&raw mut (*this).free_regions);
        SetRegionAllocatorRegionAddressEndOrder::destroy(&raw mut (*this).all_regions);
    }
}

rt::forward!(RegionAllocator as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl RegionAllocator {
    /// Returns region containing given address or nullptr.
    pub unsafe fn find_region(
        this: *mut Self,
        address: usize,
    ) -> __tree_const_iterator<
        *mut RegionAllocatorRegion,
        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
    > {
        if !(*this).whole_region.base.contains(address) {
            return SetRegionAllocatorRegionAddressEndOrder::end_mut(&raw mut (*this).all_regions);
        }
        let mut key = RegionAllocatorRegion::new(address, 0, RegionState::Free);
        let iter = SetRegionAllocatorRegionAddressEndOrder::upper_bound(&raw mut (*this).all_regions, &&raw mut key);
        // Regions in |all_regions| are compared by end() values and key's end()
        // points exactly to the address we are querying, so the upper_bound will
        // find the region whose |end()| is greater than the requested address.
        iter
    }

    /// Adds given region to the set of free regions.
    pub unsafe fn free_list_add_region(this: *mut Self, region: *mut RegionAllocatorRegion) {
        (*this).free_size = (*this).free_size.wrapping_add((*region).base.size());
        SetRegionAllocatorRegionSizeAddressOrder::insert_copy_region_allocator_region(
            &raw mut (*this).free_regions,
            &raw const region,
        );
    }

    /// Finds best-fit free region for given size.
    pub unsafe fn free_list_find_region(this: *mut Self, size: usize) -> *mut RegionAllocatorRegion {
        let mut key = RegionAllocatorRegion::new(0, size, RegionState::Free);
        let iter = SetRegionAllocatorRegionSizeAddressOrder::lower_bound(&raw mut (*this).free_regions, &&raw mut key);
        if eq_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(iter, SetRegionAllocatorRegionSizeAddressOrder::end_mut(&raw mut (*this).free_regions))
        {
            std::ptr::null_mut::<RegionAllocatorRegion>()
        } else {
            *__tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::deref::<*mut RegionAllocatorRegion>(&raw const iter)
        }
    }

    /// Finds largest free region for given size.
    pub unsafe fn free_list_find_largest_region(this: *const Self, size: usize) -> *mut RegionAllocatorRegion {
        let mut region: *mut RegionAllocatorRegion = std::ptr::null_mut::<RegionAllocatorRegion>();
        let mut begin = SetRegionAllocatorRegionSizeAddressOrder::begin(&raw const (*this).free_regions);
        let end = SetRegionAllocatorRegionSizeAddressOrder::end(&raw const (*this).free_regions);
        while ne_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(begin, end)
        {
            'next: {
                let free_region = *__tree_const_iterator::<
                    *mut RegionAllocatorRegion,
                    *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                >::deref::<*mut RegionAllocatorRegion>(&raw const begin);
                if (*free_region).base.size() < size {
                    break 'next;
                }
                if region.is_null() || (*free_region).base.size() > (*region).base.size() {
                    region = free_region;
                }
            }
            __tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::inc(&raw mut begin);
        }
        region
    }

    pub unsafe fn get_largest_free_region_size(this: *const Self) -> usize {
        let region = Self::free_list_find_largest_region(this, 0);
        if !region.is_null() { (*region).base.size() } else { 0 }
    }

    /// Removes given region from the set of free regions.
    pub unsafe fn free_list_remove_region(this: *mut Self, region: *mut RegionAllocatorRegion) {
        let iter =
            SetRegionAllocatorRegionSizeAddressOrder::find_mut_3(&raw mut (*this).free_regions, &raw const region);
        (*this).free_size = (*this).free_size.wrapping_sub((*region).base.size());
        SetRegionAllocatorRegionSizeAddressOrder::erase::<
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            allocator<__tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>>,
        >(&raw mut (*this).free_regions, iter);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Splits given |region| into two: one of |new_size| size and a new one
    /// having the rest. The new region is returned.
    pub unsafe fn split(
        this: *mut Self,
        region: *mut RegionAllocatorRegion,
        new_size: usize,
    ) -> *mut RegionAllocatorRegion {
        let _cmp = cmp_ne_impl_usize_i32(new_size, 0);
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

    /// For two coalescing regions merges |next| to |prev| and deletes |next|.
    pub unsafe fn merge(
        this: *mut Self,
        prev_iter: __tree_const_iterator<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >,
        next_iter: __tree_const_iterator<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >,
    ) {
        let prev = *__tree_const_iterator::<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >::deref::<*mut RegionAllocatorRegion>(&raw const prev_iter);
        let next = *__tree_const_iterator::<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >::deref::<*mut RegionAllocatorRegion>(&raw const next_iter);
        if function_5::<*const __policy_storage, usize, usize>::to_bool(&raw const (*this).on_merge) {
            function_5::<*const __policy_storage, usize, usize>::call_2(
                &raw const (*this).on_merge,
                (*prev).base.begin(),
                (*prev).base.size().wrapping_add((*next).base.size()),
            );
        }
        AddressRegion::set_size(prev as *mut AddressRegion, (*prev).base.size().wrapping_add((*next).base.size()));
        SetRegionAllocatorRegionAddressEndOrder::erase::<
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            allocator<__tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>>,
        >(&raw mut (*this).all_regions, next_iter); // prev_iter stays valid.
        // The |next| region must already not be in the free list.
        if !next.is_null() {
            rt::operator_delete(next as *mut rt::c_void);
        }
    }

    /// Allocates region of |size| (must be |page_size|-aligned). Returns
    /// the address of the region on success or ALLOCATION_FAILURE.
    pub unsafe fn allocate_region(this: *mut Self, size: usize, allocation_strategy: AllocationStrategy) -> usize {
        if size == 0 || size > (*this).whole_region.base.size() {
            return Self::ALLOCATION_FAILURE;
        }
        let region: *mut RegionAllocatorRegion = if matches!(allocation_strategy, AllocationStrategy::FirstFit) {
            Self::free_list_find_region(this, size)
        } else {
            Self::free_list_find_largest_region(this, size)
        };
        if region.is_null() {
            return Self::ALLOCATION_FAILURE;
        }
        if (*region).base.size() != size {
            Self::split(this, region, size);
        }
        // Mark region as used.
        Self::free_list_remove_region(this, region);
        RegionAllocatorRegion::set_state(region, RegionState::Allocated);
        (*region).base.begin()
    }

    /// Same as above but tries to randomize the region displacement.
    pub unsafe fn allocate_region_random_number_generator(
        this: *mut Self,
        rng: *mut RandomNumberGenerator,
        size: usize,
    ) -> usize {
        if size == 0 || size > (*this).whole_region.base.size() {
            return Self::ALLOCATION_FAILURE;
        }
        if Self::free_size(this) >= (*this).max_load_for_randomization {
            // There is enough free space for trying to randomize the address.
            let mut random: usize = 0;
            for _ in 0..MAX_RANDOMIZATION_ATTEMPTS {
                RandomNumberGenerator::next_bytes(rng, &raw mut random as *mut rt::c_void, size_of::<usize>());
                let random_offset = (*this).page_size.wrapping_mul(rt::rem(random, (*this).region_size_in_pages));
                let address = Self::begin(this).wrapping_add(random_offset);
                if Self::allocate_region_at(this, address, size, RegionState::Allocated) {
                    return address;
                }
            }
            // Fall back to free list allocation.
        }
        Self::allocate_region(this, size, AllocationStrategy::FirstFit)
    }

    /// Allocates region of |size| at |requested_address| if it's free. Both the
    /// address and the size must be |page_size|-aligned. On success returns
    /// true.
    /// This kind of allocation is supposed to be used during setup phase to mark
    /// certain regions as used or for randomizing regions displacement.
    /// By default regions are marked as used, but can also be allocated as
    /// RegionState::Excluded to prevent the RegionAllocator from using that
    /// memory range, which is useful when reserving any area to remap shared
    /// memory into.
    pub unsafe fn allocate_region_at(
        this: *mut Self,
        requested_address: usize,
        size: usize,
        region_state: RegionState,
    ) -> bool {
        if size == 0 || size > (*this).whole_region.base.size() {
            return false;
        }
        let requested_end = requested_address.wrapping_add(size);
        // Fail if the region would outgrow the total reservation or the addition
        // overflows.
        if requested_end > Self::end(this) || requested_end < requested_address {
            return false;
        }
        let region_iter = Self::find_region(this, requested_address);
        if eq_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(region_iter, SetRegionAllocatorRegionAddressEndOrder::end_mut(&raw mut (*this).all_regions))
        {
            return false;
        }
        let mut region = *__tree_const_iterator::<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >::deref::<*mut RegionAllocatorRegion>(&raw const region_iter);
        if !RegionAllocatorRegion::is_free(region) || (*region).base.end() < requested_end {
            return false;
        }
        // Found free region that includes the requested one.
        if (*region).base.begin() != requested_address {
            // Split the region at the |requested_address| boundary.
            let new_size = requested_address.wrapping_sub((*region).base.begin());
            region = Self::split(this, region, new_size);
        }
        if (*region).base.end() != requested_end {
            // Split the region at the |requested_end| boundary.
            Self::split(this, region, size);
        }
        // Mark region as used.
        Self::free_list_remove_region(this, region);
        RegionAllocatorRegion::set_state(region, region_state);
        true
    }

    /// Allocates a region of |size| aligned to |alignment|. The size and alignment
    /// must be a multiple of |page_size|. Returns the address of the region on
    /// success or ALLOCATION_FAILURE.
    pub unsafe fn allocate_aligned_region(this: *mut Self, size: usize, alignment: usize) -> usize {
        if size == 0 || size > (*this).whole_region.base.size() {
            return Self::ALLOCATION_FAILURE;
        }
        let padded_size = size.wrapping_add(alignment).wrapping_sub((*this).page_size);
        let mut region = Self::free_list_find_region(this, padded_size);
        if region.is_null() {
            // In case we are out of space we might still fit an allocation without
            // padding and the result might still satisfy our alignment requirements.
            region = Self::free_list_find_region(this, size);
        }
        if region.is_null() {
            return Self::ALLOCATION_FAILURE;
        }
        if !is_aligned((*region).base.begin(), alignment) {
            let start = round_up_usize((*region).base.begin(), alignment as isize);
            if start.wrapping_add(size) > (*region).base.end() || start.wrapping_add(size) < start {
                return Self::ALLOCATION_FAILURE;
            }
            region = Self::split(this, region, start.wrapping_sub((*region).base.begin()));
        }
        if (*region).base.size() != size {
            Self::split(this, region, size);
        }
        // Mark region as used.
        Self::free_list_remove_region(this, region);
        RegionAllocatorRegion::set_state(region, RegionState::Allocated);
        (*region).base.begin()
    }

    /// Attempts to allocate a region of the given size and alignment at the
    /// specified address but fall back to allocating the region elsewhere if
    /// necessary.
    pub unsafe fn allocate_region_usize(this: *mut Self, hint: usize, size: usize, alignment: usize) -> usize {
        if size == 0 || size > (*this).whole_region.base.size() {
            return Self::ALLOCATION_FAILURE;
        }
        if hint != 0 && Self::contains(this, hint, size) {
            if Self::allocate_region_at(this, hint, size, RegionState::Allocated) {
                return hint;
            }
        }
        let address: usize = if alignment <= Self::page_size(this) {
            // TODO(chromium:1218005): Consider using randomized version here.
            Self::allocate_region(this, size, AllocationStrategy::FirstFit)
        } else {
            Self::allocate_aligned_region(this, size, alignment)
        };
        address
    }

    /// Decreases size of the previously allocated region at |address|, returns
    /// freed size. |new_size| must be |page_size|-aligned and
    /// less than or equal to current region's size. Setting new size to zero
    /// frees the region. |free_region| is as for free_region().
    pub unsafe fn trim_region(
        this: *mut Self,
        address: usize,
        new_size: usize,
        free_region: *mut AddressRegion,
    ) -> usize {
        if new_size > (*this).whole_region.base.size() {
            return 0;
        }
        let mut region_iter = Self::find_region(this, address);
        if eq_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(region_iter, SetRegionAllocatorRegionAddressEndOrder::end_mut(&raw mut (*this).all_regions))
        {
            return 0;
        }
        let mut region = *__tree_const_iterator::<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >::deref::<*mut RegionAllocatorRegion>(&raw const region_iter);
        if (*region).base.begin() != address || !RegionAllocatorRegion::is_allocated(region) {
            return 0;
        }
        // The region must not be in the free list.
        if new_size >= (*region).base.size() {
            return 0;
        }
        if new_size > 0 {
            region = Self::split(this, region, new_size);
            __tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::inc(&raw mut region_iter);
        }
        let size = (*region).base.size();
        RegionAllocatorRegion::set_state(region, RegionState::Free);
        // Merge current region with the surrounding ones if they are free.
        if (*region).base.end() != (*this).whole_region.base.end() {
            // There must be a range after the current one.
            let next_iter = next::<
                __tree_const_iterator<
                    *mut RegionAllocatorRegion,
                    *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                >,
            >(region_iter, 1);
            if RegionAllocatorRegion::is_free(*__tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::deref::<*mut RegionAllocatorRegion>(&raw const next_iter))
            {
                // |next| region object will be deleted during merge, remove it from
                // the free list.
                Self::free_list_remove_region(
                    this,
                    *__tree_const_iterator::<
                        *mut RegionAllocatorRegion,
                        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                    >::deref::<*mut RegionAllocatorRegion>(&raw const next_iter),
                );
                Self::merge(this, region_iter, next_iter);
            }
        }
        if new_size == 0 && (*region).base.begin() != (*this).whole_region.base.begin() {
            // There must be a range before the current one.
            let prev_iter = prev::<
                __tree_const_iterator<
                    *mut RegionAllocatorRegion,
                    *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                >,
            >(region_iter);
            if RegionAllocatorRegion::is_free(*__tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::deref::<*mut RegionAllocatorRegion>(&raw const prev_iter))
            {
                // |prev| region's size will change, we'll have to re-insert it into
                // the proper place of the free list.
                Self::free_list_remove_region(
                    this,
                    *__tree_const_iterator::<
                        *mut RegionAllocatorRegion,
                        *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                    >::deref::<*mut RegionAllocatorRegion>(&raw const prev_iter),
                );
                Self::merge(this, prev_iter, region_iter);
                // |prev| region becomes the current region.
                region_iter = prev_iter;
                region = *__tree_const_iterator::<
                    *mut RegionAllocatorRegion,
                    *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
                >::deref::<*mut RegionAllocatorRegion>(&raw const region_iter);
            }
        }
        Self::free_list_add_region(this, region);
        if !free_region.is_null() {
            *free_region = (*region).base;
        }
        size
    }

    /// Tries to grow the region at |address| to the size |new_size|. Returns true
    /// on success.
    pub unsafe fn try_grow_region(this: *mut Self, address: usize, new_size: usize) -> bool {
        if new_size == 0 || new_size > (*this).whole_region.base.size() {
            return false;
        }
        let region_iter = Self::find_region(this, address);
        if eq_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(region_iter, SetRegionAllocatorRegionAddressEndOrder::end_mut(&raw mut (*this).all_regions))
        {
            return false;
        }
        let region = *__tree_const_iterator::<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >::deref::<*mut RegionAllocatorRegion>(&raw const region_iter);
        if (*region).base.begin() != address || !RegionAllocatorRegion::is_allocated(region) {
            return false;
        }
        // The region must not be in the free list.
        if new_size <= (*region).base.size() {
            return false;
        }
        if !Self::allocate_region_at(
            this,
            (*region).base.end(),
            new_size.wrapping_sub((*region).base.size()),
            RegionState::Allocated,
        ) {
            return false;
        }
        let new_region_iter = next::<
            __tree_const_iterator<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >,
        >(region_iter, 1);
        Self::merge(this, region_iter, new_region_iter);
        true
    }

    /// If there is a used region starting at given address returns its size
    /// otherwise 0.
    pub unsafe fn check_region(this: *mut Self, address: usize) -> usize {
        let region_iter = Self::find_region(this, address);
        if eq_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(region_iter, SetRegionAllocatorRegionAddressEndOrder::end_mut(&raw mut (*this).all_regions))
        {
            return 0;
        }
        let region = *__tree_const_iterator::<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >::deref::<*mut RegionAllocatorRegion>(&raw const region_iter);
        if (*region).base.begin() != address || RegionAllocatorRegion::is_free(region) {
            return 0;
        }
        (*region).base.size()
    }

    /// Returns true if there are no pages allocated in given region.
    pub unsafe fn is_free(this: *mut Self, address: usize, size: usize) -> bool {
        check!(Self::contains(this, address, size), c"contains(address, size)");
        let region_iter = Self::find_region(this, address);
        if eq_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(region_iter, SetRegionAllocatorRegionAddressEndOrder::end_mut(&raw mut (*this).all_regions))
        {
            return true;
        }
        let region = *__tree_const_iterator::<
            *mut RegionAllocatorRegion,
            *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >::deref::<*mut RegionAllocatorRegion>(&raw const region_iter);
        RegionAllocatorRegion::is_free(region) && (*region).base.contains_with_size(address, size)
    }
}

pub unsafe fn region_state_to_string(state: RegionState) -> *const i8 {
    match state {
        RegionState::Free => c"free".as_ptr(),
        RegionState::Excluded => c"excluded".as_ptr(),
        RegionState::Allocated => c"used".as_ptr(),
    }
}

impl RegionAllocatorRegion {
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        let flags = ios_base::flags_with_fmtfl(
            rt::virtual_base::<ostream, ios_base>(os, -3),
            ios_base::HEX | ios_base::SHOWBASE,
        );
        ostream::shl_usize(
            print_str(
                ostream::shl_usize(
                    print_str(ostream::shl_usize(print_str(os, c"[".as_ptr()), (*this).base.begin()), c", ".as_ptr()),
                    (*this).base.end(),
                ),
                c"), size: ".as_ptr(),
            ),
            (*this).base.size(),
        );
        print_str(print_str(os, c", ".as_ptr()), region_state_to_string((*this).state));
        ios_base::flags_with_fmtfl(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
    }
}

impl RegionAllocator {
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        let flags = ios_base::flags_with_fmtfl(
            rt::virtual_base::<ostream, ios_base>(os, -3),
            ios_base::HEX | ios_base::SHOWBASE,
        );
        print_str(
            ostream::shl_usize(
                print_str(
                    ostream::shl_usize(print_str(os, c"RegionAllocator: [".as_ptr()), Self::begin(this)),
                    c", ".as_ptr(),
                ),
                Self::end(this),
            ),
            c")".as_ptr(),
        );
        ostream::shl_usize(print_str(os, c"\nsize: ".as_ptr()), Self::size(this));
        ostream::shl_usize(print_str(os, c"\nfree_size: ".as_ptr()), Self::free_size(this));
        ostream::shl_usize(print_str(os, c"\npage_size: ".as_ptr()), (*this).page_size);
        print_str(os, c"\nall regions: ".as_ptr());
        let mut begin = SetRegionAllocatorRegionAddressEndOrder::begin(&raw const (*this).all_regions);
        let end = SetRegionAllocatorRegionAddressEndOrder::end(&raw const (*this).all_regions);
        while ne_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(begin, end)
        {
            let region = *__tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::deref::<*mut RegionAllocatorRegion>(&raw const begin)
                as *const RegionAllocatorRegion;
            print_str(os, c"\n  ".as_ptr());
            RegionAllocatorRegion::print(region, os);
            __tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::inc(&raw mut begin);
        }
        print_str(os, c"\nfree regions: ".as_ptr());
        let mut begin_2 = SetRegionAllocatorRegionSizeAddressOrder::begin(&raw const (*this).free_regions);
        let end_2 = SetRegionAllocatorRegionSizeAddressOrder::end(&raw const (*this).free_regions);
        while ne_tree_const_iterator::<
            *mut RegionAllocatorRegion,
            __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
        >(begin_2, end_2)
        {
            let region = *__tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::deref::<*mut RegionAllocatorRegion>(&raw const begin_2)
                as *const RegionAllocatorRegion;
            print_str(os, c"\n  ".as_ptr());
            RegionAllocatorRegion::print(region, os);
            __tree_const_iterator::<
                *mut RegionAllocatorRegion,
                *mut __tree_node<*mut RegionAllocatorRegion, *mut RegionAllocatorRegion>,
            >::inc(&raw mut begin_2);
        }
        print_str(os, c"\n".as_ptr());
        ios_base::flags_with_fmtfl(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/region_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
