// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/page-memory.cc, src/heap/cppgc-internal/page-memory.h

use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission};
use crate::lib::iterator::next;
use crate::lib::map::{MapPageMemoryRegion, eq_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::tree::TreeNodePageMemoryRegion;
use crate::lib::unordered_map::UnorderedMapPageMemoryRegion;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::macros::round_up_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::cppgc_internal::globals::PAGE_SIZE;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegion {
    pub base: Ptr<u8>,
    pub size: usize,
}

impl MemoryRegion {
    #[inline]
    // DCHECK(base);
    // DCHECK_LT(0u, size);
    pub unsafe fn new(base: Ptr<u8>, size: usize) -> Self { Self { base, size } }

    #[inline]
    pub unsafe fn base(self) -> Ptr<u8> { self.base }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size }

    #[inline]
    pub unsafe fn end(self) -> Ptr<u8> { self.base.add(self.size) }

    #[inline]
    pub unsafe fn contains(self, addr: Ptr<u8>) -> bool {
        (addr.raw() as usize).wrapping_sub(self.base.raw() as usize) < self.size
    }

    #[inline]
    pub unsafe fn contains_memory_region(self, other: Self) -> bool {
        self.base <= other.base() && other.end() <= self.end()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageMemoryRegion {
    pub allocator: Ptr<PageAllocator>,
    pub reserved_region: MemoryRegion,
}

impl PageMemoryRegion {
    #[inline]
    pub unsafe fn region(&self) -> MemoryRegion { self.reserved_region }

    /// Lookup writeable base for an |address| that's contained in
    /// PageMemoryRegion.
    #[inline]
    pub unsafe fn lookup(&self, address: Ptr<u8>) -> Ptr<u8> {
        let memory_region = self.region();
        if memory_region.contains(address) { memory_region.base() } else { Ptr::null() }
    }
}

/// A PageMemoryRegionTree is a binary search tree of PageMemoryRegions sorted
/// by reserved base addresses.
///
/// The tree does not keep its elements alive but merely provides indexing
/// capabilities.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageMemoryRegionTree {
    pub set: MapPageMemoryRegion,
}

/// A pool of PageMemory objects represented by the writeable base addresses.
/// TODO (v8:14390): Consider sharing the page-pool across multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageMemoryPool {
    /// The pool of pages that are not returned to the OS. Bounded by
    /// `primary_pool_capacity`.
    pub pool: vector<Ptr<PageMemoryRegion>, allocator<Ptr<PageMemoryRegion>>>,
}

impl NormalPageMemoryPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { pool: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.pool.destroy(); }

    /// Returns the number of entries pooled.
    #[inline]
    pub unsafe fn pooled(&self) -> usize { self.pool.size() }

    #[inline]
    pub unsafe fn get_raw_pool_for_testing(
        &self,
    ) -> Ptr<vector<Ptr<PageMemoryRegion>, allocator<Ptr<PageMemoryRegion>>>> {
        self.pool.p()
    }
}

/// A backend that is used for allocating and freeing normal and large pages.
///
/// Internally maintains a set of PageMemoryRegions. The backend keeps its used
/// regions alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackend {
    /// Guards against concurrent uses of `lookup()`.
    pub mutex: Mutex,
    pub normal_page_allocator: Ptr<PageAllocator>,
    pub large_page_allocator: Ptr<PageAllocator>,
    /// A PageMemoryRegion for a normal page is kept alive by the
    /// `normal_page_memory_regions` and as such is always present there.
    /// It's present in:
    ///  - `page_pool` when it's not used (and available for allocation),
    ///  - `page_memory_region_tree` when used (i.e. allocated).
    pub page_pool: NormalPageMemoryPool,
    pub page_memory_region_tree: PageMemoryRegionTree,
    pub normal_page_memory_regions: UnorderedMapPageMemoryRegion,
    pub large_page_memory_regions: UnorderedMapPageMemoryRegion,
}

impl PageBackend {
    #[inline]
    pub unsafe fn get_page_memory_region_tree_for_testing(&self) -> Ptr<PageMemoryRegionTree> {
        self.page_memory_region_tree.p()
    }

    #[inline]
    pub unsafe fn page_pool(&self) -> Ptr<NormalPageMemoryPool> { self.page_pool.p() }
}

impl rt::Destroy for PageBackend {
    #[inline(always)]
    unsafe fn destroy(this: *mut PageBackend) { PageBackend::destroy(&*this) }
}

impl PageMemoryRegionTree {
    #[inline]
    pub unsafe fn lookup(&self, address: Ptr<u8>) -> Ptr<PageMemoryRegion> {
        let it = self.set.upper_bound::<TreeNodePageMemoryRegion>(address.p());
        // This check also covers set.size() > 0, since for empty container it is
        // guaranteed that begin() == end().
        if eq_tree_const_iterator(it, self.set.begin()) {
            return Ptr::null();
        }
        let result = next(it, -1).arrow().second;
        if address < result.region().end() {
            return result;
        }
        Ptr::null()
    }
}

impl PageBackend {
    /// Returns the writeable base if |address| is contained in a valid page
    /// memory.
    #[inline]
    pub unsafe fn lookup(&self, address: Ptr<u8>) -> Ptr<u8> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let pmr = self.page_memory_region_tree.lookup(address);
        if !pmr.is_null() { pmr.lookup(address) } else { Ptr::null() }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn try_unprotect(allocator: Ptr<PageAllocator>, memory_region: Ptr<MemoryRegion>) -> bool {
    // The allocator needs to support committing the overall range.
    check_eq!(
        0,
        rt::rem(memory_region.size(), allocator.commit_page_size()),
        c"0u == memory_region.size() % allocator.CommitPageSize()"
    );
    allocator.set_permissions(memory_region.base().cast(), memory_region.size(), PageAllocatorPermission::ReadWrite)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn reserve_memory_region(allocator: Ptr<PageAllocator>, allocation_size: usize) -> optional_3<MemoryRegion> {
    let region_memory =
        allocator.allocate_pages(Ptr::null(), allocation_size, PAGE_SIZE, PageAllocatorPermission::NoAccess);
    if region_memory.is_null() {
        return optional_3::from_nullopt_t(NULLOPT);
    }
    let reserved_region = MemoryRegion::new(region_memory.cast(), allocation_size);
    rt::dcheck!(reserved_region.base().add(allocation_size) == reserved_region.end());
    optional_3::from_value(reserved_region)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn free_memory_region(allocator: Ptr<PageAllocator>, reserved_region: MemoryRegion) {
    // Make sure pages returned to OS are unpoisoned.
    allocator.free_pages(reserved_region.base().cast(), reserved_region.size());
}

pub unsafe fn create_normal_page_memory_region(
    allocator: Ptr<PageAllocator>,
) -> unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>> {
    // DCHECK_EQ(0u, kPageSize % allocator.allocate_page_size());
    let region = reserve_memory_region(allocator, PAGE_SIZE);
    if !region.to_bool_2() {
        return unique_ptr::new();
    }
    let p = rt::operator_new(size_of::<PageMemoryRegion>()).cast::<PageMemoryRegion>();
    p.construct(allocator, *region.deref_2());
    let mut result = unique_ptr::<PageMemoryRegion, default_delete<PageMemoryRegion>>::with_ptr(p);
    let _result = rt::guard(result.p());
    core::mem::forget(_result);
    result
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_large_page_memory_region(
    allocator: Ptr<PageAllocator>,
    length: usize,
) -> unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>> {
    let region = reserve_memory_region(allocator, round_up_usize(length, allocator.allocate_page_size() as isize));
    if !region.to_bool_2() {
        return unique_ptr::new();
    }
    let p = rt::operator_new(size_of::<PageMemoryRegion>()).cast::<PageMemoryRegion>();
    p.construct(allocator, *region.deref_2());
    let mut result = unique_ptr::<PageMemoryRegion, default_delete<PageMemoryRegion>>::with_ptr(p);
    let _result = rt::guard(result.p());
    core::mem::forget(_result);
    result
}

impl PageMemoryRegion {
    pub unsafe fn construct(&self, allocator: Ptr<PageAllocator>, reserved_region: MemoryRegion) {
        self.m().allocator = allocator;
        self.m().reserved_region = reserved_region;
    }

    pub unsafe fn destroy(&self) { free_memory_region(self.allocator, self.region()); }

    pub unsafe fn unprotect_for_testing(&self) {
        check!(try_unprotect(self.allocator, Ptr::to(&mut self.region())), c"TryUnprotect(allocator_, region())");
    }
}

impl PageMemoryRegionTree {
    pub unsafe fn construct(&self) { self.set.construct(); }

    pub unsafe fn destroy(&self) { self.set.destroy_3::<allocator<TreeNodePageMemoryRegion>>(); }

    pub unsafe fn add(&self, region: Ptr<PageMemoryRegion>) {
        rt::dcheck!(!region.is_null());
        self.set.emplace_u8(region.region().base(), region);
        // DCHECK(result.second);
    }

    pub unsafe fn remove(&self, region: Ptr<PageMemoryRegion>) {
        rt::dcheck!(!region.is_null());
        self.set.erase_value::<TreeNodePageMemoryRegion, allocator<TreeNodePageMemoryRegion>>(Ptr::to(
            &mut region.region().base(),
        ));
        // DCHECK_EQ(1u, size);
    }
}

impl NormalPageMemoryPool {
    /// Adds a new entry to the pool.
    pub unsafe fn add(&self, pmr: Ptr<PageMemoryRegion>) {
        rt::dcheck!(!pmr.is_null());
        rt::dcheck!(pmr.region().size() == PAGE_SIZE);
        // Oilpan requires the pages to be zero-initialized.
        let base = pmr.region().base().cast::<rt::c_void>();
        // In release builds, swept page payloads are already zero-initialized by
        // set_memory_inaccessible(). Only the page header needs to be zeroed.
        let size: usize = 2120;
        rt::memset_inline(base, 0i32, size);
        self.pool.push_back_copy(pmr);
    }

    /// Takes a new entry entry from the pool or nullptr in case the pool is empty.
    pub unsafe fn take(&self) -> Ptr<PageMemoryRegion> {
        if self.pool.empty() {
            return Ptr::null();
        }
        let pmr = *self.pool.back_mut();
        rt::dcheck!(!pmr.is_null());
        self.pool.pop_back();
        pmr
    }

    /// Memory in the pool which is neither discarded nor decommitted, i.e. the
    /// actual cost of pooled memory.
    pub unsafe fn pooled_memory(&self) -> usize {
        let mut total_size: usize = 0;
        for pmr in rt::values(self.pool.begin().__i, self.pool.end().__i) {
            total_size = total_size.wrapping_add(pmr.region().size());
        }
        total_size
    }

    pub unsafe fn take_all(&self, ret: Ptr<vector<Ptr<PageMemoryRegion>, allocator<Ptr<PageMemoryRegion>>>>) {
        *ret.m() = vector::new_move(self.pool.p());
    }
}

impl PageBackend {
    pub unsafe fn construct(
        &self,
        normal_page_allocator: Ptr<PageAllocator>,
        large_page_allocator: Ptr<PageAllocator>,
    ) {
        self.mutex.construct();
        self.m().normal_page_allocator = normal_page_allocator;
        self.m().large_page_allocator = large_page_allocator;
        self.m().page_pool = NormalPageMemoryPool::new();
        self.page_memory_region_tree.construct();
        self.m().normal_page_memory_regions = UnorderedMapPageMemoryRegion::new();
        self.m().large_page_memory_regions = UnorderedMapPageMemoryRegion::new();
    }

    pub unsafe fn destroy(&self) {
        self.large_page_memory_regions.destroy();
        self.normal_page_memory_regions.destroy();
        self.page_memory_region_tree.destroy();
        self.page_pool.destroy();
        self.mutex.destroy();
    }

    /// Allocates a normal page from the backend.
    ///
    /// Returns the writeable base of the region.
    pub unsafe fn try_allocate_normal_page_memory(&self) -> Ptr<u8> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let cached = self.page_pool.take();
        if !cached.is_null() {
            let region = cached.region();
            // DCHECK_NE(normal_page_memory_regions.end(), normal_page_memory_regions.find(cached));
            self.page_memory_region_tree.add(cached);
            return region.base();
        }
        rt::scoped!(unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>, pmr = create_normal_page_memory_region(self.normal_page_allocator));
        if !pmr.to_bool() {
            return Ptr::null();
        }
        let memory_region = pmr.region();
        if try_unprotect(self.normal_page_allocator, memory_region.p()) {
            self.page_memory_region_tree.add(pmr.get());
            self.normal_page_memory_regions.emplace_unique_ptr::<PageMemoryRegion>(Ptr::to(&mut pmr.get()), pmr.p());
            return memory_region.base();
        }
        Ptr::null()
    }

    /// Returns normal page memory back to the backend. Expects the
    /// |writeable_base| returned by |AllocateNormalMemory()|.
    pub unsafe fn free_normal_page_memory(&self, writeable_base: Ptr<u8>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let pmr = self.page_memory_region_tree.lookup(writeable_base);
        rt::dcheck!(!pmr.is_null());
        self.page_memory_region_tree.remove(pmr);
        self.page_pool.add(pmr);
    }

    /// Allocates a large page from the backend.
    ///
    /// Returns the writeable base of the region.
    pub unsafe fn try_allocate_large_page_memory(&self, size: usize) -> Ptr<u8> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::scoped!(unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>, pmr = create_large_page_memory_region(self.large_page_allocator, size));
        if !pmr.to_bool() {
            return Ptr::null();
        }
        let memory_region = pmr.region();
        if try_unprotect(self.large_page_allocator, memory_region.p()) {
            self.page_memory_region_tree.add(pmr.get());
            self.large_page_memory_regions.emplace_unique_ptr::<PageMemoryRegion>(Ptr::to(&mut pmr.get()), pmr.p());
            return memory_region.base();
        }
        Ptr::null()
    }

    /// Returns large page memory back to the backend. Expects the |writeable_base|
    /// returned by |AllocateLargePageMemory()|.
    pub unsafe fn free_large_page_memory(&self, writeable_base: Ptr<u8>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let pmr = self.page_memory_region_tree.lookup(writeable_base);
        self.page_memory_region_tree.remove(pmr);
        self.large_page_memory_regions.erase_value(pmr.p());
        // DCHECK_EQ(1u, size);
    }

    pub unsafe fn release_pooled_pages(&self) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        rt::object!(
            vector<Ptr<PageMemoryRegion>, allocator<Ptr<PageMemoryRegion>>>,
            pooled_regions = self.page_pool.take_all()
        );
        for region in rt::values(pooled_regions.begin_mut().__i, pooled_regions.end_mut().__i) {
            self.normal_page_memory_regions.erase_value(region.p());
            // DCHECK_EQ(1u, erased_count);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/page_memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
