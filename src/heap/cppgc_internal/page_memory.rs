// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/page-memory.cc, src/heap/cppgc-internal/page-memory.h

use crate::include::v8_platform::{PageAllocator, PageAllocator_vtable};
use crate::lib::__iterator::next::next_8b09;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::base::logging::CmpEQImpl_u32_usize;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PageMemoryRegion;
use crate::src::copies::lib::__optional::optional::optional_MemoryRegion;
use crate::src::copies::lib::__vector::vector::vector_PageMemoryRegion_ptr;
use crate::src::copies::lib::map::{__map_const_iterator_ad15, map_const_u8_ptr_15b2, op_eq___map_const_iterator_ad15_ref};
use crate::src::copies::lib::unordered_map::unordered_map_6e0e;
use crate::src::heap::cppgc_internal::globals::kPageSize;

pub unsafe fn TryUnprotect(allocator: *mut PageAllocator, memory_region: *const MemoryRegion) -> bool {
    let _cmp = CmpEQImpl_u32_usize(
        0,
        rt::rem(
            (*memory_region).size(),
            ((**(allocator as *const *const PageAllocator_vtable)).CommitPageSize)(allocator),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0u == memory_region.size() % allocator.CommitPageSize()");
    ((**(allocator as *const *const PageAllocator_vtable)).SetPermissions)(
        allocator,
        (*memory_region).base() as *mut rt::c_void,
        (*memory_region).size(),
        PageAllocator::kReadWrite,
    )
}

pub unsafe fn ReserveMemoryRegion(allocator: *mut PageAllocator, allocation_size: usize) -> optional_MemoryRegion {
    let region_memory: *mut rt::c_void = ((**(allocator as *const *const PageAllocator_vtable)).AllocatePages)(
        allocator,
        std::ptr::null_mut::<rt::c_void>(),
        allocation_size,
        kPageSize,
        PageAllocator::kNoAccess,
    );
    if region_memory.is_null() {
        return optional_MemoryRegion::new(nullopt);
    }
    let reserved_region = MemoryRegion::new(region_memory as *mut u8, allocation_size);
    optional_MemoryRegion::new_const_MemoryRegion_0(reserved_region)
}

pub unsafe fn FreeMemoryRegion(allocator: *mut PageAllocator, reserved_region: MemoryRegion) {
    ((**(allocator as *const *const PageAllocator_vtable)).FreePages)(
        allocator,
        reserved_region.base() as *mut rt::c_void,
        reserved_region.size(),
    );
}

pub unsafe fn CreateNormalPageMemoryRegion(allocator: *mut PageAllocator) -> unique_ptr_PageMemoryRegion {
    let region = ReserveMemoryRegion(allocator, kPageSize);
    if !optional_MemoryRegion::to_bool(&raw const region) {
        return unique_ptr_PageMemoryRegion::new_0252();
    }
    let p_1 = rt::operator_new(size_of::<PageMemoryRegion>()) as *mut PageMemoryRegion;
    PageMemoryRegion::ctor(p_1, allocator, *optional_MemoryRegion::op_deref(&raw const region));
    let mut result = unique_ptr_PageMemoryRegion::new_cbcc(p_1);
    let _result = rt::guard(&raw mut result);
    _result.forget();
    result
}

pub unsafe fn CreateLargePageMemoryRegion(allocator: *mut PageAllocator, length: usize) -> unique_ptr_PageMemoryRegion {
    let region = ReserveMemoryRegion(
        allocator,
        RoundUp_usize(
            length,
            ((**(allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(allocator) as isize,
        ),
    );
    if !optional_MemoryRegion::to_bool(&raw const region) {
        return unique_ptr_PageMemoryRegion::new_0252();
    }
    let p_1 = rt::operator_new(size_of::<PageMemoryRegion>()) as *mut PageMemoryRegion;
    PageMemoryRegion::ctor(p_1, allocator, *optional_MemoryRegion::op_deref(&raw const region));
    let mut result = unique_ptr_PageMemoryRegion::new_cbcc(p_1);
    let _result = rt::guard(&raw mut result);
    _result.forget();
    result
}

impl PageMemoryRegion {
    pub unsafe fn ctor(this: *mut Self, allocator: *mut PageAllocator, reserved_region: MemoryRegion) {
        (*this).allocator_ = allocator;
        (*this).reserved_region_ = reserved_region;
    }

    pub unsafe fn dtor(this: *mut Self) { FreeMemoryRegion((*this).allocator_, Self::region(this)); }

    pub unsafe fn UnprotectForTesting(this: *mut Self) {
        rt::check!(
            TryUnprotect((*this).allocator_, &Self::region(this)),
            V8_Fatal,
            c"TryUnprotect(allocator_, region())"
        );
    }
}

impl PageMemoryRegionTree {
    pub unsafe fn ctor(this: *mut Self) { map_const_u8_ptr_15b2::ctor(&raw mut (*this).set_); }

    pub unsafe fn dtor(this: *mut Self) { map_const_u8_ptr_15b2::dtor(&raw mut (*this).set_); }

    pub unsafe fn Add(this: *mut Self, mut region: *mut PageMemoryRegion) {
        let result = map_const_u8_ptr_15b2::emplace_u8_ptr_PageMemoryRegion_ptr_ref(
            &raw mut (*this).set_,
            &mut PageMemoryRegion::region(region).base(),
            &raw mut region,
        );
    }

    pub unsafe fn Remove(this: *mut Self, region: *mut PageMemoryRegion) {
        let size = map_const_u8_ptr_15b2::erase(
            &raw mut (*this).set_,
            &PageMemoryRegion::region(region).base() as *const *mut u8 as *const *const u8,
        );
    }
}

impl NormalPageMemoryPool {
    pub unsafe fn Add(this: *mut Self, pmr: *mut PageMemoryRegion) {
        // Oilpan requires the pages to be zero-initialized.
        let base = PageMemoryRegion::region(pmr).base() as *mut rt::c_void;
        // In release builds, swept page payloads are already zero-initialized by
        // SetMemoryInaccessible(). Only the page header needs to be zeroed.
        let size: usize = 2120;
        rt::memset_inline(base, 0i32, size);
        vector_PageMemoryRegion_ptr::push_back(&raw mut (*this).pool_, &raw const pmr);
    }

    pub unsafe fn Take(this: *mut Self) -> *mut PageMemoryRegion {
        if vector_PageMemoryRegion_ptr::empty(&raw const (*this).pool_) {
            return std::ptr::null_mut::<PageMemoryRegion>();
        }
        let pmr = *vector_PageMemoryRegion_ptr::back(&raw mut (*this).pool_);
        vector_PageMemoryRegion_ptr::pop_back(&raw mut (*this).pool_);
        let base = PageMemoryRegion::region(pmr).base() as *mut rt::c_void;
        let size: usize = PageMemoryRegion::region(pmr).size();
        pmr
    }

    pub unsafe fn PooledMemory(this: *const Self) -> usize {
        let mut total_size: usize = 0;
        for pmr in rt::values(
            vector_PageMemoryRegion_ptr::begin_const(&raw const (*this).pool_).__i_,
            vector_PageMemoryRegion_ptr::end_const(&raw const (*this).pool_).__i_,
        ) {
            total_size = total_size.wrapping_add(PageMemoryRegion::region(pmr).size());
        }
        total_size
    }

    pub unsafe fn TakeAll(ret: *mut vector_PageMemoryRegion_ptr, this: *mut Self) {
        *ret = vector_PageMemoryRegion_ptr::new_vector_PageMemoryRegion_ptr_ref(&raw mut (*this).pool_);
    }
}

impl PageBackend {
    pub unsafe fn ctor(
        this: *mut Self,
        normal_page_allocator: *mut PageAllocator,
        large_page_allocator: *mut PageAllocator,
    ) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).normal_page_allocator_ = normal_page_allocator;
        (*this).large_page_allocator_ = large_page_allocator;
        (*this).page_pool_ = NormalPageMemoryPool::new();
        PageMemoryRegionTree::ctor(&raw mut (*this).page_memory_region_tree_);
        (*this).normal_page_memory_regions_ = unordered_map_6e0e::new();
        (*this).large_page_memory_regions_ = unordered_map_6e0e::new();
    }

    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_6e0e::dtor(&raw mut (*this).large_page_memory_regions_);
        unordered_map_6e0e::dtor(&raw mut (*this).normal_page_memory_regions_);
        PageMemoryRegionTree::dtor(&raw mut (*this).page_memory_region_tree_);
        NormalPageMemoryPool::dtor(&raw mut (*this).page_pool_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    pub unsafe fn TryAllocateNormalPageMemory(this: *mut Self) -> *mut u8 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let cached = NormalPageMemoryPool::Take(&raw mut (*this).page_pool_);
        if !cached.is_null() {
            let region = PageMemoryRegion::region(cached);
            PageMemoryRegionTree::Add(&raw mut (*this).page_memory_region_tree_, cached);
            return region.base();
        }
        let mut pmr = CreateNormalPageMemoryRegion((*this).normal_page_allocator_);
        let _pmr = rt::guard(&raw mut pmr);
        if !pmr.to_bool() {
            return std::ptr::null_mut::<u8>();
        }
        let memory_region = PageMemoryRegion::region(pmr.op_arrow());
        if TryUnprotect((*this).normal_page_allocator_, &raw const memory_region) {
            PageMemoryRegionTree::Add(&raw mut (*this).page_memory_region_tree_, pmr.get());
            unordered_map_6e0e::emplace_e131(
                &raw mut (*this).normal_page_memory_regions_,
                &mut pmr.get(),
                &raw mut pmr,
            );
            return memory_region.base();
        }
        std::ptr::null_mut::<u8>()
    }

    pub unsafe fn FreeNormalPageMemory(this: *mut Self, writeable_base: *mut u8) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let pmr = PageMemoryRegionTree::Lookup(&raw const (*this).page_memory_region_tree_, writeable_base);
        PageMemoryRegionTree::Remove(&raw mut (*this).page_memory_region_tree_, pmr);
        NormalPageMemoryPool::Add(&raw mut (*this).page_pool_, pmr);
    }

    pub unsafe fn TryAllocateLargePageMemory(this: *mut Self, size: usize) -> *mut u8 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let mut pmr = CreateLargePageMemoryRegion((*this).large_page_allocator_, size);
        let _pmr = rt::guard(&raw mut pmr);
        if !pmr.to_bool() {
            return std::ptr::null_mut::<u8>();
        }
        let memory_region = PageMemoryRegion::region(pmr.op_arrow());
        if TryUnprotect((*this).large_page_allocator_, &raw const memory_region) {
            PageMemoryRegionTree::Add(&raw mut (*this).page_memory_region_tree_, pmr.get());
            unordered_map_6e0e::emplace_e131(&raw mut (*this).large_page_memory_regions_, &mut pmr.get(), &raw mut pmr);
            return memory_region.base();
        }
        std::ptr::null_mut::<u8>()
    }

    pub unsafe fn FreeLargePageMemory(this: *mut Self, writeable_base: *mut u8) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let pmr = PageMemoryRegionTree::Lookup(&raw const (*this).page_memory_region_tree_, writeable_base);
        PageMemoryRegionTree::Remove(&raw mut (*this).page_memory_region_tree_, pmr);
        let size = unordered_map_6e0e::erase(&raw mut (*this).large_page_memory_regions_, &raw const pmr);
    }

    pub unsafe fn ReleasePooledPages(this: *mut Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let mut pooled_regions = rt::room!(vector_PageMemoryRegion_ptr);
        NormalPageMemoryPool::TakeAll(&raw mut pooled_regions, &raw mut (*this).page_pool_);
        let _pooled_regions = rt::guard(&raw mut pooled_regions);
        for region in rt::values(
            vector_PageMemoryRegion_ptr::begin(&raw mut pooled_regions).__i_,
            vector_PageMemoryRegion_ptr::end(&raw mut pooled_regions).__i_,
        ) {
            let erased_count =
                unordered_map_6e0e::erase(&raw mut (*this).normal_page_memory_regions_, &raw const region);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryRegion {
    pub base_: *mut u8,
    pub size_: usize,
}

impl MemoryRegion {
    #[inline]
    pub unsafe fn new(base: *mut u8, size: usize) -> Self { Self { base_: base, size_: size } }

    #[inline]
    pub unsafe fn base(self) -> *mut u8 { self.base_ }

    #[inline]
    pub unsafe fn size(self) -> usize { self.size_ }

    #[inline]
    pub unsafe fn end(self) -> *mut u8 { self.base_.add(self.size_) }

    #[inline]
    pub unsafe fn Contains(self, addr: *const u8) -> bool {
        (addr as usize).wrapping_sub(self.base_ as usize) < self.size_
    }

    #[inline]
    pub unsafe fn Contains_MemoryRegion_ref(self, other: Self) -> bool {
        self.base_ <= other.base() && other.end() <= self.end()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageMemoryRegion {
    pub allocator_: *mut PageAllocator,
    pub reserved_region_: MemoryRegion,
}

impl PageMemoryRegion {
    #[inline]
    pub unsafe fn region(this: *const Self) -> MemoryRegion { (*this).reserved_region_ }

    // Lookup writeable base for an |address| that's contained in
    // PageMemoryRegion.
    #[inline]
    pub unsafe fn Lookup(this: *const Self, address: *const u8) -> *mut u8 {
        let memory_region = Self::region(this);
        if memory_region.Contains(address) { memory_region.base() } else { std::ptr::null_mut::<u8>() }
    }
}

// A PageMemoryRegionTree is a binary search tree of PageMemoryRegions sorted
// by reserved base addresses.
//
// The tree does not keep its elements alive but merely provides indexing
// capabilities.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageMemoryRegionTree {
    pub set_: map_const_u8_ptr_15b2,
}

// A pool of PageMemory objects represented by the writeable base addresses.
// TODO (v8:14390): Consider sharing the page-pool across multiple threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageMemoryPool {
    // The pool of pages that are not returned to the OS. Bounded by
    // `primary_pool_capacity_`.
    pub pool_: vector_PageMemoryRegion_ptr,
}

impl NormalPageMemoryPool {
    #[inline]
    pub unsafe fn new() -> Self { Self { pool_: vector_PageMemoryRegion_ptr::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_PageMemoryRegion_ptr::dtor(&raw mut (*this).pool_); }

    // Returns the number of entries pooled.
    #[inline]
    pub unsafe fn pooled(this: *const Self) -> usize { vector_PageMemoryRegion_ptr::size(&raw const (*this).pool_) }

    #[inline]
    pub unsafe fn get_raw_pool_for_testing(this: *mut Self) -> *mut vector_PageMemoryRegion_ptr {
        &raw mut (*this).pool_
    }
}

// A backend that is used for allocating and freeing normal and large pages.
//
// Internally maintains a set of PageMemoryRegions. The backend keeps its used
// regions alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageBackend {
    // Guards against concurrent uses of `Lookup()`.
    pub mutex_: Mutex,
    pub normal_page_allocator_: *mut PageAllocator,
    pub large_page_allocator_: *mut PageAllocator,
    // A PageMemoryRegion for a normal page is kept alive by the
    // `normal_page_memory_regions_` and as such is always present there.
    // It's present in:
    //  - `page_pool_` when it's not used (and available for allocation),
    //  - `page_memory_region_tree_` when used (i.e. allocated).
    pub page_pool_: NormalPageMemoryPool,
    pub page_memory_region_tree_: PageMemoryRegionTree,
    pub normal_page_memory_regions_: unordered_map_6e0e,
    pub large_page_memory_regions_: unordered_map_6e0e,
}

impl rt::Destroy for PageBackend {
    #[inline(always)]
    unsafe fn destroy(this: *mut PageBackend) { PageBackend::dtor(this) }
}

impl PageBackend {
    #[inline]
    pub unsafe fn get_page_memory_region_tree_for_testing(this: *mut Self) -> *mut PageMemoryRegionTree {
        &raw mut (*this).page_memory_region_tree_
    }

    #[inline]
    pub unsafe fn page_pool(this: *mut Self) -> *mut NormalPageMemoryPool { &raw mut (*this).page_pool_ }
}

impl PageMemoryRegionTree {
    #[inline]
    pub unsafe fn Lookup(this: *const Self, address: *const u8) -> *mut PageMemoryRegion {
        let it = map_const_u8_ptr_15b2::upper_bound(&raw const (*this).set_, &raw const address);
        // This check also covers set_.size() > 0, since for empty container it is
        // guaranteed that begin() == end().
        if op_eq___map_const_iterator_ad15_ref(it, map_const_u8_ptr_15b2::begin(&raw const (*this).set_)) {
            return std::ptr::null_mut::<PageMemoryRegion>();
        }
        let result = (*__map_const_iterator_ad15::op_arrow(&next_8b09(it, -1))).second;
        if address < PageMemoryRegion::region(result).end() as *const u8 {
            return result;
        }
        std::ptr::null_mut::<PageMemoryRegion>()
    }
}

impl PageBackend {
    #[inline]
    pub unsafe fn Lookup(this: *const Self, address: *const u8) -> *mut u8 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let pmr = PageMemoryRegionTree::Lookup(&raw const (*this).page_memory_region_tree_, address);
        if !pmr.is_null() { PageMemoryRegion::Lookup(pmr, address) } else { std::ptr::null_mut::<u8>() }
    }
}
