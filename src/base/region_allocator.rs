// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/region-allocator.cc, src/base/region-allocator.h

use crate::lib::functional::{__policy_storage, function_5};
use crate::lib::ios::ios_base;
use crate::lib::iterator::{next, prev};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::set::{SetRegionAllocatorRegionAddressEndOrder, SetRegionAllocatorRegionSizeAddressOrder};
use crate::lib::tree::{__tree_const_iterator, __tree_node, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bits::is_power_of_two_usize;
use crate::src::base::logging::{check, check_gt, check_lt, cmp_ne_impl_usize, v8_fatal};
use crate::src::base::macros::{is_aligned, round_up_usize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(RegionAllocatorRegion, base: AddressRegion);

impl RegionAllocatorRegion {
    #[inline]
    pub unsafe fn new(address: usize, size: usize, state: RegionState) -> Self {
        Self { base: AddressRegion::with_address(address, size), state }
    }

    #[inline]
    pub unsafe fn is_free(&self) -> bool { matches!(self.state, RegionState::Free) }

    #[inline]
    pub unsafe fn is_allocated(&self) -> bool { matches!(self.state, RegionState::Allocated) }

    #[inline]
    pub unsafe fn is_excluded(&self) -> bool { matches!(self.state, RegionState::Excluded) }

    #[inline]
    pub unsafe fn state(&self) -> RegionState { self.state }

    #[inline]
    pub unsafe fn set_state(&self, state: RegionState) { self.m().state = state; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressEndOrder {
    pub _empty: u8,
}

impl AddressEndOrder {
    #[inline]
    pub unsafe fn call(self, a: Ptr<RegionAllocatorRegion>, b: Ptr<RegionAllocatorRegion>) -> bool { a.end() < b.end() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SizeAddressOrder {
    pub _empty: u8,
}

impl SizeAddressOrder {
    #[inline]
    pub unsafe fn call(self, a: Ptr<RegionAllocatorRegion>, b: Ptr<RegionAllocatorRegion>) -> bool {
        if a.size() != b.size() {
            return a.size() < b.size();
        }
        a.begin() < b.begin()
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
    pub unsafe fn free_region(&self, address: usize, free_region: Ptr<AddressRegion>) -> usize {
        self.trim_region(address, 0, free_region)
    }

    #[inline]
    pub unsafe fn begin(&self) -> usize { self.whole_region.begin() }

    #[inline]
    pub unsafe fn end(&self) -> usize { self.whole_region.end() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.whole_region.size() }

    #[inline]
    pub unsafe fn contains(&self, address: usize, size: usize) -> bool {
        self.whole_region.contains_with_size(address, size)
    }

    /// Total size of not yet acquired regions.
    #[inline]
    pub unsafe fn free_size(&self) -> usize { self.free_size }

    /// The alignment of the allocated region's addresses and granularity of
    /// the allocated region's sizes.
    #[inline]
    pub unsafe fn page_size(&self) -> usize { self.page_size }
}

impl rt::Destroy for RegionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegionAllocator) { RegionAllocator::destroy(&*this) }
}

/// If |free_size| < |region_size| * |MAX_LOAD_FACTOR_FOR_RANDOMIZATION| stop trying
/// to randomize region allocation.
pub const MAX_LOAD_FACTOR_FOR_RANDOMIZATION: f64 = 0.40;

/// Max number of attempts to allocate page at random address.
pub const MAX_RANDOMIZATION_ATTEMPTS: i32 = 3;

impl RegionAllocator {
    pub unsafe fn construct(&self, memory_region_begin: usize, memory_region_size: usize, page_size: usize) {
        self.m().whole_region = RegionAllocatorRegion::new(memory_region_begin, memory_region_size, RegionState::Free);
        self.m().region_size_in_pages = rt::div(self.size(), page_size);
        self.m().max_load_for_randomization = rt::f64_to_usize(self.size() as f64 * MAX_LOAD_FACTOR_FOR_RANDOMIZATION);
        self.m().free_size = 0;
        self.m().page_size = page_size;
        self.all_regions.construct();
        self.free_regions.construct();
        self.m().on_split = function_5::<*const __policy_storage, usize, usize>::new();
        self.m().on_merge = function_5::<*const __policy_storage, usize, usize>::new();
        check_lt!(self.begin(), self.end(), c"begin() < end()");
        check!(is_power_of_two_usize(self.page_size), c"base::bits::IsPowerOfTwo(page_size_)");
        check!(is_aligned(self.size(), self.page_size), c"IsAligned(size(), page_size_)");
        check!(is_aligned(self.begin(), self.page_size), c"IsAligned(begin(), page_size_)");
        // Initial region.
        let region = rt::new_at(
            rt::operator_new(size_of::<RegionAllocatorRegion>()).cast::<RegionAllocatorRegion>(),
            self.whole_region,
        );
        self.all_regions.insert_copy_2(region.p());
        self.free_list_add_region(region);
    }

    pub unsafe fn destroy(&self) {
        // TODO(chromium:1218005) either (D)CHECK that all allocated regions have
        // been freed again (and thus merged into a single region) or do that now.
        let begin = self.all_regions.begin_mut();
        let end = self.all_regions.end_mut();
        while ne_tree_const_iterator(begin, end) {
            let region = *begin.deref();
            if !region.is_null() {
                rt::operator_delete(region.cast::<rt::c_void>());
            }
            begin.inc();
        }
        self.on_merge.destroy();
        self.on_split.destroy();
        self.free_regions.destroy();
        self.all_regions.destroy();
    }

    /// Returns region containing given address or nullptr.
    pub unsafe fn find_region(
        &self,
        address: usize,
    ) -> __tree_const_iterator<
        Ptr<RegionAllocatorRegion>,
        Ptr<__tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>,
    > {
        if !self.whole_region.contains(address) {
            return self.all_regions.end_mut();
        }
        let mut key = RegionAllocatorRegion::new(address, 0, RegionState::Free);
        let iter = self.all_regions.upper_bound(Ptr::to(&mut key.p()));
        // Regions in |all_regions| are compared by end() values and key's end()
        // points exactly to the address we are querying, so the upper_bound will
        // find the region whose |end()| is greater than the requested address.
        // DCHECK_NE(iter, all_regions.end());
        // DCHECK((*iter)->contains(address));
        iter
    }

    /// Adds given region to the set of free regions.
    pub unsafe fn free_list_add_region(&self, region: Ptr<RegionAllocatorRegion>) {
        self.m().free_size = self.free_size.wrapping_add(region.size());
        self.free_regions.insert_copy_2(region.p());
    }

    /// Finds best-fit free region for given size.
    pub unsafe fn free_list_find_region(&self, size: usize) -> Ptr<RegionAllocatorRegion> {
        let mut key = RegionAllocatorRegion::new(0, size, RegionState::Free);
        let iter = self.free_regions.lower_bound(Ptr::to(&mut key.p()));
        if eq_tree_const_iterator(iter, self.free_regions.end_mut()) { Ptr::null() } else { *iter.deref() }
    }

    /// Finds largest free region for given size.
    pub unsafe fn free_list_find_largest_region(&self, size: usize) -> Ptr<RegionAllocatorRegion> {
        let mut region: Ptr<RegionAllocatorRegion> = Ptr::null();
        let begin = self.free_regions.begin();
        let end = self.free_regions.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let free_region = *begin.deref();
                if free_region.size() < size {
                    break 'next;
                }
                if region.is_null() || free_region.size() > region.size() {
                    region = free_region;
                }
            }
            begin.inc();
        }
        region
    }

    pub unsafe fn get_largest_free_region_size(&self) -> usize {
        let region = self.free_list_find_largest_region(0);
        if !region.is_null() { region.size() } else { 0 }
    }

    /// Removes given region from the set of free regions.
    pub unsafe fn free_list_remove_region(&self, region: Ptr<RegionAllocatorRegion>) {
        rt::dcheck!(region.is_free());
        let iter = self.free_regions.find_mut(region.p());
        // DCHECK_NE(iter, free_regions.end());
        // DCHECK_EQ(region, *iter);
        rt::dcheck!(region.base.size() <= self.free_size);
        self.m().free_size = self.free_size.wrapping_sub(region.size());
        self.free_regions.erase(iter);
    }

    /// Splits given |region| into two: one of |new_size| size and a new one
    /// having the rest. The new region is returned.
    pub unsafe fn split(&self, region: Ptr<RegionAllocatorRegion>, new_size: usize) -> Ptr<RegionAllocatorRegion> {
        rt::dcheck!(is_aligned(new_size, self.page_size));
        let _cmp = cmp_ne_impl_usize(new_size, 0);
        rt::check!(_cmp, v8_fatal, c"new_size != 0");
        check_gt!(region.size(), new_size, c"region->size() > new_size");
        if self.on_split.to_bool() {
            self.on_split.call(region.begin(), new_size);
        }
        // Create new region and put it to the lists after the |region|.
        rt::dcheck!(!region.is_excluded());
        let state = region.state();
        let new_region = rt::new_at(
            rt::operator_new(size_of::<RegionAllocatorRegion>()).cast::<RegionAllocatorRegion>(),
            RegionAllocatorRegion::new(
                region.begin().wrapping_add(new_size),
                region.size().wrapping_sub(new_size),
                state,
            ),
        );
        if matches!(state, RegionState::Free) {
            // Remove region from the free list before updating it's size.
            self.free_list_remove_region(region);
        }
        region.set_size(new_size);
        self.all_regions.insert_copy_2(new_region.p());
        if matches!(state, RegionState::Free) {
            self.free_list_add_region(region);
            self.free_list_add_region(new_region);
        }
        new_region
    }

    /// For two coalescing regions merges |next| to |prev| and deletes |next|.
    pub unsafe fn merge(
        &self,
        prev_iter: __tree_const_iterator<
            Ptr<RegionAllocatorRegion>,
            Ptr<__tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>,
        >,
        next_iter: __tree_const_iterator<
            Ptr<RegionAllocatorRegion>,
            Ptr<__tree_node<Ptr<RegionAllocatorRegion>, Ptr<RegionAllocatorRegion>>>,
        >,
    ) {
        let prev = *prev_iter.deref();
        let next = *next_iter.deref();
        rt::dcheck!(prev.base.end() == next.base.begin());
        if self.on_merge.to_bool() {
            self.on_merge.call(prev.begin(), prev.size().wrapping_add(next.size()));
        }
        prev.set_size(prev.size().wrapping_add(next.size()));
        self.all_regions.erase(next_iter); // prev_iter stays valid.
        // The |next| region must already not be in the free list.
        // DCHECK_EQ(free_regions.find(next), free_regions.end());
        if !next.is_null() {
            rt::operator_delete(next.cast::<rt::c_void>());
        }
    }

    /// Allocates region of |size| (must be |page_size|-aligned). Returns
    /// the address of the region on success or ALLOCATION_FAILURE.
    pub unsafe fn allocate_region(&self, size: usize, allocation_strategy: AllocationStrategy) -> usize {
        if size == 0 || size > self.whole_region.size() {
            return Self::ALLOCATION_FAILURE;
        }
        let region: Ptr<RegionAllocatorRegion> = if matches!(allocation_strategy, AllocationStrategy::FirstFit) {
            self.free_list_find_region(size)
        } else {
            self.free_list_find_largest_region(size)
        };
        if region.is_null() {
            return Self::ALLOCATION_FAILURE;
        }
        if region.size() != size {
            self.split(region, size);
        }
        rt::dcheck!(is_aligned(region.base.begin(), self.page_size));
        rt::dcheck!(region.base.size() == size);
        // Mark region as used.
        self.free_list_remove_region(region);
        region.set_state(RegionState::Allocated);
        region.begin()
    }

    /// Same as above but tries to randomize the region displacement.
    pub unsafe fn allocate_region_random_number_generator(
        &self,
        rng: Ptr<RandomNumberGenerator>,
        size: usize,
    ) -> usize {
        if size == 0 || size > self.whole_region.size() {
            return Self::ALLOCATION_FAILURE;
        }
        if self.free_size() >= self.max_load_for_randomization {
            // There is enough free space for trying to randomize the address.
            let mut random: usize = 0;
            for _ in 0..MAX_RANDOMIZATION_ATTEMPTS {
                rng.next_bytes(random.p().cast(), size_of::<usize>());
                let random_offset = self.page_size.wrapping_mul(rt::rem(random, self.region_size_in_pages));
                let address = self.begin().wrapping_add(random_offset);
                if self.allocate_region_at(address, size, RegionState::Allocated) {
                    return address;
                }
            }
            // Fall back to free list allocation.
        }
        self.allocate_region(size, AllocationStrategy::FirstFit)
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
    pub unsafe fn allocate_region_at(&self, requested_address: usize, size: usize, region_state: RegionState) -> bool {
        if size == 0 || size > self.whole_region.size() {
            return false;
        }
        rt::dcheck!(is_aligned(requested_address, self.page_size));
        rt::dcheck!(is_aligned(size, self.page_size));
        rt::dcheck!(!matches!(region_state, RegionState::Free));
        let requested_end = requested_address.wrapping_add(size);
        // Fail if the region would outgrow the total reservation or the addition
        // overflows.
        if requested_end > self.end() || requested_end < requested_address {
            return false;
        }
        rt::dcheck!(requested_end <= self.end());
        let region_iter = self.find_region(requested_address);
        if eq_tree_const_iterator(region_iter, self.all_regions.end_mut()) {
            return false;
        }
        let mut region = *region_iter.deref();
        if !region.is_free() || region.end() < requested_end {
            return false;
        }
        // Found free region that includes the requested one.
        if region.begin() != requested_address {
            // Split the region at the |requested_address| boundary.
            let new_size = requested_address.wrapping_sub(region.begin());
            rt::dcheck!(is_aligned(new_size, self.page_size));
            region = self.split(region, new_size);
        }
        if region.end() != requested_end {
            // Split the region at the |requested_end| boundary.
            self.split(region, size);
        }
        rt::dcheck!(region.base.begin() == requested_address);
        rt::dcheck!(region.base.size() == size);
        // Mark region as used.
        self.free_list_remove_region(region);
        region.set_state(region_state);
        true
    }

    /// Allocates a region of |size| aligned to |alignment|. The size and alignment
    /// must be a multiple of |page_size|. Returns the address of the region on
    /// success or ALLOCATION_FAILURE.
    pub unsafe fn allocate_aligned_region(&self, size: usize, alignment: usize) -> usize {
        if size == 0 || size > self.whole_region.size() {
            return Self::ALLOCATION_FAILURE;
        }
        rt::dcheck!(is_aligned(size, self.page_size));
        rt::dcheck!(is_aligned(alignment, self.page_size));
        rt::dcheck!(alignment >= self.page_size);
        let padded_size = size.wrapping_add(alignment).wrapping_sub(self.page_size);
        let mut region = self.free_list_find_region(padded_size);
        if region.is_null() {
            // In case we are out of space we might still fit an allocation without
            // padding and the result might still satisfy our alignment requirements.
            region = self.free_list_find_region(size);
        }
        if region.is_null() {
            return Self::ALLOCATION_FAILURE;
        }
        if !is_aligned(region.begin(), alignment) {
            let start = round_up_usize(region.begin(), alignment as isize);
            if start.wrapping_add(size) > region.end() || start.wrapping_add(size) < start {
                return Self::ALLOCATION_FAILURE;
            }
            region = self.split(region, start.wrapping_sub(region.begin()));
            rt::dcheck!(region.base.begin() == start);
            rt::dcheck!(is_aligned(region.base.begin(), alignment));
        }
        if region.size() != size {
            self.split(region, size);
        }
        rt::dcheck!(is_aligned(region.base.begin(), alignment));
        rt::dcheck!(region.base.size() == size);
        // Mark region as used.
        self.free_list_remove_region(region);
        region.set_state(RegionState::Allocated);
        region.begin()
    }

    /// Attempts to allocate a region of the given size and alignment at the
    /// specified address but fall back to allocating the region elsewhere if
    /// necessary.
    pub unsafe fn allocate_region_usize(&self, hint: usize, size: usize, alignment: usize) -> usize {
        if size == 0 || size > self.whole_region.size() {
            return Self::ALLOCATION_FAILURE;
        }
        rt::dcheck!(is_aligned(alignment, self.page_size()));
        rt::dcheck!(is_aligned(hint, alignment));
        if hint != 0 && self.contains(hint, size) {
            if self.allocate_region_at(hint, size, RegionState::Allocated) {
                return hint;
            }
        }
        let address: usize = if alignment <= self.page_size() {
            // TODO(chromium:1218005): Consider using randomized version here.
            self.allocate_region(size, AllocationStrategy::FirstFit)
        } else {
            self.allocate_aligned_region(size, alignment)
        };
        address
    }

    /// Decreases size of the previously allocated region at |address|, returns
    /// freed size. |new_size| must be |page_size|-aligned and
    /// less than or equal to current region's size. Setting new size to zero
    /// frees the region. |free_region| is as for free_region().
    pub unsafe fn trim_region(&self, address: usize, new_size: usize, free_region: Ptr<AddressRegion>) -> usize {
        if new_size > self.whole_region.size() {
            return 0;
        }
        rt::dcheck!(is_aligned(new_size, self.page_size));
        let mut region_iter = self.find_region(address);
        if eq_tree_const_iterator(region_iter, self.all_regions.end_mut()) {
            return 0;
        }
        let mut region = *region_iter.deref();
        if region.begin() != address || !region.is_allocated() {
            return 0;
        }
        // The region must not be in the free list.
        // DCHECK_EQ(free_regions.find(*region_iter), free_regions.end());
        if new_size >= region.size() {
            return 0;
        }
        if new_size > 0 {
            region = self.split(region, new_size);
            region_iter.inc();
        }
        let size = region.size();
        region.set_state(RegionState::Free);
        // Merge current region with the surrounding ones if they are free.
        if region.end() != self.whole_region.end() {
            // There must be a range after the current one.
            let next_iter = next(region_iter, 1);
            // DCHECK_NE(next_iter, all_regions.end());
            if (*next_iter.deref()).is_free() {
                // |next| region object will be deleted during merge, remove it from
                // the free list.
                self.free_list_remove_region(*next_iter.deref());
                self.merge(region_iter, next_iter);
            }
        }
        if new_size == 0 && region.begin() != self.whole_region.begin() {
            // There must be a range before the current one.
            let prev_iter = prev(region_iter);
            // DCHECK_NE(prev_iter, all_regions.end());
            if (*prev_iter.deref()).is_free() {
                // |prev| region's size will change, we'll have to re-insert it into
                // the proper place of the free list.
                self.free_list_remove_region(*prev_iter.deref());
                self.merge(prev_iter, region_iter);
                // |prev| region becomes the current region.
                region_iter = prev_iter;
                region = *region_iter.deref();
            }
        }
        self.free_list_add_region(region);
        if !free_region.is_null() {
            *free_region.m() = region.base;
        }
        size
    }

    /// Tries to grow the region at |address| to the size |new_size|. Returns true
    /// on success.
    pub unsafe fn try_grow_region(&self, address: usize, new_size: usize) -> bool {
        if new_size == 0 || new_size > self.whole_region.size() {
            return false;
        }
        rt::dcheck!(is_aligned(new_size, self.page_size));
        let region_iter = self.find_region(address);
        if eq_tree_const_iterator(region_iter, self.all_regions.end_mut()) {
            return false;
        }
        let region = *region_iter.deref();
        if region.begin() != address || !region.is_allocated() {
            return false;
        }
        // The region must not be in the free list.
        // DCHECK_EQ(free_regions.find(*region_iter), free_regions.end());
        if new_size <= region.size() {
            return false;
        }
        rt::dcheck!(region.base.size() < new_size);
        if !self.allocate_region_at(region.end(), new_size.wrapping_sub(region.size()), RegionState::Allocated) {
            return false;
        }
        let new_region_iter = next(region_iter, 1);
        // DCHECK_NE(new_region_iter, all_regions.end());
        self.merge(region_iter, new_region_iter);
        true
    }

    /// If there is a used region starting at given address returns its size
    /// otherwise 0.
    pub unsafe fn check_region(&self, address: usize) -> usize {
        let region_iter = self.find_region(address);
        if eq_tree_const_iterator(region_iter, self.all_regions.end_mut()) {
            return 0;
        }
        let region = *region_iter.deref();
        if region.begin() != address || region.is_free() {
            return 0;
        }
        region.size()
    }

    /// Returns true if there are no pages allocated in given region.
    pub unsafe fn is_free(&self, address: usize, size: usize) -> bool {
        check!(self.contains(address, size), c"contains(address, size)");
        let region_iter = self.find_region(address);
        if eq_tree_const_iterator(region_iter, self.all_regions.end_mut()) {
            return true;
        }
        let region = *region_iter.deref();
        region.is_free() && region.contains_with_size(address, size)
    }
}

pub unsafe fn region_state_to_string(state: RegionState) -> Ptr<i8> {
    match state {
        RegionState::Free => c"free".p(),
        RegionState::Excluded => c"excluded".p(),
        RegionState::Allocated => c"used".p(),
    }
}

impl RegionAllocatorRegion {
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        let flags = rt::virtual_base::<ostream, ios_base>(os, -3).flags_with_fmtfl(ios_base::HEX | ios_base::SHOWBASE);
        print_str(
            print_str(print_str(os, c"[".p()).shl_usize(self.begin()), c", ".p()).shl_usize(self.end()),
            c"), size: ".p(),
        )
        .shl_usize(self.size());
        print_str(print_str(os, c", ".p()), region_state_to_string(self.state));
        rt::virtual_base::<ostream, ios_base>(os, -3).flags_with_fmtfl(flags);
    }
}

impl RegionAllocator {
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        let flags = rt::virtual_base::<ostream, ios_base>(os, -3).flags_with_fmtfl(ios_base::HEX | ios_base::SHOWBASE);
        print_str(
            print_str(print_str(os, c"RegionAllocator: [".p()).shl_usize(self.begin()), c", ".p())
                .shl_usize(self.end()),
            c")".p(),
        );
        print_str(os, c"\nsize: ".p()).shl_usize(self.size());
        print_str(os, c"\nfree_size: ".p()).shl_usize(self.free_size());
        print_str(os, c"\npage_size: ".p()).shl_usize(self.page_size);
        print_str(os, c"\nall regions: ".p());
        let begin = self.all_regions.begin();
        let end = self.all_regions.end();
        while ne_tree_const_iterator(begin, end) {
            let region = *begin.deref();
            print_str(os, c"\n  ".p());
            region.print(os);
            begin.inc();
        }
        print_str(os, c"\nfree regions: ".p());
        let begin_2 = self.free_regions.begin();
        let end_2 = self.free_regions.end();
        while ne_tree_const_iterator(begin_2, end_2) {
            let region = *begin_2.deref();
            print_str(os, c"\n  ".p());
            region.print(os);
            begin_2.inc();
        }
        print_str(os, c"\n".p());
        rt::virtual_base::<ostream, ios_base>(os, -3).flags_with_fmtfl(flags);
    }
}
