// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/page-memory.cc, src/heap/cppgc-internal/page-memory.h

use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission};
use crate::lib::iterator::next;
use crate::lib::map::{
    LazySynthThreeWayComparatorPageMemoryRegionStr, MapConstIteratorPageMemoryRegion, MapPageMemoryRegion,
    eq_tree_const_iterator,
};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::tree::TreeNodePageMemoryRegion;
use crate::lib::unordered_map::UnorderedMapPageMemoryRegion;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::logging::cmp_eq_impl_u32;
use crate::src::heap::cppgc_internal::globals::PAGE_SIZE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegion {
    pub base: *mut u8,
    pub size: usize,
}

impl MemoryRegion {
    #[inline]
    pub unsafe fn new(base: *mut u8, size: usize) -> Self { Self { base, size } }

    #[inline]
    pub unsafe fn base(self) -> *mut u8 { self.base }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size }

    #[inline]
    pub unsafe fn end(self) -> *mut u8 { self.base.add(self.size) }

    #[inline]
    pub unsafe fn contains(self, addr: *const u8) -> bool {
        (addr as usize).wrapping_sub(self.base as usize) < self.size
    }

    #[inline]
    pub unsafe fn contains_memory_region(self, other: Self) -> bool {
        self.base <= other.base() && other.end() <= self.end()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageMemoryRegion {
    pub allocator: *mut PageAllocator,
    pub reserved_region: MemoryRegion,
}

impl PageMemoryRegion {
    #[inline]
    pub unsafe fn region(this: *const Self) -> MemoryRegion { (*this).reserved_region }

    /// Lookup writeable base for an |address| that's contained in
    /// PageMemoryRegion.
    #[inline]
    pub unsafe fn lookup(this: *const Self, address: *const u8) -> *mut u8 {
        let memory_region = Self::region(this);
        if memory_region.contains(address) { memory_region.base() } else { std::ptr::null_mut::<u8>() }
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
    pub pool: vector<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>,
}

impl NormalPageMemoryPool {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { pool: vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::destroy(&raw mut (*this).pool);
    }

    /// Returns the number of entries pooled.
    #[inline]
    pub unsafe fn pooled(this: *const Self) -> usize {
        vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::size(&raw const (*this).pool)
    }

    #[inline]
    pub unsafe fn get_raw_pool_for_testing(
        this: *mut Self,
    ) -> *mut vector<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>> {
        &raw mut (*this).pool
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
    pub normal_page_allocator: *mut PageAllocator,
    pub large_page_allocator: *mut PageAllocator,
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
    pub unsafe fn get_page_memory_region_tree_for_testing(this: *mut Self) -> *mut PageMemoryRegionTree {
        &raw mut (*this).page_memory_region_tree
    }

    #[inline]
    pub unsafe fn page_pool(this: *mut Self) -> *mut NormalPageMemoryPool { &raw mut (*this).page_pool }
}

impl rt::Destroy for PageBackend {
    #[inline(always)]
    unsafe fn destroy(this: *mut PageBackend) { PageBackend::destroy(this) }
}

impl PageMemoryRegionTree {
    #[inline]
    pub unsafe fn lookup(this: *const Self, address: *const u8) -> *mut PageMemoryRegion {
        let it = MapPageMemoryRegion::upper_bound::<
            TreeNodePageMemoryRegion,
            LazySynthThreeWayComparatorPageMemoryRegionStr,
        >(&raw const (*this).set, &raw const address);
        // This check also covers set.size() > 0, since for empty container it is
        // guaranteed that begin() == end().
        if eq_tree_const_iterator::<*const u8, *mut PageMemoryRegion, TreeNodePageMemoryRegion>(
            it,
            MapPageMemoryRegion::begin(&raw const (*this).set),
        ) {
            return std::ptr::null_mut::<PageMemoryRegion>();
        }
        let result =
            (*MapConstIteratorPageMemoryRegion::arrow(&next::<MapConstIteratorPageMemoryRegion>(it, -1))).second;
        if address < PageMemoryRegion::region(result).end() as *const u8 {
            return result;
        }
        std::ptr::null_mut::<PageMemoryRegion>()
    }
}

impl PageBackend {
    /// Returns the writeable base if |address| is contained in a valid page
    /// memory.
    #[inline]
    pub unsafe fn lookup(this: *const Self, address: *const u8) -> *mut u8 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let pmr = PageMemoryRegionTree::lookup(&raw const (*this).page_memory_region_tree, address);
        if !pmr.is_null() { PageMemoryRegion::lookup(pmr, address) } else { std::ptr::null_mut::<u8>() }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn try_unprotect(allocator: *mut PageAllocator, memory_region: *const MemoryRegion) -> bool {
    // The allocator needs to support committing the overall range.
    let _cmp = cmp_eq_impl_u32(0, rt::rem((*memory_region).size(), PageAllocator::commit_page_size(allocator)));
    rt::check!(_cmp, v8_fatal, c"0u == memory_region.size() % allocator.CommitPageSize()");
    PageAllocator::set_permissions(
        allocator,
        (*memory_region).base() as *mut rt::c_void,
        (*memory_region).size(),
        PageAllocatorPermission::ReadWrite,
    )
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn reserve_memory_region(allocator: *mut PageAllocator, allocation_size: usize) -> optional<MemoryRegion> {
    let region_memory = PageAllocator::allocate_pages(
        allocator,
        std::ptr::null_mut::<rt::c_void>(),
        allocation_size,
        PAGE_SIZE,
        PageAllocatorPermission::NoAccess,
    );
    if region_memory.is_null() {
        return optional::from_nullopt_t(NULLOPT);
    }
    let reserved_region = MemoryRegion::new(region_memory as *mut u8, allocation_size);
    optional::from_v(reserved_region)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn free_memory_region(allocator: *mut PageAllocator, reserved_region: MemoryRegion) {
    // Make sure pages returned to OS are unpoisoned.
    PageAllocator::free_pages(allocator, reserved_region.base() as *mut rt::c_void, reserved_region.size());
}

pub unsafe fn create_normal_page_memory_region(
    allocator: *mut PageAllocator,
) -> unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>> {
    let region = reserve_memory_region(allocator, PAGE_SIZE);
    if !optional::<MemoryRegion>::to_bool_2(&raw const region) {
        return unique_ptr::new();
    }
    let p = rt::operator_new(size_of::<PageMemoryRegion>()) as *mut PageMemoryRegion;
    PageMemoryRegion::construct(p, allocator, *optional::<MemoryRegion>::deref_2(&raw const region));
    let mut result = unique_ptr::<PageMemoryRegion, default_delete<PageMemoryRegion>>::with_p(p);
    let _result = rt::guard(&raw mut result);
    core::mem::forget(_result);
    result
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_large_page_memory_region(
    allocator: *mut PageAllocator,
    length: usize,
) -> unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>> {
    let region =
        reserve_memory_region(allocator, round_up_usize(length, PageAllocator::allocate_page_size(allocator) as isize));
    if !optional::<MemoryRegion>::to_bool_2(&raw const region) {
        return unique_ptr::new();
    }
    let p = rt::operator_new(size_of::<PageMemoryRegion>()) as *mut PageMemoryRegion;
    PageMemoryRegion::construct(p, allocator, *optional::<MemoryRegion>::deref_2(&raw const region));
    let mut result = unique_ptr::<PageMemoryRegion, default_delete<PageMemoryRegion>>::with_p(p);
    let _result = rt::guard(&raw mut result);
    core::mem::forget(_result);
    result
}

impl PageMemoryRegion {
    pub unsafe fn construct(this: *mut Self, allocator: *mut PageAllocator, reserved_region: MemoryRegion) {
        (*this).allocator = allocator;
        (*this).reserved_region = reserved_region;
    }

    pub unsafe fn destroy(this: *mut Self) { free_memory_region((*this).allocator, Self::region(this)); }
}

rt::forward!(PageMemoryRegion as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl PageMemoryRegion {
    pub unsafe fn unprotect_for_testing(this: *mut Self) {
        check!(try_unprotect((*this).allocator, &Self::region(this)), c"TryUnprotect(allocator_, region())");
    }
}

impl PageMemoryRegionTree {
    pub unsafe fn construct(this: *mut Self) { MapPageMemoryRegion::construct(&raw mut (*this).set); }

    pub unsafe fn destroy(this: *mut Self) {
        MapPageMemoryRegion::destroy_2::<allocator<TreeNodePageMemoryRegion>>(&raw mut (*this).set);
    }

    pub unsafe fn add(this: *mut Self, region: *mut PageMemoryRegion) {
        MapPageMemoryRegion::emplace::<
            *mut u8,
            *mut PageMemoryRegion,
            TreeNodePageMemoryRegion,
            *mut u8,
            *mut *mut PageMemoryRegion,
            (),
        >(&raw mut (*this).set, PageMemoryRegion::region(region).base(), region);
    }

    pub unsafe fn remove(this: *mut Self, region: *mut PageMemoryRegion) {
        MapPageMemoryRegion::erase_k_str(
            &raw mut (*this).set,
            &PageMemoryRegion::region(region).base() as *const *mut u8 as *const *const u8,
        );
    }
}

impl NormalPageMemoryPool {
    /// Adds a new entry to the pool.
    pub unsafe fn add(this: *mut Self, pmr: *mut PageMemoryRegion) {
        // Oilpan requires the pages to be zero-initialized.
        let base = PageMemoryRegion::region(pmr).base() as *mut rt::c_void;
        // In release builds, swept page payloads are already zero-initialized by
        // set_memory_inaccessible(). Only the page header needs to be zeroed.
        let size: usize = 2120;
        rt::memset_inline(base, 0i32, size);
        vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::push_back_copy(&raw mut (*this).pool, pmr);
    }

    /// Takes a new entry entry from the pool or nullptr in case the pool is empty.
    pub unsafe fn take(this: *mut Self) -> *mut PageMemoryRegion {
        if vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::empty(&raw const (*this).pool) {
            return std::ptr::null_mut::<PageMemoryRegion>();
        }
        let pmr = *vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::back_mut(&raw mut (*this).pool);
        vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::pop_back(&raw mut (*this).pool);
        pmr
    }

    /// Memory in the pool which is neither discarded nor decommitted, i.e. the
    /// actual cost of pooled memory.
    pub unsafe fn pooled_memory(this: *const Self) -> usize {
        let mut total_size: usize = 0;
        for pmr in rt::values(
            vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::begin(&raw const (*this).pool).__i,
            vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::end(&raw const (*this).pool).__i,
        ) {
            total_size = total_size.wrapping_add(PageMemoryRegion::region(pmr).size());
        }
        total_size
    }

    pub unsafe fn take_all(ret: *mut vector<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>, this: *mut Self) {
        *ret = vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::new_move(&raw mut (*this).pool);
    }
}

impl PageBackend {
    pub unsafe fn construct(
        this: *mut Self,
        normal_page_allocator: *mut PageAllocator,
        large_page_allocator: *mut PageAllocator,
    ) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).normal_page_allocator = normal_page_allocator;
        (*this).large_page_allocator = large_page_allocator;
        (*this).page_pool = NormalPageMemoryPool::new();
        PageMemoryRegionTree::construct(&raw mut (*this).page_memory_region_tree);
        (*this).normal_page_memory_regions = UnorderedMapPageMemoryRegion::new();
        (*this).large_page_memory_regions = UnorderedMapPageMemoryRegion::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapPageMemoryRegion::destroy_4(&raw mut (*this).large_page_memory_regions);
        UnorderedMapPageMemoryRegion::destroy_4(&raw mut (*this).normal_page_memory_regions);
        PageMemoryRegionTree::destroy(&raw mut (*this).page_memory_region_tree);
        NormalPageMemoryPool::destroy(&raw mut (*this).page_pool);
        Mutex::destroy(&raw mut (*this).mutex);
    }
}

rt::forward!(PageBackend as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl PageBackend {
    /// Allocates a normal page from the backend.
    ///
    /// Returns the writeable base of the region.
    pub unsafe fn try_allocate_normal_page_memory(this: *mut Self) -> *mut u8 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let cached = NormalPageMemoryPool::take(&raw mut (*this).page_pool);
        if !cached.is_null() {
            let region = PageMemoryRegion::region(cached);
            PageMemoryRegionTree::add(&raw mut (*this).page_memory_region_tree, cached);
            return region.base();
        }
        rt::scoped!(unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>, pmr = create_normal_page_memory_region((*this).normal_page_allocator));
        if !pmr.to_bool() {
            return std::ptr::null_mut::<u8>();
        }
        let memory_region = PageMemoryRegion::region(pmr.arrow());
        if try_unprotect((*this).normal_page_allocator, &raw const memory_region) {
            PageMemoryRegionTree::add(&raw mut (*this).page_memory_region_tree, pmr.get());
            UnorderedMapPageMemoryRegion::emplace::<
                *mut *mut PageMemoryRegion,
                *mut unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
                *mut PageMemoryRegion,
                unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
                *mut *mut PageMemoryRegion,
                *mut unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
            >(&raw mut (*this).normal_page_memory_regions, &mut pmr.get(), &raw mut pmr);
            return memory_region.base();
        }
        std::ptr::null_mut::<u8>()
    }

    /// Returns normal page memory back to the backend. Expects the
    /// |writeable_base| returned by |AllocateNormalMemory()|.
    pub unsafe fn free_normal_page_memory(this: *mut Self, writeable_base: *mut u8) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let pmr = PageMemoryRegionTree::lookup(&raw const (*this).page_memory_region_tree, writeable_base);
        PageMemoryRegionTree::remove(&raw mut (*this).page_memory_region_tree, pmr);
        NormalPageMemoryPool::add(&raw mut (*this).page_pool, pmr);
    }

    /// Allocates a large page from the backend.
    ///
    /// Returns the writeable base of the region.
    pub unsafe fn try_allocate_large_page_memory(this: *mut Self, size: usize) -> *mut u8 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        rt::scoped!(unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>, pmr = create_large_page_memory_region((*this).large_page_allocator, size));
        if !pmr.to_bool() {
            return std::ptr::null_mut::<u8>();
        }
        let memory_region = PageMemoryRegion::region(pmr.arrow());
        if try_unprotect((*this).large_page_allocator, &raw const memory_region) {
            PageMemoryRegionTree::add(&raw mut (*this).page_memory_region_tree, pmr.get());
            UnorderedMapPageMemoryRegion::emplace::<
                *mut *mut PageMemoryRegion,
                *mut unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
                *mut PageMemoryRegion,
                unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
                *mut *mut PageMemoryRegion,
                *mut unique_ptr<PageMemoryRegion, default_delete<PageMemoryRegion>>,
            >(&raw mut (*this).large_page_memory_regions, &mut pmr.get(), &raw mut pmr);
            return memory_region.base();
        }
        std::ptr::null_mut::<u8>()
    }

    /// Returns large page memory back to the backend. Expects the |writeable_base|
    /// returned by |AllocateLargePageMemory()|.
    pub unsafe fn free_large_page_memory(this: *mut Self, writeable_base: *mut u8) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let pmr = PageMemoryRegionTree::lookup(&raw const (*this).page_memory_region_tree, writeable_base);
        PageMemoryRegionTree::remove(&raw mut (*this).page_memory_region_tree, pmr);
        UnorderedMapPageMemoryRegion::erase_k(&raw mut (*this).large_page_memory_regions, &raw const pmr);
    }

    pub unsafe fn release_pooled_pages(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        rt::object!(
            vector<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>,
            pooled_regions = NormalPageMemoryPool::take_all(&raw mut (*this).page_pool)
        );
        for region in rt::values(
            vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::begin_mut(pooled_regions).__i,
            vector::<*mut PageMemoryRegion, allocator<*mut PageMemoryRegion>>::end_mut(pooled_regions).__i,
        ) {
            UnorderedMapPageMemoryRegion::erase_k(&raw mut (*this).normal_page_memory_regions, &raw const region);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/page_memory.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
