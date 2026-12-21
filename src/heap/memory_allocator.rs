// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-allocator.cc, src/heap/memory-allocator.h

use crate::imports::madvise;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PageAllocatorSharedMemory,
    PageAllocatorSharedMemoryMapping,
};
use crate::lib::atomic::{MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::iterator::next;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{OptionalMemoryChunkAllocationResult, OptionalVirtualMemory, optional_3};
use crate::lib::set::SetMemoryChunk;
use crate::lib::tree::{__tree_node, ne_tree_const_iterator};
use crate::lib::unordered_set::UnorderedSetMemoryChunk;
use crate::lib::vector::vector;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bits::{is_power_of_two_usize, which_power_of_two};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_5, check_null};
use crate::src::base::macros::round_up_usize;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::{AllocationHint, AllocationSpace, Executability, PageSize, ZAP_VALUE};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::{CodePageMemoryModificationScopeForDebugging, Heap};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::memory_pool::{MemoryPool, PooledPage, PooledPageResult};
use crate::src::heap::mutable_page::{CastTraitsMutablePage, MutablePage};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace};
use crate::src::heap::spaces::Space;
use crate::src::heap::zapping::{should_zap_garbage, zap_block};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::logging::log::log;
use crate::src::objects::casting::try_cast_base_page;
use crate::src::utils::allocation::{VirtualMemory, commit_page_size, free_pages};
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::page_allocator::SharedMemory;
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_usize_isize};

/// `MemoryAllocator` provides infrastructure to allocate and release pages of
/// different kinds. It sits between higher level V8 spaces and
/// the OS or a memory pool.  It is designed to be Isolate-local which means that
/// pages never get reused across Isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocator {
    pub isolate: Ptr<Isolate>,
    /// Page allocator used for allocating data pages. Depending on the
    /// configuration it may be a page allocator instance provided by v8::Platform
    /// or a BoundedPageAllocator (when pointer compression is enabled).
    pub data_page_allocator: Ptr<PageAllocator>,
    /// Allocator for read-only pages.
    pub read_only_page_allocator: Ptr<PageAllocator>,
    /// Page allocator used for allocating code pages. Depending on the
    /// configuration it may be a page allocator instance provided by v8::Platform
    /// or a BoundedPageAllocator from Heap::code_range (when pointer compression
    /// is enabled or on those 64-bit architectures where pc-relative 32-bit
    /// displacement can be used for call and jump instructions).
    pub code_page_allocator: Ptr<PageAllocator>,
    /// Page allocator used for allocating trusted pages. When the sandbox is
    /// enabled, trusted pages are allocated outside of the sandbox so that their
    /// content cannot be corrupted by an attacker. When the sandbox is disabled,
    /// this is the same as data_page_allocator.
    pub trusted_page_allocator: Ptr<PageAllocator>,
    /// Maximum space size in bytes.
    pub capacity: usize,
    /// Allocated space size in bytes.
    pub size: atomic<usize, __atomic_base<usize>>,
    /// Allocated executable space size in bytes.
    pub size_executable: atomic<usize, __atomic_base<usize>>,
    /// We keep the lowest and highest addresses allocated as a quick way
    /// of determining that pointers are outside the heap. The estimate is
    /// conservative, i.e. not all addresses in 'allocated' space are allocated
    /// to our heap. The range is [lowest, highest[, inclusive on the low end
    /// and exclusive on the high end. Addresses are distinguished between
    /// executable and not-executable, as they may generally be placed in distinct
    /// areas of the heap.
    pub lowest_not_executable_ever_allocated: atomic<usize, __atomic_base<usize>>,
    pub highest_not_executable_ever_allocated: atomic<usize, __atomic_base<usize>>,
    pub lowest_executable_ever_allocated: atomic<usize, __atomic_base<usize>>,
    pub highest_executable_ever_allocated: atomic<usize, __atomic_base<usize>>,
    pub reserved_chunk_at_virtual_memory_limit: OptionalVirtualMemory,
    pub pool: Ptr<MemoryPool>,
    /// Allocated normal and large pages are stored here, to be used during
    /// conservative stack scanning.
    pub normal_pages: UnorderedSetMemoryChunk,
    pub large_pages: SetMemoryChunk,
    pub chunks_mutex: Mutex,
    /// Delayed pages that can be returned with `release_delayed_pages()`. Until
    /// returned they are kept locally to this allocator essentially making them
    /// private to this Isolate. This is useful for callers that want to eventually
    /// free memory but want to keep the memory Isolate-local until it is returned.
    ///
    /// Set of regular pages that are delayed then pool. Delayed pages can be
    /// immediately reused for allocations.
    pub delayed_then_pooled_pages: vector<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>,
    /// Set of large delayed then pooled pages. Delayed pages cannot be reused (not
    /// implemented).
    pub delayed_then_pooled_large_pages: vector<Ptr<LargePage>, allocator<Ptr<LargePage>>>,
    /// Set of delayed then released pages. No reuse is possible here.
    pub delayed_then_released_pages: vector<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>,
    /// Pages that the old and the new space have taken since the last call of
    /// prepare_pages(), from the pool or from the system.
    pub taken_pages: atomic<usize, __atomic_base<usize>>,
}

impl MemoryAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.delayed_then_released_pages.destroy();
        self.delayed_then_pooled_large_pages.destroy();
        self.delayed_then_pooled_pages.destroy();
        self.chunks_mutex.destroy();
        self.large_pages.destroy();
        self.normal_pages.destroy();
        self.reserved_chunk_at_virtual_memory_limit.destroy();
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationMode {
    /// Regular allocation path. Does not use pooled or delayed pages.
    Regular,
    /// Tries allocating a page from delayed and pooled pages before allocating a
    /// new page.
    TryDelayedAndPooled,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryAllocatorFreeMode {
    /// Frees page immediately on the main thread.
    Immediately,
    /// Allows the page to be pooled. Pooling may fail for various reasons. E.g.,
    /// the page pool may be disabled or some pooling quotas may be reached.
    Pool,
    /// Requires that freeing the page is delayed until `release_delayed_pages()`
    /// is called. Such pages can be reused for allocation but since they are not
    /// shared globally the caller is guaranteed that the pages stays around
    /// temporarily. This is necessary for e.g. pointers updating that needs
    /// freed pages to still stay around.
    DelayThenRelease,
    /// Same as `DelayThenRelease` with the difference that pages are pooled
    /// instead of released after delaying.
    DelayThenPool,
}

/// Used to store all data about MemoryChunk allocation, e.g. in
/// allocate_uninitialized_chunk.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkAllocationResult {
    pub chunk: Ptr<rt::c_void>,
    /// If we reuse a pooled chunk return the metadata allocation here to be
    /// reused.
    pub optional_metadata: Ptr<rt::c_void>,
    pub size: usize,
    pub area_start: usize,
    pub area_end: usize,
    pub reservation: VirtualMemory,
}

impl rt::Destroy for MemoryChunkAllocationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryChunkAllocationResult) { MemoryChunkAllocationResult::destroy(&*this) }
}

impl MemoryAllocator {
    #[inline(always)]
    // DCHECK_LT(0, commit_page_size);
    pub unsafe fn get_commit_page_size() -> isize { *COMMIT_PAGE_SIZE.p() as isize }

    #[inline(always)]
    // DCHECK_LT(0, commit_page_size_bits);
    pub unsafe fn get_commit_page_size_bits() -> isize { *COMMIT_PAGE_SIZE_BITS.p() as isize }

    /// Returns allocated spaces in bytes.
    #[inline]
    pub unsafe fn size(&self) -> usize { self.size.to_value() }

    /// Returns allocated executable spaces in bytes.
    #[inline]
    pub unsafe fn size_executable(&self) -> usize { self.size_executable.to_value() }

    /// Returns the maximum available bytes of heaps.
    #[inline]
    pub unsafe fn available(&self) -> usize {
        let size = self.size();
        if self.capacity < size { 0 } else { self.capacity.wrapping_sub(size) }
    }

    /// Returns an indication of whether a pointer is in a space that has
    /// been allocated by this MemoryAllocator. It is conservative, allowing
    /// false negatives (i.e., if a pointer is outside the allocated space, it may
    /// return false) but not false positives (i.e., if a pointer is inside the
    /// allocated space, it will definitely return false).
    #[inline(always)]
    pub unsafe fn is_outside_allocated_space(&self, address: usize) -> bool {
        self.is_outside_allocated_space_with_executable(address, Executability::NOT_EXECUTABLE)
            && self.is_outside_allocated_space_with_executable(address, Executability::EXECUTABLE)
    }

    #[inline(always)]
    pub unsafe fn is_outside_allocated_space_with_executable(&self, address: usize, executable: Executability) -> bool {
        match executable {
            Executability::NOT_EXECUTABLE => {
                address < self.lowest_not_executable_ever_allocated.to_value()
                    || address >= self.highest_not_executable_ever_allocated.to_value()
            }
            Executability::EXECUTABLE => {
                address < self.lowest_executable_ever_allocated.to_value()
                    || address >= self.highest_executable_ever_allocated.to_value()
            }
        }
    }

    /// Page allocator instance for allocating non-executable pages.
    /// Guaranteed to be a valid pointer.
    #[inline]
    pub unsafe fn data_page_allocator(&self) -> Ptr<PageAllocator> { self.data_page_allocator }

    /// Page allocator instance for allocating executable pages.
    /// Guaranteed to be a valid pointer.
    #[inline]
    pub unsafe fn code_page_allocator(&self) -> Ptr<PageAllocator> { self.code_page_allocator }

    /// Returns page allocator suitable for allocating pages for the given space.
    #[inline]
    pub unsafe fn page_allocator(&self, space: AllocationSpace) -> Ptr<PageAllocator> {
        match space {
            AllocationSpace::RO_SPACE => self.read_only_page_allocator,
            AllocationSpace::CODE_SPACE | AllocationSpace::CODE_LO_SPACE => self.code_page_allocator,
            AllocationSpace::TRUSTED_SPACE
            | AllocationSpace::SHARED_TRUSTED_SPACE
            | AllocationSpace::TRUSTED_LO_SPACE
            | AllocationSpace::SHARED_TRUSTED_LO_SPACE => self.trusted_page_allocator,
            AllocationSpace::NEW_SPACE
            | AllocationSpace::NEW_LO_SPACE
            | AllocationSpace::OLD_SPACE
            | AllocationSpace::LO_SPACE
            | AllocationSpace::SHARED_SPACE
            | AllocationSpace::SHARED_LO_SPACE => self.data_page_allocator,
        }
    }
}

impl MemoryChunkAllocationResult {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().chunk = other.chunk;
        self.m().optional_metadata = other.optional_metadata;
        self.m().size = other.size;
        self.m().area_start = other.area_start;
        self.m().area_end = other.area_end;
        self.reservation.construct_move(other.reservation.p());
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().chunk = other.chunk;
        self.m().optional_metadata = other.optional_metadata;
        self.m().size = other.size;
        self.m().area_start = other.area_start;
        self.m().area_end = other.area_end;
        self.reservation.assign_move(other.reservation.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.reservation.destroy(); }
}

impl MemoryAllocator {
    #[inline]
    pub unsafe fn memory_pool(&self) -> Ptr<MemoryPool> { self.pool }

    /// Internal allocation method for all pages/memory chunks. Returns data about
    /// the uninitialized memory region.
    #[inline]
    pub unsafe fn allocate_uninitialized_chunk(
        &self,
        ret: Ptr<OptionalMemoryChunkAllocationResult>,
        space: Ptr<BaseSpace>,
        area_size: usize,
        executable: Executability,
        page_size: PageSize,
        hint: AllocationHint,
    ) {
        self.allocate_uninitialized_chunk_at(ret, space, area_size, executable, NULL_ADDRESS, page_size, hint);
    }
}

pub static COMMIT_PAGE_SIZE: rt::Global<usize> = rt::Global::new(0);

pub static COMMIT_PAGE_SIZE_BITS: rt::Global<usize> = rt::Global::new(0);

impl MemoryAllocator {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        code_page_allocator: Ptr<PageAllocator>,
        trusted_page_allocator: Ptr<PageAllocator>,
        page_pool: Ptr<MemoryPool>,
        capacity: usize,
    ) {
        self.m().isolate = isolate;
        self.m().data_page_allocator = isolate.page_allocator();
        self.m().read_only_page_allocator = IsolateGroup::current().read_only_page_allocator();
        self.m().code_page_allocator = code_page_allocator;
        self.m().trusted_page_allocator = trusted_page_allocator;
        self.m().capacity = round_up_usize(capacity, NormalPage::PAGE_SIZE as isize);
        self.m().size = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().size_executable = atomic::<usize, __atomic_base<usize>>::from_value(0);
        self.m().lowest_not_executable_ever_allocated = atomic::<usize, __atomic_base<usize>>::from_value(usize::MAX);
        self.m().highest_not_executable_ever_allocated =
            atomic::<usize, __atomic_base<usize>>::from_value(NULL_ADDRESS);
        self.m().lowest_executable_ever_allocated = atomic::<usize, __atomic_base<usize>>::from_value(usize::MAX);
        self.m().highest_executable_ever_allocated = atomic::<usize, __atomic_base<usize>>::from_value(NULL_ADDRESS);
        self.m().reserved_chunk_at_virtual_memory_limit = OptionalVirtualMemory::new();
        self.m().pool = page_pool;
        self.m().normal_pages = UnorderedSetMemoryChunk::new();
        self.large_pages.construct();
        self.chunks_mutex.construct();
        self.m().delayed_then_pooled_pages = vector::<Ptr<NormalPage>, allocator<Ptr<NormalPage>>>::new();
        self.m().delayed_then_pooled_large_pages = vector::<Ptr<LargePage>, allocator<Ptr<LargePage>>>::new();
        self.m().delayed_then_released_pages = vector::<Ptr<MutablePage>, allocator<Ptr<MutablePage>>>::new();
        self.m().taken_pages = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::dcheck!(!self.data_page_allocator.is_null());
        rt::dcheck!(!self.read_only_page_allocator.is_null());
        rt::dcheck!(!self.code_page_allocator.is_null());
        rt::dcheck!(!self.trusted_page_allocator.is_null());
    }

    pub unsafe fn tear_down(&self) {
        let pool = self.memory_pool();
        if !pool.is_null() {
            pool.release_on_tear_down(self.isolate);
            rt::dcheck!(pool.get_count(self.isolate) == 0);
        }
        // Check that spaces were torn down before MemoryAllocator.
        // DCHECK_EQ(size, 0u);
        // TODO(gc) this will be true again when we fix FreeMemory.
        // DCHECK_EQ(0, size_executable);
        self.m().capacity = 0;
        if self.reserved_chunk_at_virtual_memory_limit.to_bool() {
            self.reserved_chunk_at_virtual_memory_limit.arrow_mut_2().free();
        }
        self.m().code_page_allocator = Ptr::null();
        self.m().data_page_allocator = Ptr::null();
        self.m().read_only_page_allocator = Ptr::null();
        self.m().trusted_page_allocator = Ptr::null();
    }

    pub unsafe fn get_pooled_chunks_count(&self) -> usize {
        if !self.memory_pool().is_null() { self.memory_pool().get_count(self.isolate) } else { 0 }
    }

    pub unsafe fn get_shared_pooled_chunks_count(&self) -> usize {
        if !self.memory_pool().is_null() { self.memory_pool().get_shared_count() } else { 0 }
    }

    pub unsafe fn get_total_pooled_chunks_count(&self) -> usize {
        if !self.memory_pool().is_null() { self.memory_pool().get_total_count() } else { 0 }
    }

    pub unsafe fn release_pooled_chunks_immediately(&self) {
        let pool = self.memory_pool();
        if !pool.is_null() {
            pool.release_immediately(self.isolate);
        }
    }

    /// Frees the given memory region.
    pub unsafe fn free_memory_region(&self, page_allocator: Ptr<PageAllocator>, base: usize, size: usize) {
        free_pages(page_allocator, Ptr::new(base as *mut rt::c_void), size);
    }
}

pub unsafe fn handle_allocation_failure(heap: Ptr<Heap>, executable: Executability) -> usize {
    if !heap.deserialization_complete() {
        heap.fatal_process_out_of_memory(if matches!(executable, Executability::EXECUTABLE) {
            c"Executable MemoryChunk allocation failed during deserialization.".p()
        } else {
            c"MemoryChunk allocation failed during deserialization.".p()
        });
    }
    NULL_ADDRESS
}

impl MemoryAllocator {
    /// Internal raw allocation method that allocates an aligned MemoryChunk and
    /// sets the right memory permissions.
    pub unsafe fn allocate_aligned_memory(
        &self,
        chunk_size: usize,
        area_size: usize,
        alignment: usize,
        space: AllocationSpace,
        executable: Executability,
        address_hint: Ptr<rt::c_void>,
        controller: Ptr<VirtualMemory>,
        page_size: PageSize,
        hint: AllocationHint,
    ) -> usize {
        rt::dcheck!(
            matches!(space, AllocationSpace::CODE_SPACE | AllocationSpace::CODE_LO_SPACE)
                == matches!(executable, Executability::EXECUTABLE)
        );
        let page_allocator = self.page_allocator(space);
        rt::dcheck!(area_size < chunk_size);
        let permissions: PageAllocatorPermission = if matches!(executable, Executability::EXECUTABLE) {
            MutablePage::get_code_modification_permission()
        } else {
            PageAllocatorPermission::ReadWrite
        };
        let mut page_allocation_hint = PageAllocatorAllocationHint::new().with_address(address_hint);
        if hint.may_grow() {
            page_allocation_hint = page_allocation_hint.with_may_grow();
        }
        rt::object!(
            reservation = VirtualMemory::construct_with_page_allocator(
                page_allocator,
                chunk_size,
                page_allocation_hint,
                alignment,
                permissions
            )
        );
        if !reservation.is_reserved() {
            return handle_allocation_failure(self.isolate.heap_mut(), executable);
        }
        // We cannot use the last chunk in the address space because we would
        // overflow when comparing top and limit if this chunk is used for a
        // linear allocation area.
        if reservation.address().wrapping_add(chunk_size) == 0 {
            check!(!self.reserved_chunk_at_virtual_memory_limit.to_bool(), c"!reserved_chunk_at_virtual_memory_limit_");
            self.reserved_chunk_at_virtual_memory_limit.assign_value(reservation);
            check_5!(self.reserved_chunk_at_virtual_memory_limit, c"reserved_chunk_at_virtual_memory_limit_");
            // Retry reserve virtual memory.
            {
                rt::object!(
                    t = VirtualMemory::construct_with_page_allocator(
                        page_allocator,
                        chunk_size,
                        page_allocation_hint,
                        alignment,
                        permissions
                    )
                );
                reservation.assign_move(t);
            }
            if !reservation.is_reserved() {
                return handle_allocation_failure(self.isolate.heap_mut(), executable);
            }
        }
        let base = reservation.address();
        // The sandbox reservation is marked MADV_DONTDUMP so that its multi-TB
        // virtual range doesn't force the kernel to walk the whole thing on crash.
        // Re-mark committed heap chunks as dumpable so crash investigations still
        // see live objects. Harmless no-op for chunks outside the sandbox.
        madvise(Ptr::new(base as *mut rt::c_void).raw(), chunk_size, 17);
        if matches!(executable, Executability::EXECUTABLE) {
            ThreadIsolation::register_jit_page(base, chunk_size);
        }
        self.update_allocated_space_limits(base, base.wrapping_add(chunk_size), executable);
        controller.assign_move(reservation);
        base
    }

    /// Computes the size of a MemoryChunk from the size of the object_area.
    pub unsafe fn compute_chunk_size(area_size: usize, space: AllocationSpace) -> usize {
        //
        // +----------------------------+<- base aligned at MemoryChunk::ALIGNMENT
        // |          Header            |
        // +----------------------------+<- area_start (base + area_start)
        // |           Area             |
        // +----------------------------+<- area_end (area_start + area_size)
        // |  Committed but not used    |
        // +----------------------------+<- base + chunk_size
        //

        round_up_usize(
            MemoryChunkLayout::object_start_offset_in_memory_chunk(space).wrapping_add(area_size),
            Self::get_commit_page_size(),
        )
    }

    pub unsafe fn allocate_uninitialized_chunk_at(
        &self,
        ret: Ptr<OptionalMemoryChunkAllocationResult>,
        space: Ptr<BaseSpace>,
        area_size: usize,
        executable: Executability,
        hint: usize,
        page_size: PageSize,
        allocation_hint: AllocationHint,
    ) {
        rt::object!(reservation = VirtualMemory::construct());
        let chunk_size = Self::compute_chunk_size(area_size, space.identity());
        rt::dcheck!(rt::rem(chunk_size, Self::get_commit_page_size() as usize) == 0);
        let base = self.allocate_aligned_memory(
            chunk_size,
            area_size,
            MemoryChunk::get_alignment_for_allocation() as usize,
            space.identity(),
            executable,
            Ptr::new(hint as *mut rt::c_void),
            reservation,
            page_size,
            allocation_hint,
        );
        if base == NULL_ADDRESS {
            *ret.m() = OptionalMemoryChunkAllocationResult::new();
            return;
        }
        self.size.add_assign(reservation.size());
        // Update executable memory size.
        if matches!(executable, Executability::EXECUTABLE) {
            self.size_executable.add_assign(reservation.size());
        }
        if should_zap_garbage() {
            if matches!(executable, Executability::EXECUTABLE) {
                rt::object!(
                    memory_write_scope = CodePageMemoryModificationScopeForDebugging::construct_with_heap(
                        self.isolate.heap_mut(),
                        reservation,
                        AddressRegion::with_address(base, chunk_size)
                    )
                );
                zap_block(base, chunk_size, ZAP_VALUE);
            } else {
                rt::dcheck!(matches!(executable, Executability::NOT_EXECUTABLE));
                // Zap both page header and object area at once. No guard page in-between.
                zap_block(base, chunk_size, ZAP_VALUE);
            }
        }
        if V8_FLAGS.log.to_value() {
            self.isolate.v8_file_logger().new_event(c"MemoryChunk".p(), Ptr::new(base as *mut rt::c_void), chunk_size);
        }
        let area_start = base.wrapping_add(MemoryChunkLayout::object_start_offset_in_memory_chunk(space.identity()));
        let area_end = area_start.wrapping_add(area_size);
        rt::temp!(t, MemoryChunkAllocationResult);
        ret.construct_from_value({
            let v = t.p();
            v.m().chunk = Ptr::new(base as *mut rt::c_void);
            v.m().optional_metadata = Ptr::null();
            v.m().size = chunk_size;
            v.m().area_start = area_start;
            v.m().area_end = area_end;
            v.reservation.construct_move(reservation);
            t.live()
        });
    }

    /// Partially release |bytes_to_free| bytes starting at |start_free|. Note that
    /// internally memory is freed from |start_free| to the end of the reservation.
    /// Additional memory beyond the page is not accounted though, so
    /// |bytes_to_free| is computed by the caller.
    pub unsafe fn partial_free_memory(
        &self,
        chunk: Ptr<BasePage>,
        start_free: usize,
        bytes_to_free: usize,
        new_area_end: usize,
    ) {
        let reservation = chunk.reserved_memory();
        rt::dcheck!(reservation.is_reserved());
        chunk.set_size(chunk.size().wrapping_sub(bytes_to_free));
        chunk.set_area_end(new_area_end);
        if chunk.is_executable() {
            // Add guard page at the end.
            let page_size = Self::get_commit_page_size() as usize;
            rt::dcheck!(0 == rt::rem(chunk.area_end(), page_size));
            rt::dcheck!(chunk.chunk_address().wrapping_add(chunk.size()) == chunk.area_end());
            check!(
                reservation.set_permissions(chunk.area_end(), page_size, PageAllocatorPermission::NoAccess),
                c"reservation->SetPermissions(chunk->area_end(), page_size, PageAllocator::kNoAccess)"
            );
        }
        // On e.g. Windows, a reservation may be larger than a page and releasing
        // partially starting at |start_free| will also release the potentially
        // unused part behind the current page.
        let released_bytes = reservation.release(start_free);
        // DCHECK_GE(size, released_bytes);
        self.size.sub_assign(released_bytes);
    }

    pub unsafe fn unregister_shared_memory_chunk(&self, chunk: Ptr<BasePage>) {
        let reservation = chunk.reserved_memory();
        let size: usize = if reservation.is_reserved() { reservation.size() } else { chunk.size() };
        // DCHECK_GE(size, static_cast<size_t>(size));
        self.size.sub_assign(size);
    }

    pub unsafe fn unregister_memory_chunk(&self, base_page: Ptr<BasePage>) {
        let chunk = base_page.chunk_mut();
        // DCHECK(!base_page->is_unregistered());
        let reservation = base_page.reserved_memory();
        let size: usize = if reservation.is_reserved() { reservation.size() } else { base_page.size() };
        // DCHECK_GE(size, static_cast<size_t>(size));
        self.size.sub_assign(size);
        if base_page.is_executable() {
            // DCHECK_GE(size_executable, size);
            self.size_executable.sub_assign(size);
            ThreadIsolation::unregister_jit_page(chunk.address(), base_page.size());
        }
        // For non-RO pages we want to set them as UNREGISTERED to allow actually
        // freeing them.
        let mut page = Ptr::<MutablePage>::null();
        if try_cast_base_page::<_, CastTraitsMutablePage>(base_page, page.p()) {
            page.set_is_unregistered();
        }
    }

    /// Performs all necessary bookkeeping to free the memory, but does not free
    /// it.
    pub unsafe fn unregister_mutable_memory_chunk(&self, page: Ptr<MutablePage>) {
        self.unregister_memory_chunk(page.cast());
    }

    pub unsafe fn unregister_read_only_page(&self, page: Ptr<ReadOnlyPage>) {
        rt::dcheck!(!BasePage::is_executable(&*page));
        self.unregister_memory_chunk(page.cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn free_read_only_page(&self, chunk: Ptr<ReadOnlyPage>) {
        // DCHECK(!chunk->is_pre_freed());
        log!(self.isolate, delete_event(c"MemoryChunk".p(), chunk.cast()));
        self.unregister_shared_memory_chunk(chunk.cast());
        let allocator = self.page_allocator(AllocationSpace::RO_SPACE);
        let reservation = chunk.reserved_memory();
        if reservation.is_reserved() {
            reservation.free();
        } else {
            // Only read-only pages can have a non-initialized reservation object. This
            // happens when the pages are remapped to multiple locations and where the
            // reservation would therefore be invalid.
            self.free_memory_region(
                allocator,
                chunk.chunk_address(),
                round_up_usize(chunk.size(), allocator.allocate_page_size() as isize),
            );
        }
        if !chunk.is_null() {
            chunk.destroy();
            rt::operator_delete(chunk.cast::<rt::c_void>());
        }
    }

    /// pre_free_memory logically frees the object, i.e., it unregisters the
    /// memory, logs a delete event and adds the chunk to remembered unmapped
    /// pages.
    pub unsafe fn pre_free_memory(&self, chunk_metadata: Ptr<MutablePage>) {
        // DCHECK(!chunk_metadata->is_pre_freed());
        log!(self.isolate, delete_event(c"MemoryChunk".p(), chunk_metadata.cast()));
        self.record_memory_chunk_destroyed(chunk_metadata.cast());
        self.unregister_mutable_memory_chunk(chunk_metadata);
        self.isolate
            .heap_mut()
            .remember_unmapped_page(chunk_metadata.raw() as usize, chunk_metadata.is_evacuation_candidate());
        chunk_metadata.release_all_allocated_memory();
        chunk_metadata.set_is_pre_freed();
    }

    /// perform_free_memory can be called concurrently when PreFree was executed
    /// before.
    pub unsafe fn perform_free_memory(&self, chunk_metadata: Ptr<MutablePage>) {
        // DCHECK(chunk_metadata->is_unregistered());
        // DCHECK(chunk_metadata->is_pre_freed());
        rt::dcheck!(!BasePage::is_read_only_page(&*chunk_metadata));
        Self::delete_memory_chunk(chunk_metadata);
    }

    pub unsafe fn free(&self, mode: MemoryAllocatorFreeMode, page_metadata: Ptr<MutablePage>) {
        self.pre_free_memory(page_metadata);
        match mode {
            MemoryAllocatorFreeMode::Immediately => {
                self.perform_free_memory(page_metadata);
            }
            MemoryAllocatorFreeMode::DelayThenPool | MemoryAllocatorFreeMode::DelayThenRelease => 'switch: {
                if mode == MemoryAllocatorFreeMode::DelayThenPool {
                    if !self.memory_pool().is_null() {
                        if page_metadata.is_large() {
                            self.delayed_then_pooled_large_pages.push_back_move(page_metadata.cast());
                        } else {
                            self.delayed_then_pooled_pages.push_back_move(page_metadata.cast());
                        }
                        break 'switch;
                    }
                }
                self.delayed_then_released_pages.push_back_copy(page_metadata);
            }
            MemoryAllocatorFreeMode::Pool => {
                let pool = self.memory_pool();
                if !pool.is_null() {
                    (*pool).add(self.isolate, page_metadata);
                } else {
                    self.perform_free_memory(page_metadata);
                }
            }
        }
    }

    /// To be called after a garbage collection. Gets as many pages ready for the
    /// old and the new space, concurrently, as they have taken since the last call,
    /// but not more than are worth the memory in a heap of this size.
    pub unsafe fn prepare_pages(&self) {
        // At most 1/32 of the heap: in a small one these pages would be a large part
        // of all memory, and its pauses are short without them.
        let count = self.taken_pages.exchange(0, MEMORY_ORDER_RELAXED).min(self.size() / HEAP_SIZE_PER_PAGE);
        if count > 0 && !self.memory_pool().is_null() {
            self.memory_pool().prepare_pages(count);
        }
    }
}

/// At most 1/32 of the heap: in a small one these pages would be a large part
/// of all memory, and its pauses are short without them.
pub const HEAP_SIZE_PER_PAGE: usize = (32 * NormalPage::PAGE_SIZE) as usize;

impl MemoryAllocator {
    pub unsafe fn release_delayed_pages(&self) {
        for delayed_page in
            rt::values(self.delayed_then_released_pages.begin_mut().__i, self.delayed_then_released_pages.end_mut().__i)
        {
            self.perform_free_memory(delayed_page);
        }
        self.delayed_then_released_pages.clear();
        if self.memory_pool().is_null() {
            // DCHECK(delayed_then_pooled_pages.empty());
            // DCHECK(delayed_then_pooled_large_pages.empty());
            return;
        }
        for delayed_page in
            rt::values(self.delayed_then_pooled_pages.begin_mut().__i, self.delayed_then_pooled_pages.end_mut().__i)
        {
            (*self.memory_pool()).add(self.isolate, delayed_page.cast());
        }
        self.delayed_then_pooled_pages.clear();
        self.memory_pool().add_large(self.isolate, self.delayed_then_pooled_large_pages.p());
        // add_large() leaves pages that couldn't be pooled in the vector to be
        // released afterwards.
        for delayed_page in rt::values(
            self.delayed_then_pooled_large_pages.begin_mut().__i,
            self.delayed_then_pooled_large_pages.end_mut().__i,
        ) {
            self.perform_free_memory(delayed_page.cast());
        }
        self.delayed_then_pooled_large_pages.clear();
    }

    pub unsafe fn allocate_page(
        &self,
        alloc_mode: AllocationMode,
        space: Ptr<Space>,
        executable: Executability,
    ) -> Ptr<NormalPage> {
        let size = MemoryChunkLayout::allocatable_memory_in_memory_chunk(space.identity());
        rt::scoped!(OptionalMemoryChunkAllocationResult, chunk_info = OptionalMemoryChunkAllocationResult::new());
        if matches!(alloc_mode, AllocationMode::TryDelayedAndPooled) {
            rt::dcheck!(matches!(executable, Executability::NOT_EXECUTABLE));
            self.taken_pages.fetch_add(1, MEMORY_ORDER_RELAXED);
            rt::object!(
                OptionalMemoryChunkAllocationResult,
                t = self.allocate_uninitialized_page_from_delayed_or_pool(space)
            );
            chunk_info.assign_move_optional_move(t);
        }
        if !chunk_info.to_bool_2() {
            rt::object!(
                OptionalMemoryChunkAllocationResult,
                t = self.allocate_uninitialized_chunk(
                    space.cast(),
                    size,
                    executable,
                    PageSize::Regular,
                    AllocationHint::new()
                )
            );
            chunk_info.assign_move_optional_move(t);
        }
        if !chunk_info.to_bool_2() {
            return Ptr::null();
        }
        let mut trusted_flags = <Flags<MemoryChunkFlag, usize>>::new();
        if chunk_info.arrow_mut().optional_metadata.is_null() {
            chunk_info.arrow_mut().m().optional_metadata = rt::malloc(size_of::<NormalPage>());
        }
        let metadata: Ptr<NormalPage> = {
            let p = chunk_info.arrow_mut().optional_metadata.cast::<NormalPage>();
            rt::temp!(t, VirtualMemory);
            p.construct(
                self.isolate.heap_mut(),
                space.cast(),
                chunk_info.arrow_mut().size,
                chunk_info.arrow_mut().area_start,
                chunk_info.arrow_mut().area_end,
                {
                    t.p().construct_move(chunk_info.arrow_mut().reservation.p());
                    t.live()
                },
                executable,
                trusted_flags.p(),
            );
            p
        };
        if !matches!(executable, Executability::NOT_EXECUTABLE) {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize a new MemoryChunk.".p()));
            chunk_info.arrow_mut().chunk.cast::<MemoryChunk>().construct(trusted_flags, metadata.cast());
        } else {
            chunk_info.arrow_mut().chunk.cast::<MemoryChunk>().construct(trusted_flags, metadata.cast());
        }
        rt::dcheck!(MutablePage::is_liveness_clear(&*metadata));
        space.dyn_initialize_page(metadata.cast());
        self.record_memory_chunk_created(metadata.cast());
        metadata
    }

    pub unsafe fn allocate_read_only_page(&self, space: Ptr<ReadOnlySpace>, hint: usize) -> Ptr<ReadOnlyPage> {
        rt::dcheck!(matches!(BaseSpace::identity(&*space), AllocationSpace::RO_SPACE));
        let size = MemoryChunkLayout::allocatable_memory_in_memory_chunk(AllocationSpace::RO_SPACE);
        rt::object!(
            OptionalMemoryChunkAllocationResult,
            chunk_info = self.allocate_uninitialized_chunk_at(
                space.cast(),
                size,
                Executability::NOT_EXECUTABLE,
                hint,
                PageSize::Regular,
                AllocationHint::new()
            )
        );
        if !chunk_info.to_bool_2() {
            return Ptr::null();
        }
        check_null!(chunk_info.arrow_mut().optional_metadata, c"(chunk_info->optional_metadata) == nullptr");
        let metadata: Ptr<ReadOnlyPage> = {
            let p = rt::operator_new(size_of::<ReadOnlyPage>()).cast::<ReadOnlyPage>();
            rt::temp!(t, VirtualMemory);
            p.construct(
                self.isolate.heap_mut(),
                space.cast(),
                chunk_info.arrow_mut().size,
                chunk_info.arrow_mut().area_start,
                chunk_info.arrow_mut().area_end,
                {
                    t.p().construct_move(chunk_info.arrow_mut().reservation.p());
                    t.live()
                },
            );
            p
        };
        chunk_info.arrow_mut().chunk.cast::<MemoryChunk>().construct(metadata.initial_flags(), metadata.cast());
        metadata
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn remap_shared_page(
        &self,
        shared_memory: Ptr<PageAllocatorSharedMemory>,
        new_address: usize,
    ) -> unique_ptr<PageAllocatorSharedMemoryMapping, default_delete<PageAllocatorSharedMemoryMapping>> {
        shared_memory.cast::<SharedMemory>().remap_to(Ptr::new(new_address as *mut rt::c_void))
    }
}

pub unsafe fn is_page_pool_supported_for_large_space(space: Ptr<LargeObjectSpace>) -> bool {
    let identity = space.identity();
    matches!(identity, AllocationSpace::NEW_LO_SPACE | AllocationSpace::LO_SPACE)
}

impl MemoryAllocator {
    pub unsafe fn allocate_large_page(
        &self,
        space: Ptr<LargeObjectSpace>,
        object_size: usize,
        executable: Executability,
        hint: AllocationHint,
    ) -> Ptr<LargePage> {
        rt::scoped!(OptionalMemoryChunkAllocationResult, chunk_info = OptionalMemoryChunkAllocationResult::new());
        if is_page_pool_supported_for_large_space(space) {
            rt::object!(
                OptionalMemoryChunkAllocationResult,
                t = self.try_allocate_uninitialized_large_page_from_pool(space.cast(), object_size)
            );
            chunk_info.assign_move_optional_move(t);
        }
        if !chunk_info.to_bool_2() {
            rt::object!(
                OptionalMemoryChunkAllocationResult,
                t = self.allocate_uninitialized_chunk(space.cast(), object_size, executable, PageSize::Large, hint)
            );
            chunk_info.assign_move_optional_move(t);
        }
        if !chunk_info.to_bool_2() {
            return Ptr::null();
        }
        let mut trusted_flags = <Flags<MemoryChunkFlag, usize>>::new();
        if chunk_info.arrow_mut().optional_metadata.is_null() {
            chunk_info.arrow_mut().m().optional_metadata = rt::malloc(size_of::<LargePage>());
        }
        let metadata: Ptr<LargePage> = {
            let p = chunk_info.arrow_mut().optional_metadata.cast::<LargePage>();
            rt::temp!(t, VirtualMemory);
            p.construct(
                self.isolate.heap_mut(),
                space.cast(),
                chunk_info.arrow_mut().size,
                chunk_info.arrow_mut().area_start,
                chunk_info.arrow_mut().area_end,
                {
                    t.p().construct_move(chunk_info.arrow_mut().reservation.p());
                    t.live()
                },
                executable,
                trusted_flags.p(),
            );
            p
        };
        if !matches!(executable, Executability::NOT_EXECUTABLE) {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize a new MemoryChunk.".p()));
            chunk_info.arrow_mut().chunk.cast::<MemoryChunk>().construct(trusted_flags, metadata.cast());
        } else {
            chunk_info.arrow_mut().chunk.cast::<MemoryChunk>().construct(trusted_flags, metadata.cast());
        }
        self.record_memory_chunk_created(metadata.cast());
        metadata
    }

    pub unsafe fn resize_large_page(
        &self,
        page: Ptr<LargePage>,
        old_object_size: usize,
        new_object_size: usize,
    ) -> bool {
        let old_reservation_size = page.reservation.size();
        let old_page_end = page.reservation.end();
        let new_area_end = page.area_start().wrapping_add(new_object_size);
        let new_page_end = round_up_usize(new_area_end, Self::get_commit_page_size());
        let new_page_size = new_page_end.wrapping_sub(page.chunk_address());
        if old_page_end == new_page_end {
            // We were able to grow the object without growing its owning page.
            page.set_area_end(new_area_end);
            return true;
        }
        // Currently we only support growing.
        rt::dcheck!(old_page_end < new_page_end);
        if !page.reservation.resize(page.chunk_address(), new_page_size, PageAllocatorPermission::ReadWrite) {
            return false;
        }
        page.set_area_end(new_area_end);
        page.set_size(new_page_size);
        self.update_allocated_space_limits(page.chunk_address(), new_page_end, Executability::NOT_EXECUTABLE);
        self.size.sub_assign(old_reservation_size);
        self.size.add_assign(page.reservation.size());
        true
    }

    /// See allocate_page for public interface. Note that currently we only
    /// support pools for NOT_EXECUTABLE pages of size MemoryChunk::kPageSize.
    pub unsafe fn allocate_uninitialized_page_from_delayed_or_pool(
        &self,
        ret: Ptr<OptionalMemoryChunkAllocationResult>,
        space: Ptr<Space>,
    ) {
        let mut maybe_result = optional_3::<PooledPageResult>::new();
        {
            let _guard = rt::scoped(MutexGuard::from_mutex(self.chunks_mutex.p()));
            if !self.delayed_then_pooled_pages.empty() {
                rt::dcheck!(!self.memory_pool().is_null());
                let metadata = *self.delayed_then_pooled_pages.back_mut();
                self.delayed_then_pooled_pages.pop_back();
                rt::object!(PooledPage, t = self.memory_pool().create_pooled_page(metadata));
                maybe_result.assign_value_4::<PooledPageResult>(Ptr::to(&mut t.to_result()));
            }
        }
        if !maybe_result.base.has_value_2() && !self.memory_pool().is_null() {
            maybe_result = self.memory_pool().remove(self.isolate);
        }
        if !maybe_result.base.has_value_2() {
            *ret.m() = OptionalMemoryChunkAllocationResult::new();
            return;
        }
        let size = NormalPage::PAGE_SIZE;
        let start = maybe_result.arrow_mut_2().uninitialized_chunk.begin();
        // Pooled pages are always regular data pages.
        rt::dcheck!(!matches!(BaseSpace::identity(&*space), AllocationSpace::CODE_SPACE));
        rt::dcheck!(!matches!(BaseSpace::identity(&*space), AllocationSpace::TRUSTED_SPACE));
        rt::scoped!(VirtualMemory, reservation = VirtualMemory::new(self.data_page_allocator(), start, size as usize));
        if should_zap_garbage() {
            zap_block(start, size as usize, ZAP_VALUE);
        }
        self.size.add_assign(size as usize);
        self.update_allocated_space_limits(start, start.wrapping_add(size as usize), Executability::NOT_EXECUTABLE);
        let area_start = start.wrapping_add(MemoryChunkLayout::object_start_offset_in_memory_chunk(space.identity()));
        let area_end = start.wrapping_add(size as usize);
        rt::temp!(t, MemoryChunkAllocationResult);
        ret.construct_from_value({
            let v = t.p();
            v.m().chunk = Ptr::new(maybe_result.arrow_mut_2().uninitialized_chunk.begin() as *mut rt::c_void);
            v.m().optional_metadata = maybe_result.arrow_mut_2().uninitialized_metadata;
            v.m().size = size as usize;
            v.m().area_start = area_start;
            v.m().area_end = area_end;
            v.reservation.construct_move(reservation.p());
            t.live()
        });
    }

    pub unsafe fn try_allocate_uninitialized_large_page_from_pool(
        &self,
        ret: Ptr<OptionalMemoryChunkAllocationResult>,
        space: Ptr<Space>,
        object_size: usize,
    ) {
        if self.memory_pool().is_null() {
            *ret.m() = OptionalMemoryChunkAllocationResult::new();
            return;
        }
        let object_start_offset = MemoryChunkLayout::object_start_offset_in_memory_chunk(space.identity());
        // Select a pooled large page which can store |object_size| bytes. In case the
        // page is larger than necessary, the next full GC will trim down its size.
        let maybe_result = self.memory_pool().remove_large(self.isolate, object_start_offset.wrapping_add(object_size));
        if !maybe_result.base.has_value_2() {
            *ret.m() = OptionalMemoryChunkAllocationResult::new();
            return;
        }
        let start = maybe_result.arrow_mut_2().uninitialized_chunk.begin();
        let size = maybe_result.arrow_mut_2().uninitialized_chunk.size();
        let area_start = start.wrapping_add(object_start_offset);
        let area_end = start.wrapping_add(size);
        rt::scoped!(VirtualMemory, reservation = VirtualMemory::new(self.data_page_allocator(), start, size));
        if should_zap_garbage() {
            zap_block(start, size, ZAP_VALUE);
        }
        self.size.add_assign(size);
        self.update_allocated_space_limits(start, start.wrapping_add(size), Executability::NOT_EXECUTABLE);
        rt::temp!(t, MemoryChunkAllocationResult);
        ret.construct_from_value({
            let v = t.p();
            v.m().chunk = Ptr::new(maybe_result.arrow_mut_2().uninitialized_chunk.begin() as *mut rt::c_void);
            v.m().optional_metadata = maybe_result.arrow_mut_2().uninitialized_metadata;
            v.m().size = size;
            v.m().area_start = area_start;
            v.m().area_end = area_end;
            v.reservation.construct_move(reservation.p());
            t.live()
        });
    }

    /// Initialize page sizes field in V8::Initialize.
    pub unsafe fn initialize_once_per_process() {
        *COMMIT_PAGE_SIZE.p().m() = if V8_FLAGS.v8_os_page_size.to_value() > 0 {
            V8_FLAGS.v8_os_page_size.to_value().wrapping_mul(KB) as usize
        } else {
            commit_page_size()
        };
        check!(is_power_of_two_usize(*COMMIT_PAGE_SIZE.p()), c"base::bits::IsPowerOfTwo(commit_page_size_)");
        *COMMIT_PAGE_SIZE_BITS.p().m() = which_power_of_two(*COMMIT_PAGE_SIZE.p()) as usize;
    }

    /// Sets memory permissions on executable memory chunks. This entails page
    /// header (RW), guard pages (no access) and the object area (code modification
    /// permissions).
    pub unsafe fn set_permissions_on_executable_memory_chunk(
        &self,
        vm: Ptr<VirtualMemory>,
        start: usize,
        chunk_size: usize,
    ) -> bool {
        // All addresses and sizes must be aligned to the commit page size.
        rt::dcheck!(is_aligned_usize_isize(start, Self::get_commit_page_size()));
        rt::dcheck!(0 == rt::rem(chunk_size, Self::get_commit_page_size() as usize));
        if self.isolate.requires_code_range() {
            // The pages of the code range are already mapped RWX, we just need to
            // recommit them.
            vm.recommit_pages(start, chunk_size, PageAllocatorPermission::ReadWriteExecute)
        } else {
            vm.set_permissions(start, chunk_size, MutablePage::get_code_modification_permission())
        }
    }

    pub unsafe fn lookup_chunk_containing_address(&self, addr: usize) -> Ptr<MemoryChunk> {
        let _guard = rt::scoped(MutexGuard::new(self.chunks_mutex.p()));
        self.lookup_chunk_containing_address_in_safepoint(addr)
    }

    pub unsafe fn lookup_chunk_containing_address_in_safepoint(&self, addr: usize) -> Ptr<MemoryChunk> {
        // All threads should be either parked or in a safepoint whenever this method
        // is called, thus pages cannot be allocated or freed at the same time and a
        // mutex is not required here.
        // As the address may not correspond to a valid heap object, the chunk we
        // obtain below is not necessarily a valid chunk.
        let chunk = MemoryChunk::from_address(addr);
        // Check if it corresponds to a known normal or large page.
        let normal_page_it = self.normal_pages.find(chunk.p());
        if ne_hash_const_iterator(normal_page_it, self.normal_pages.end()) {
            // DCHECK_LE((*normal_page_it)->address(), addr);
            // This code can run from the shared heap isolate and the slot may point
            // into a client heap isolate, so ignore the isolate check.
            if chunk.metadata_no_isolate_check_mut().contains(addr) {
                return chunk;
            }
        } else {
            let large_page_it = self.large_pages.upper_bound_memory_chunk(chunk.p());
            if ne_tree_const_iterator(large_page_it, self.large_pages.begin()) {
                // The chunk could be inside a large page.
                // DCHECK_IMPLIES(large_page_it != large_pages.end(), addr < (*large_page_it)->address());
                let large_page_chunk = *next(large_page_it, -1).deref();
                rt::dcheck!(!large_page_chunk.is_null());
                rt::dcheck!(large_page_chunk.address() <= addr);
                // This code can run from the shared heap isolate and the slot may point
                // into a client heap isolate, so ignore the isolate check.
                if large_page_chunk.metadata_no_isolate_check().contains(addr) {
                    return large_page_chunk;
                }
            }
        }
        // Not found in any page.
        Ptr::null()
    }

    /// Insert and remove normal and large pages that are owned by this allocator.
    pub unsafe fn record_memory_chunk_created(&self, metadata: Ptr<BasePage>) {
        let _guard = rt::scoped(MutexGuard::new(self.chunks_mutex.p()));
        if metadata.is_large() {
            self.large_pages.insert_move(Ptr::to(&mut metadata.chunk()));
        // DCHECK(result.second);
        } else {
            self.normal_pages.insert(Ptr::to(&mut metadata.chunk()));
            // DCHECK(result.second);
        }
    }

    pub unsafe fn record_memory_chunk_destroyed(&self, metadata: Ptr<BasePage>) {
        let _guard = rt::scoped(MutexGuard::new(self.chunks_mutex.p()));
        if metadata.is_large() {
            self.large_pages
                .erase_value::<__tree_node<Ptr<MemoryChunk>, Ptr<MemoryChunk>>>(Ptr::to(&mut metadata.chunk()));
        // DCHECK_EQ(1u, size);
        } else {
            self.normal_pages.erase_value(Ptr::to(&mut metadata.chunk()));
            // DCHECK_EQ(1u, size);
        }
    }

    pub unsafe fn delete_memory_chunk(metadata: Ptr<MutablePage>) {
        rt::dcheck!(BasePage::reserved_memory(&*metadata).is_reserved());
        // The Metadata contains a VirtualMemory reservation and the destructor will
        // release the MemoryChunk.
        if metadata.is_large() {
            metadata.cast::<LargePage>().destroy();
        } else {
            metadata.cast::<NormalPage>().destroy();
        }
        rt::free(metadata.cast::<rt::c_void>());
    }

    pub unsafe fn update_allocated_space_limits(&self, low: usize, high: usize, executable: Executability) {
        // The use of atomic primitives does not guarantee correctness (wrt.
        // desired semantics) by default. The loop here ensures that we update the
        // values only if they did not change in between.
        let mut ptr: usize;
        match executable {
            Executability::NOT_EXECUTABLE => {
                ptr = self.lowest_not_executable_ever_allocated.load(MEMORY_ORDER_RELAXED);
                while low < ptr
                    && !self.lowest_not_executable_ever_allocated.compare_exchange_weak(
                        ptr.p(),
                        low,
                        MEMORY_ORDER_ACQ_REL,
                    )
                {}
                ptr = self.highest_not_executable_ever_allocated.load(MEMORY_ORDER_RELAXED);
                while high > ptr
                    && !self.highest_not_executable_ever_allocated.compare_exchange_weak(
                        ptr.p(),
                        high,
                        MEMORY_ORDER_ACQ_REL,
                    )
                {}
            }
            Executability::EXECUTABLE => {
                ptr = self.lowest_executable_ever_allocated.load(MEMORY_ORDER_RELAXED);
                while low < ptr
                    && !self.lowest_executable_ever_allocated.compare_exchange_weak(ptr.p(), low, MEMORY_ORDER_ACQ_REL)
                {
                }
                ptr = self.highest_executable_ever_allocated.load(MEMORY_ORDER_RELAXED);
                while high > ptr
                    && !self.highest_executable_ever_allocated.compare_exchange_weak(
                        ptr.p(),
                        high,
                        MEMORY_ORDER_ACQ_REL,
                    )
                {}
            }
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/memory_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
