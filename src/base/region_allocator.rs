// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/region-allocator.cc, src/base/region-allocator.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__functional::function::__Cr_function_fn_bc47d;
use crate::lib::__iterator::next::__Cr_next_T_isize_28_3408b;
use crate::lib::__iterator::prev::__Cr_prev_T_41_11109;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __Cr_op_ne_T_T_76893, __tree_const_iterator_Region_ptr_f53d,
};
use crate::lib::ios::ios_base;
use crate::lib::set::{set_Region_ptr_AddressEndOrder, set_Region_ptr_SizeAddressOrder};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bits::IsPowerOfTwo_usize;
use crate::src::base::logging::{CmpGTImpl_usize_usize, CmpLTImpl_usize_usize, CmpNEImpl_usize_i32, V8_Fatal};
use crate::src::base::macros::{IsAligned_usize_usize, RoundUp_usize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;

/// If |free_size| < |region_size| * |kMaxLoadFactorForRandomization| stop trying
/// to randomize region allocation.
pub const kMaxLoadFactorForRandomization: f64 = 0.40;

/// Max number of attempts to allocate page at random address.
pub const kMaxRandomizationAttempts: i32 = 3;

impl RegionAllocator {
    pub unsafe fn ctor(this: *mut Self, memory_region_begin: usize, memory_region_size: usize, page_size: usize) {
        (*this).whole_region_ =
            RegionAllocator_Region::new(memory_region_begin, memory_region_size, region_allocator_region_state::kFree);
        (*this).region_size_in_pages_ = rt::div(Self::size(this), page_size);
        (*this).max_load_for_randomization_ =
            rt::f64_to_usize(Self::size(this) as f64 * kMaxLoadFactorForRandomization);
        (*this).free_size_ = 0;
        (*this).page_size_ = page_size;
        set_Region_ptr_AddressEndOrder::ctor(&raw mut (*this).all_regions_);
        set_Region_ptr_SizeAddressOrder::ctor(&raw mut (*this).free_regions_);
        (*this).on_split_ = __Cr_function_fn_bc47d::__Cr_new_b8ba6();
        (*this).on_merge_ = __Cr_function_fn_bc47d::__Cr_new_b8ba6();
        let _cmp = CmpLTImpl_usize_usize(Self::begin(this), Self::end(this));
        rt::check!(_cmp, V8_Fatal, c"begin() < end()");
        rt::check!(IsPowerOfTwo_usize((*this).page_size_), V8_Fatal, c"base::bits::IsPowerOfTwo(page_size_)");
        rt::check!(
            IsAligned_usize_usize(Self::size(this), (*this).page_size_),
            V8_Fatal,
            c"IsAligned(size(), page_size_)"
        );
        rt::check!(
            IsAligned_usize_usize(Self::begin(this), (*this).page_size_),
            V8_Fatal,
            c"IsAligned(begin(), page_size_)"
        );
        // Initial region.
        let region = rt::new_at(
            rt::operator_new(size_of::<RegionAllocator_Region>()) as *mut RegionAllocator_Region,
            (*this).whole_region_,
        );
        set_Region_ptr_AddressEndOrder::__Cr_insert_Region_ptr_ref_66372(
            &raw mut (*this).all_regions_,
            &raw const region,
        );
        Self::FreeListAddRegion(this, region);
    }

    pub unsafe fn dtor(this: *mut Self) {
        // TODO(chromium:1218005) either (D)CHECK that all allocated regions have
        // been freed again (and thus merged into a single region) or do that now.
        let mut begin_1 = set_Region_ptr_AddressEndOrder::__Cr_begin_23251::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw mut (*this).all_regions_);
        let end_1 = set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw mut (*this).all_regions_);
        while __Cr_op_ne_T_T_76893::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(begin_1, end_1)
        {
            let region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const begin_1);
            if !region.is_null() {
                rt::operator_delete(region as *mut rt::c_void);
            }
            __tree_const_iterator_Region_ptr_f53d::op_inc(&raw mut begin_1);
        }
        __Cr_function_fn_bc47d::__Cr_dtor_10098(&raw mut (*this).on_merge_);
        __Cr_function_fn_bc47d::__Cr_dtor_10098(&raw mut (*this).on_split_);
        set_Region_ptr_SizeAddressOrder::__Cr_dtor_573f9(&raw mut (*this).free_regions_);
        set_Region_ptr_AddressEndOrder::__Cr_dtor_573f9(&raw mut (*this).all_regions_);
    }

    /// Returns region containing given address or nullptr.
    pub unsafe fn FindRegion(this: *mut Self, address: usize) -> __tree_const_iterator_Region_ptr_f53d {
        if !(*this).whole_region_.base.contains(address) {
            return set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*this).all_regions_);
        }
        let mut key = RegionAllocator_Region::new(address, 0, region_allocator_region_state::kFree);
        let iter = set_Region_ptr_AddressEndOrder::upper_bound(&raw mut (*this).all_regions_, &&raw mut key);
        // Regions in |all_regions_| are compared by end() values and key's end()
        // points exactly to the address we are querying, so the upper_bound will
        // find the region whose |end()| is greater than the requested address.
        iter
    }

    /// Adds given region to the set of free regions.
    pub unsafe fn FreeListAddRegion(this: *mut Self, region: *mut RegionAllocator_Region) {
        (*this).free_size_ = (*this).free_size_.wrapping_add((*region).base.size());
        set_Region_ptr_SizeAddressOrder::__Cr_insert_Region_ptr_ref_e100e(
            &raw mut (*this).free_regions_,
            &raw const region,
        );
    }

    /// Finds best-fit free region for given size.
    pub unsafe fn FreeListFindRegion(this: *mut Self, size: usize) -> *mut RegionAllocator_Region {
        let mut key = RegionAllocator_Region::new(0, size, region_allocator_region_state::kFree);
        let iter =
            set_Region_ptr_SizeAddressOrder::lower_bound_Region_ptr_ref(&raw mut (*this).free_regions_, &&raw mut key);
        if __Cr_op_eq_T_T_750d1::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(
            iter,
            set_Region_ptr_SizeAddressOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*this).free_regions_),
        ) {
            std::ptr::null_mut::<RegionAllocator_Region>()
        } else {
            *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const iter)
        }
    }

    /// Finds largest free region for given size.
    pub unsafe fn FreeListFindLargestRegion(this: *const Self, size: usize) -> *mut RegionAllocator_Region {
        let mut region: *mut RegionAllocator_Region = std::ptr::null_mut::<RegionAllocator_Region>();
        let mut begin_1 = set_Region_ptr_SizeAddressOrder::__Cr_begin_const_c3da7::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw const (*this).free_regions_);
        let end_1 = set_Region_ptr_SizeAddressOrder::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw const (*this).free_regions_);
        while __Cr_op_ne_T_T_76893::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(begin_1, end_1)
        {
            'next: {
                let free_region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const begin_1);
                if (*free_region).base.size() < size {
                    break 'next;
                }
                if region.is_null() || (*free_region).base.size() > (*region).base.size() {
                    region = free_region;
                }
            }
            __tree_const_iterator_Region_ptr_f53d::op_inc(&raw mut begin_1);
        }
        region
    }

    pub unsafe fn GetLargestFreeRegionSize(this: *const Self) -> usize {
        let region = Self::FreeListFindLargestRegion(this, 0);
        if !region.is_null() { (*region).base.size() } else { 0 }
    }

    /// Removes given region from the set of free regions.
    pub unsafe fn FreeListRemoveRegion(this: *mut Self, region: *mut RegionAllocator_Region) {
        let iter =
            set_Region_ptr_SizeAddressOrder::find_Region_ptr_ref(&raw mut (*this).free_regions_, &raw const region);
        (*this).free_size_ = (*this).free_size_.wrapping_sub((*region).base.size());
        set_Region_ptr_SizeAddressOrder::__Cr_erase_T_56d1d::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw mut (*this).free_regions_, iter);
    }

    /// Splits given |region| into two: one of |new_size| size and a new one
    /// having the rest. The new region is returned.
    pub unsafe fn Split(
        this: *mut Self,
        region: *mut RegionAllocator_Region,
        new_size: usize,
    ) -> *mut RegionAllocator_Region {
        let _cmp = CmpNEImpl_usize_i32(new_size, 0);
        rt::check!(_cmp, V8_Fatal, c"new_size != 0");
        let _cmp = CmpGTImpl_usize_usize((*region).base.size(), new_size);
        rt::check!(_cmp, V8_Fatal, c"region->size() > new_size");
        if __Cr_function_fn_bc47d::to_bool(&raw const (*this).on_split_) {
            __Cr_function_fn_bc47d::__Cr_call_T_T_const_0e045(
                &raw const (*this).on_split_,
                (*region).base.begin(),
                new_size,
            );
        }
        // Create new region and put it to the lists after the |region|.
        let state = RegionAllocator_Region::state(region);
        let new_region = rt::new_at(
            rt::operator_new(size_of::<RegionAllocator_Region>()) as *mut RegionAllocator_Region,
            RegionAllocator_Region::new(
                (*region).base.begin().wrapping_add(new_size),
                (*region).base.size().wrapping_sub(new_size),
                state,
            ),
        );
        if state == region_allocator_region_state::kFree {
            // Remove region from the free list before updating it's size.
            Self::FreeListRemoveRegion(this, region);
        }
        AddressRegion::set_size(region as *mut AddressRegion, new_size);
        set_Region_ptr_AddressEndOrder::__Cr_insert_Region_ptr_ref_66372(
            &raw mut (*this).all_regions_,
            &raw const new_region,
        );
        if state == region_allocator_region_state::kFree {
            Self::FreeListAddRegion(this, region);
            Self::FreeListAddRegion(this, new_region);
        }
        new_region
    }

    /// For two coalescing regions merges |next| to |prev| and deletes |next|.
    pub unsafe fn Merge(
        this: *mut Self,
        prev_iter: __tree_const_iterator_Region_ptr_f53d,
        next_iter: __tree_const_iterator_Region_ptr_f53d,
    ) {
        let prev = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const prev_iter);
        let next = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const next_iter);
        if __Cr_function_fn_bc47d::to_bool(&raw const (*this).on_merge_) {
            __Cr_function_fn_bc47d::__Cr_call_T_T_const_0e045(
                &raw const (*this).on_merge_,
                (*prev).base.begin(),
                (*prev).base.size().wrapping_add((*next).base.size()),
            );
        }
        AddressRegion::set_size(prev as *mut AddressRegion, (*prev).base.size().wrapping_add((*next).base.size()));
        set_Region_ptr_AddressEndOrder::__Cr_erase_T_56d1d::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw mut (*this).all_regions_, next_iter); // prev_iter stays valid.
        // The |next| region must already not be in the free list.
        if !next.is_null() {
            rt::operator_delete(next as *mut rt::c_void);
        }
    }

    /// Allocates region of |size| (must be |page_size|-aligned). Returns
    /// the address of the region on success or kAllocationFailure.
    pub unsafe fn AllocateRegion(
        this: *mut Self,
        size: usize,
        allocation_strategy: RegionAllocator_AllocationStrategy,
    ) -> usize {
        if size == 0 || size > (*this).whole_region_.base.size() {
            return Self::kAllocationFailure;
        }
        let region: *mut RegionAllocator_Region =
            if allocation_strategy == region_allocator_allocation_strategy::kFirstFit {
                Self::FreeListFindRegion(this, size)
            } else {
                Self::FreeListFindLargestRegion(this, size)
            };
        if region.is_null() {
            return Self::kAllocationFailure;
        }
        if (*region).base.size() != size {
            Self::Split(this, region, size);
        }
        // Mark region as used.
        Self::FreeListRemoveRegion(this, region);
        RegionAllocator_Region::set_state(region, region_allocator_region_state::kAllocated);
        (*region).base.begin()
    }

    /// Same as above but tries to randomize the region displacement.
    pub unsafe fn AllocateRegion_RandomNumberGenerator_ptr(
        this: *mut Self,
        rng: *mut RandomNumberGenerator,
        size: usize,
    ) -> usize {
        if size == 0 || size > (*this).whole_region_.base.size() {
            return Self::kAllocationFailure;
        }
        if Self::free_size(this) >= (*this).max_load_for_randomization_ {
            // There is enough free space for trying to randomize the address.
            let mut random: usize = 0;
            for _ in 0..kMaxRandomizationAttempts {
                RandomNumberGenerator::NextBytes(rng, &raw mut random as *mut rt::c_void, size_of::<usize>());
                let random_offset = (*this).page_size_.wrapping_mul(rt::rem(random, (*this).region_size_in_pages_));
                let address = Self::begin(this).wrapping_add(random_offset);
                if Self::AllocateRegionAt(this, address, size, region_allocator_region_state::kAllocated) {
                    return address;
                }
            }
            // Fall back to free list allocation.
        }
        Self::AllocateRegion(this, size, region_allocator_allocation_strategy::kFirstFit)
    }

    /// Allocates region of |size| at |requested_address| if it's free. Both the
    /// address and the size must be |page_size|-aligned. On success returns
    /// true.
    /// This kind of allocation is supposed to be used during setup phase to mark
    /// certain regions as used or for randomizing regions displacement.
    /// By default regions are marked as used, but can also be allocated as
    /// RegionState::kExcluded to prevent the RegionAllocator from using that
    /// memory range, which is useful when reserving any area to remap shared
    /// memory into.
    pub unsafe fn AllocateRegionAt(
        this: *mut Self,
        requested_address: usize,
        size: usize,
        region_state: RegionAllocator_RegionState,
    ) -> bool {
        if size == 0 || size > (*this).whole_region_.base.size() {
            return false;
        }
        let requested_end = requested_address.wrapping_add(size);
        // Fail if the region would outgrow the total reservation or the addition
        // overflows.
        if requested_end > Self::end(this) || requested_end < requested_address {
            return false;
        }
        let region_iter = Self::FindRegion(this, requested_address);
        if __Cr_op_eq_T_T_750d1::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(
            region_iter,
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*this).all_regions_),
        ) {
            return false;
        }
        let mut region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const region_iter);
        if !RegionAllocator_Region::is_free(region) || (*region).base.end() < requested_end {
            return false;
        }
        // Found free region that includes the requested one.
        if (*region).base.begin() != requested_address {
            // Split the region at the |requested_address| boundary.
            let new_size = requested_address.wrapping_sub((*region).base.begin());
            region = Self::Split(this, region, new_size);
        }
        if (*region).base.end() != requested_end {
            // Split the region at the |requested_end| boundary.
            Self::Split(this, region, size);
        }
        // Mark region as used.
        Self::FreeListRemoveRegion(this, region);
        RegionAllocator_Region::set_state(region, region_state);
        true
    }

    /// Allocates a region of |size| aligned to |alignment|. The size and alignment
    /// must be a multiple of |page_size|. Returns the address of the region on
    /// success or kAllocationFailure.
    pub unsafe fn AllocateAlignedRegion(this: *mut Self, size: usize, alignment: usize) -> usize {
        if size == 0 || size > (*this).whole_region_.base.size() {
            return Self::kAllocationFailure;
        }
        let padded_size = size.wrapping_add(alignment).wrapping_sub((*this).page_size_);
        let mut region = Self::FreeListFindRegion(this, padded_size);
        if region.is_null() {
            // In case we are out of space we might still fit an allocation without
            // padding and the result might still satisfy our alignment requirements.
            region = Self::FreeListFindRegion(this, size);
        }
        if region.is_null() {
            return Self::kAllocationFailure;
        }
        if !IsAligned_usize_usize((*region).base.begin(), alignment) {
            let start = RoundUp_usize((*region).base.begin(), alignment as isize);
            if start.wrapping_add(size) > (*region).base.end() || start.wrapping_add(size) < start {
                return Self::kAllocationFailure;
            }
            region = Self::Split(this, region, start.wrapping_sub((*region).base.begin()));
        }
        if (*region).base.size() != size {
            Self::Split(this, region, size);
        }
        // Mark region as used.
        Self::FreeListRemoveRegion(this, region);
        RegionAllocator_Region::set_state(region, region_allocator_region_state::kAllocated);
        (*region).base.begin()
    }

    /// Attempts to allocate a region of the given size and alignment at the
    /// specified address but fall back to allocating the region elsewhere if
    /// necessary.
    pub unsafe fn AllocateRegion_usize(this: *mut Self, hint: usize, size: usize, alignment: usize) -> usize {
        if size == 0 || size > (*this).whole_region_.base.size() {
            return Self::kAllocationFailure;
        }
        if hint != 0 && Self::contains(this, hint, size) {
            if Self::AllocateRegionAt(this, hint, size, region_allocator_region_state::kAllocated) {
                return hint;
            }
        }
        let address: usize = if alignment <= Self::page_size(this) {
            // TODO(chromium:1218005): Consider using randomized version here.
            Self::AllocateRegion(this, size, region_allocator_allocation_strategy::kFirstFit)
        } else {
            Self::AllocateAlignedRegion(this, size, alignment)
        };
        address
    }

    /// Decreases size of the previously allocated region at |address|, returns
    /// freed size. |new_size| must be |page_size|-aligned and
    /// less than or equal to current region's size. Setting new size to zero
    /// frees the region. |free_region| is as for FreeRegion().
    pub unsafe fn TrimRegion(
        this: *mut Self,
        address: usize,
        new_size: usize,
        free_region: *mut AddressRegion,
    ) -> usize {
        if new_size > (*this).whole_region_.base.size() {
            return 0;
        }
        let mut region_iter = Self::FindRegion(this, address);
        if __Cr_op_eq_T_T_750d1::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(
            region_iter,
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*this).all_regions_),
        ) {
            return 0;
        }
        let mut region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const region_iter);
        if (*region).base.begin() != address || !RegionAllocator_Region::is_allocated(region) {
            return 0;
        }
        // The region must not be in the free list.
        if new_size >= (*region).base.size() {
            return 0;
        }
        if new_size > 0 {
            region = Self::Split(this, region, new_size);
            __tree_const_iterator_Region_ptr_f53d::op_inc(&raw mut region_iter);
        }
        let size = (*region).base.size();
        RegionAllocator_Region::set_state(region, region_allocator_region_state::kFree);
        // Merge current region with the surrounding ones if they are free.
        if (*region).base.end() != (*this).whole_region_.base.end() {
            // There must be a range after the current one.
            let next_iter = __Cr_next_T_isize_28_3408b::<
                *mut RegionAllocator_Region,
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(region_iter, 1);
            if RegionAllocator_Region::is_free(*__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(
                &raw const next_iter,
            )) {
                // |next| region object will be deleted during merge, remove it from
                // the free list.
                Self::FreeListRemoveRegion(
                    this,
                    *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const next_iter),
                );
                Self::Merge(this, region_iter, next_iter);
            }
        }
        if new_size == 0 && (*region).base.begin() != (*this).whole_region_.base.begin() {
            // There must be a range before the current one.
            let prev_iter = __Cr_prev_T_41_11109::<*mut RegionAllocator_Region>(region_iter);
            if RegionAllocator_Region::is_free(*__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(
                &raw const prev_iter,
            )) {
                // |prev| region's size will change, we'll have to re-insert it into
                // the proper place of the free list.
                Self::FreeListRemoveRegion(
                    this,
                    *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const prev_iter),
                );
                Self::Merge(this, prev_iter, region_iter);
                // |prev| region becomes the current region.
                region_iter = prev_iter;
                region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const region_iter);
            }
        }
        Self::FreeListAddRegion(this, region);
        if !free_region.is_null() {
            *free_region = (*region).base;
        }
        size
    }

    /// Tries to grow the region at |address| to the size |new_size|. Returns true
    /// on success.
    pub unsafe fn TryGrowRegion(this: *mut Self, address: usize, new_size: usize) -> bool {
        if new_size == 0 || new_size > (*this).whole_region_.base.size() {
            return false;
        }
        let region_iter = Self::FindRegion(this, address);
        if __Cr_op_eq_T_T_750d1::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(
            region_iter,
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*this).all_regions_),
        ) {
            return false;
        }
        let region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const region_iter);
        if (*region).base.begin() != address || !RegionAllocator_Region::is_allocated(region) {
            return false;
        }
        // The region must not be in the free list.
        if new_size <= (*region).base.size() {
            return false;
        }
        if !Self::AllocateRegionAt(
            this,
            (*region).base.end(),
            new_size.wrapping_sub((*region).base.size()),
            region_allocator_region_state::kAllocated,
        ) {
            return false;
        }
        let new_region_iter = __Cr_next_T_isize_28_3408b::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(region_iter, 1);
        Self::Merge(this, region_iter, new_region_iter);
        true
    }

    /// If there is a used region starting at given address returns its size
    /// otherwise 0.
    pub unsafe fn CheckRegion(this: *mut Self, address: usize) -> usize {
        let region_iter = Self::FindRegion(this, address);
        if __Cr_op_eq_T_T_750d1::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(
            region_iter,
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*this).all_regions_),
        ) {
            return 0;
        }
        let region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const region_iter);
        if (*region).base.begin() != address || RegionAllocator_Region::is_free(region) {
            return 0;
        }
        (*region).base.size()
    }

    /// Returns true if there are no pages allocated in given region.
    pub unsafe fn IsFree(this: *mut Self, address: usize, size: usize) -> bool {
        rt::check!(Self::contains(this, address, size), V8_Fatal, c"contains(address, size)");
        let region_iter = Self::FindRegion(this, address);
        if __Cr_op_eq_T_T_750d1::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(
            region_iter,
            set_Region_ptr_AddressEndOrder::__Cr_end_f4c17::<
                __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
            >(&raw mut (*this).all_regions_),
        ) {
            return true;
        }
        let region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const region_iter);
        RegionAllocator_Region::is_free(region) && (*region).base.contains_usize(address, size)
    }
}

pub unsafe fn RegionStateToString(state: RegionAllocator_RegionState) -> *const i8 {
    match state {
        region_allocator_region_state::kFree => c"free".as_ptr(),
        region_allocator_region_state::kExcluded => c"excluded".as_ptr(),
        region_allocator_region_state::kAllocated => c"used".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

impl RegionAllocator_Region {
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        let flags = ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), ios_base::hex | ios_base::showbase);
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), (*this).base.begin()),
                        c", ".as_ptr(),
                    ),
                    (*this).base.end(),
                ),
                c"), size: ".as_ptr(),
            ),
            (*this).base.size(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
            RegionStateToString((*this).state_),
        );
        ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
    }
}

impl RegionAllocator {
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        let flags = ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), ios_base::hex | ios_base::showbase);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(os, c"RegionAllocator: [".as_ptr()),
                        Self::begin(this),
                    ),
                    c", ".as_ptr(),
                ),
                Self::end(this),
            ),
            c")".as_ptr(),
        );
        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"\nsize: ".as_ptr()), Self::size(this));
        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"\nfree_size: ".as_ptr()), Self::free_size(this));
        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"\npage_size: ".as_ptr()), (*this).page_size_);
        op_shl_char_traits_i8_i8_ptr(os, c"\nall regions: ".as_ptr());
        let mut begin_1 = set_Region_ptr_AddressEndOrder::__Cr_begin_const_c3da7::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw const (*this).all_regions_);
        let end_1 = set_Region_ptr_AddressEndOrder::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw const (*this).all_regions_);
        while __Cr_op_ne_T_T_76893::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(begin_1, end_1)
        {
            let region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const begin_1)
                as *const RegionAllocator_Region;
            op_shl_char_traits_i8_i8_ptr(os, c"\n  ".as_ptr());
            RegionAllocator_Region::Print(region, os);
            __tree_const_iterator_Region_ptr_f53d::op_inc(&raw mut begin_1);
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\nfree regions: ".as_ptr());
        let mut begin_2 = set_Region_ptr_SizeAddressOrder::__Cr_begin_const_c3da7::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw const (*this).free_regions_);
        let end_2 = set_Region_ptr_SizeAddressOrder::__Cr_end_const_3a711::<
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(&raw const (*this).free_regions_);
        while __Cr_op_ne_T_T_76893::<
            *mut RegionAllocator_Region,
            __Cr___tree_node_c55ed<*mut RegionAllocator_Region, *mut RegionAllocator_Region>,
        >(begin_2, end_2)
        {
            let region = *__tree_const_iterator_Region_ptr_f53d::__Cr_op_deref_const_5e1ef(&raw const begin_2)
                as *const RegionAllocator_Region;
            op_shl_char_traits_i8_i8_ptr(os, c"\n  ".as_ptr());
            RegionAllocator_Region::Print(region, os);
            __tree_const_iterator_Region_ptr_f53d::op_inc(&raw mut begin_2);
        }
        op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr());
        ios_base::flags(rt::virtual_base::<ostream, ios_base>(os, -3), flags);
    }
}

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
    pub whole_region_: RegionAllocator_Region,
    /// Number of |page_size_| in the whole region.
    pub region_size_in_pages_: usize,
    /// If the free size is less than this value - stop trying to randomize the
    /// allocation addresses.
    pub max_load_for_randomization_: usize,
    /// Size of all free regions.
    pub free_size_: usize,
    /// Minimum region size. Must be a pow of 2.
    pub page_size_: usize,
    pub all_regions_: set_Region_ptr_AddressEndOrder,
    /// Free regions ordered by sizes and addresses.
    pub free_regions_: set_Region_ptr_SizeAddressOrder,
    /// Callbacks called when regions are split or merged.
    pub on_split_: __Cr_function_fn_bc47d,
    pub on_merge_: __Cr_function_fn_bc47d,
}

impl rt::Destroy for RegionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegionAllocator) { RegionAllocator::dtor(this) }
}

impl RegionAllocator {
    pub const kAllocationFailure: usize = usize::MAX;
}

pub type RegionAllocator_RegionState = i32;
pub mod region_allocator_region_state {
    /// The region can be allocated from.
    pub const kFree: i32 = 0;
    /// The region has been carved out of the wider area and is not allocatable.
    pub const kExcluded: i32 = 1;
    /// The region has been allocated and is managed by a RegionAllocator.
    pub const kAllocated: i32 = 2;
}

pub type RegionAllocator_AllocationStrategy = i32;
pub mod region_allocator_allocation_strategy {
    /// Allocates in the first large enough free region.
    pub const kFirstFit: i32 = 0;
    /// Allocates in the largest free region.
    pub const kLargestFit: i32 = 1;
}

impl RegionAllocator {
    /// Frees region at given |address|, returns the size of the region.
    /// There must be a used region starting at given address otherwise nothing
    /// will be freed and 0 will be returned.
    /// If |free_region| is given, it receives the free region that the freed
    /// region became part of, after merging with any free neighbours.
    #[inline]
    pub unsafe fn FreeRegion(this: *mut Self, address: usize, free_region: *mut AddressRegion) -> usize {
        Self::TrimRegion(this, address, 0, free_region)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> usize { (*this).whole_region_.base.begin() }

    #[inline]
    pub unsafe fn end(this: *const Self) -> usize { (*this).whole_region_.base.end() }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).whole_region_.base.size() }

    #[inline]
    pub unsafe fn contains(this: *const Self, address: usize, size: usize) -> bool {
        (*this).whole_region_.base.contains_usize(address, size)
    }

    /// Total size of not yet acquired regions.
    #[inline]
    pub unsafe fn free_size(this: *const Self) -> usize { (*this).free_size_ }

    /// The alignment of the allocated region's addresses and granularity of
    /// the allocated region's sizes.
    #[inline]
    pub unsafe fn page_size(this: *const Self) -> usize { (*this).page_size_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocator_Region {
    pub base: AddressRegion,
    pub state_: RegionAllocator_RegionState,
}

impl RegionAllocator_Region {
    #[inline]
    pub unsafe fn new(address: usize, size: usize, state: RegionAllocator_RegionState) -> Self {
        Self { base: AddressRegion::new_usize(address, size), state_: state }
    }

    #[inline]
    pub unsafe fn is_free(this: *const Self) -> bool { (*this).state_ == region_allocator_region_state::kFree }

    #[inline]
    pub unsafe fn is_allocated(this: *const Self) -> bool {
        (*this).state_ == region_allocator_region_state::kAllocated
    }

    #[inline]
    pub unsafe fn is_excluded(this: *const Self) -> bool { (*this).state_ == region_allocator_region_state::kExcluded }

    #[inline]
    pub unsafe fn state(this: *mut Self) -> RegionAllocator_RegionState { (*this).state_ }

    #[inline]
    pub unsafe fn set_state(this: *mut Self, state: RegionAllocator_RegionState) { (*this).state_ = state; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocator_AddressEndOrder {
    pub _empty: u8,
}

impl RegionAllocator_AddressEndOrder {
    #[inline]
    pub unsafe fn call(self, a: *const RegionAllocator_Region, b: *const RegionAllocator_Region) -> bool {
        (*a).base.end() < (*b).base.end()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegionAllocator_SizeAddressOrder {
    pub _empty: u8,
}

impl RegionAllocator_SizeAddressOrder {
    #[inline]
    pub unsafe fn call(self, a: *const RegionAllocator_Region, b: *const RegionAllocator_Region) -> bool {
        if (*a).base.size() != (*b).base.size() {
            return (*a).base.size() < (*b).base.size();
        }
        (*a).base.begin() < (*b).base.begin()
    }
}
