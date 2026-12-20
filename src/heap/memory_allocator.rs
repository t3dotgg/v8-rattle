// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-allocator.cc, src/heap/memory-allocator.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::madvise;
use crate::include::v8_internal::{KB, NULL_ADDRESS};
use crate::include::v8_platform::{
    PageAllocator, PageAllocatorAllocationHint, PageAllocatorPermission, PageAllocatorSharedMemory, PageAllocatorVtable,
};
use crate::lib::atomic::{AtomicBaseTrue, AtomicBaseUsize, AtomicUsize, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::iterator::next;
use crate::lib::memory::{AllocatorMemoryChunkPtrTreeNode, UniquePtrSharedMemoryMapping};
use crate::lib::optional::{
    OptionalMoveBaseMemoryChunkAllocationResult, OptionalMoveBaseVirtualMemory, OptionalStorageBasePooledPageResult,
    optional, optional_2,
};
use crate::lib::set::SetMemoryChunk;
use crate::lib::tree::{TreeConstIteratorMemoryChunk, __tree_node, ne_tree_const_iterator};
use crate::lib::unordered_set::UnorderedSetMemoryChunk;
use crate::lib::vector::{VectorLargePage, VectorMutablePage, VectorNormalPage_2};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bits::{is_power_of_two_usize, which_power_of_two};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_null, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::base::page_allocator::SharedMemory;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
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
use crate::src::heap::spaces::{Space, SpaceVtable};
use crate::src::heap::zapping::{should_zap_garbage, zap_block};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::try_cast_base_page;
use crate::src::utils::allocation::{VirtualMemory, commit_page_size, free_pages};

/// `MemoryAllocator` provides infrastructure to allocate and release pages of
/// different kinds. It sits between higher level V8 spaces and
/// the OS or a memory pool.  It is designed to be Isolate-local which means that
/// pages never get reused across Isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocator {
    pub isolate: *mut Isolate,
    /// Page allocator used for allocating data pages. Depending on the
    /// configuration it may be a page allocator instance provided by v8::Platform
    /// or a BoundedPageAllocator (when pointer compression is enabled).
    pub data_page_allocator: *mut PageAllocator,
    /// Allocator for read-only pages.
    pub read_only_page_allocator: *mut PageAllocator,
    /// Page allocator used for allocating code pages. Depending on the
    /// configuration it may be a page allocator instance provided by v8::Platform
    /// or a BoundedPageAllocator from Heap::code_range (when pointer compression
    /// is enabled or on those 64-bit architectures where pc-relative 32-bit
    /// displacement can be used for call and jump instructions).
    pub code_page_allocator: *mut PageAllocator,
    /// Page allocator used for allocating trusted pages. When the sandbox is
    /// enabled, trusted pages are allocated outside of the sandbox so that their
    /// content cannot be corrupted by an attacker. When the sandbox is disabled,
    /// this is the same as data_page_allocator.
    pub trusted_page_allocator: *mut PageAllocator,
    /// Maximum space size in bytes.
    pub capacity: usize,
    /// Allocated space size in bytes.
    pub size: AtomicUsize,
    /// Allocated executable space size in bytes.
    pub size_executable: AtomicUsize,
    /// We keep the lowest and highest addresses allocated as a quick way
    /// of determining that pointers are outside the heap. The estimate is
    /// conservative, i.e. not all addresses in 'allocated' space are allocated
    /// to our heap. The range is [lowest, highest[, inclusive on the low end
    /// and exclusive on the high end. Addresses are distinguished between
    /// executable and not-executable, as they may generally be placed in distinct
    /// areas of the heap.
    pub lowest_not_executable_ever_allocated: AtomicUsize,
    pub highest_not_executable_ever_allocated: AtomicUsize,
    pub lowest_executable_ever_allocated: AtomicUsize,
    pub highest_executable_ever_allocated: AtomicUsize,
    pub reserved_chunk_at_virtual_memory_limit: optional_2<VirtualMemory, OptionalMoveBaseVirtualMemory>,
    pub pool: *mut MemoryPool,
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
    pub delayed_then_pooled_pages: VectorNormalPage_2,
    /// Set of large delayed then pooled pages. Delayed pages cannot be reused (not
    /// implemented).
    pub delayed_then_pooled_large_pages: VectorLargePage,
    /// Set of delayed then released pages. No reuse is possible here.
    pub delayed_then_released_pages: VectorMutablePage,
}

impl MemoryAllocator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorMutablePage::destroy(&raw mut (*this).delayed_then_released_pages);
        VectorLargePage::destroy(&raw mut (*this).delayed_then_pooled_large_pages);
        VectorNormalPage_2::destroy(&raw mut (*this).delayed_then_pooled_pages);
        Mutex::destroy(&raw mut (*this).chunks_mutex);
        SetMemoryChunk::destroy(&raw mut (*this).large_pages);
        UnorderedSetMemoryChunk::destroy(&raw mut (*this).normal_pages);
        optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::destroy(
            &raw mut (*this).reserved_chunk_at_virtual_memory_limit,
        );
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MemoryAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MemoryAllocator::destroy(this) }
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
    pub chunk: *mut rt::c_void,
    /// If we reuse a pooled chunk return the metadata allocation here to be
    /// reused.
    pub optional_metadata: *mut rt::c_void,
    pub size: usize,
    pub area_start: usize,
    pub area_end: usize,
    pub reservation: VirtualMemory,
}

impl rt::Destroy for MemoryChunkAllocationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryChunkAllocationResult) { MemoryChunkAllocationResult::destroy(this) }
}

impl MemoryAllocator {
    #[inline(always)]
    pub unsafe fn get_commit_page_size() -> isize { *COMMIT_PAGE_SIZE.p() as isize }

    #[inline(always)]
    pub unsafe fn get_commit_page_size_bits() -> isize { *COMMIT_PAGE_SIZE_BITS.p() as isize }

    /// Returns allocated spaces in bytes.
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { AtomicBaseUsize::to_usize(&raw const (*this).size.base.base) }

    /// Returns allocated executable spaces in bytes.
    #[inline]
    pub unsafe fn size_executable(this: *const Self) -> usize {
        AtomicBaseUsize::to_usize(&raw const (*this).size_executable.base.base)
    }

    /// Returns the maximum available bytes of heaps.
    #[inline]
    pub unsafe fn available(this: *const Self) -> usize {
        let size = Self::size(this);
        if (*this).capacity < size { 0 } else { (*this).capacity.wrapping_sub(size) }
    }

    /// Returns an indication of whether a pointer is in a space that has
    /// been allocated by this MemoryAllocator. It is conservative, allowing
    /// false negatives (i.e., if a pointer is outside the allocated space, it may
    /// return false) but not false positives (i.e., if a pointer is inside the
    /// allocated space, it will definitely return false).
    #[inline(always)]
    pub unsafe fn is_outside_allocated_space(this: *const Self, address: usize) -> bool {
        Self::is_outside_allocated_space_with_executable(this, address, Executability::NOT_EXECUTABLE)
            && Self::is_outside_allocated_space_with_executable(this, address, Executability::EXECUTABLE)
    }

    #[inline(always)]
    pub unsafe fn is_outside_allocated_space_with_executable(
        this: *const Self,
        address: usize,
        executable: Executability,
    ) -> bool {
        match executable {
            Executability::NOT_EXECUTABLE => {
                address < AtomicBaseUsize::to_usize(&raw const (*this).lowest_not_executable_ever_allocated.base.base)
                    || address
                        >= AtomicBaseUsize::to_usize(&raw const (*this).highest_not_executable_ever_allocated.base.base)
            }
            Executability::EXECUTABLE => {
                address < AtomicBaseUsize::to_usize(&raw const (*this).lowest_executable_ever_allocated.base.base)
                    || address
                        >= AtomicBaseUsize::to_usize(&raw const (*this).highest_executable_ever_allocated.base.base)
            }
        }
    }

    /// Page allocator instance for allocating non-executable pages.
    /// Guaranteed to be a valid pointer.
    #[inline]
    pub unsafe fn data_page_allocator(this: *const Self) -> *mut PageAllocator { (*this).data_page_allocator }

    /// Page allocator instance for allocating executable pages.
    /// Guaranteed to be a valid pointer.
    #[inline]
    pub unsafe fn code_page_allocator(this: *const Self) -> *mut PageAllocator { (*this).code_page_allocator }

    /// Returns page allocator suitable for allocating pages for the given space.
    #[inline]
    pub unsafe fn page_allocator(this: *const Self, space: AllocationSpace) -> *mut PageAllocator {
        match space {
            AllocationSpace::RO_SPACE => (*this).read_only_page_allocator,
            AllocationSpace::CODE_SPACE | AllocationSpace::CODE_LO_SPACE => (*this).code_page_allocator,
            AllocationSpace::TRUSTED_SPACE
            | AllocationSpace::SHARED_TRUSTED_SPACE
            | AllocationSpace::TRUSTED_LO_SPACE
            | AllocationSpace::SHARED_TRUSTED_LO_SPACE => (*this).trusted_page_allocator,
            AllocationSpace::NEW_SPACE
            | AllocationSpace::NEW_LO_SPACE
            | AllocationSpace::OLD_SPACE
            | AllocationSpace::LO_SPACE
            | AllocationSpace::SHARED_SPACE
            | AllocationSpace::SHARED_LO_SPACE => (*this).data_page_allocator,
        }
    }
}

impl MemoryChunkAllocationResult {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).chunk = (*p1).chunk;
        (*this).optional_metadata = (*p1).optional_metadata;
        (*this).size = (*p1).size;
        (*this).area_start = (*p1).area_start;
        (*this).area_end = (*p1).area_end;
        VirtualMemory::construct_move(&raw mut (*this).reservation, &raw mut (*p1).reservation);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).chunk = (*p1).chunk;
        (*this).optional_metadata = (*p1).optional_metadata;
        (*this).size = (*p1).size;
        (*this).area_start = (*p1).area_start;
        (*this).area_end = (*p1).area_end;
        VirtualMemory::assign_move(&raw mut (*this).reservation, &raw mut (*p1).reservation);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VirtualMemory::destroy(&raw mut (*this).reservation); }
}

impl MemoryAllocator {
    #[inline]
    pub unsafe fn memory_pool(this: *mut Self) -> *mut MemoryPool { (*this).pool }

    /// Internal allocation method for all pages/memory chunks. Returns data about
    /// the uninitialized memory region.
    #[inline]
    pub unsafe fn allocate_uninitialized_chunk(
        ret: *mut optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>,
        this: *mut Self,
        space: *mut BaseSpace,
        area_size: usize,
        executable: Executability,
        page_size: PageSize,
        hint: AllocationHint,
    ) {
        Self::allocate_uninitialized_chunk_at(ret, this, space, area_size, executable, NULL_ADDRESS, page_size, hint);
    }
}

impl ConstructCopy<*mut MemoryChunkAllocationResult, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for MemoryChunkAllocationResult
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { MemoryChunkAllocationResult::construct_move(this, p1) }
}

impl AssignMove<*mut MemoryChunkAllocationResult, (), ()> for MemoryChunkAllocationResult {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        MemoryChunkAllocationResult::assign_move(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for MemoryChunkAllocationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MemoryChunkAllocationResult::destroy(this) }
}

pub static COMMIT_PAGE_SIZE: rt::Global<usize> = rt::Global::new(0);

pub static COMMIT_PAGE_SIZE_BITS: rt::Global<usize> = rt::Global::new(0);

impl MemoryAllocator {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        code_page_allocator: *mut PageAllocator,
        trusted_page_allocator: *mut PageAllocator,
        page_pool: *mut MemoryPool,
        capacity: usize,
    ) {
        (*this).isolate = isolate;
        (*this).data_page_allocator = Isolate::page_allocator(isolate);
        (*this).read_only_page_allocator = IsolateGroup::read_only_page_allocator(IsolateGroup::current());
        (*this).code_page_allocator = code_page_allocator;
        (*this).trusted_page_allocator = trusted_page_allocator;
        (*this).capacity = round_up_usize(capacity, NormalPage::PAGE_SIZE as isize);
        (*this).size = AtomicUsize::from_d(0);
        (*this).size_executable = AtomicUsize::from_d(0);
        (*this).lowest_not_executable_ever_allocated = AtomicUsize::from_d(usize::MAX);
        (*this).highest_not_executable_ever_allocated = AtomicUsize::from_d(NULL_ADDRESS);
        (*this).lowest_executable_ever_allocated = AtomicUsize::from_d(usize::MAX);
        (*this).highest_executable_ever_allocated = AtomicUsize::from_d(NULL_ADDRESS);
        (*this).reserved_chunk_at_virtual_memory_limit =
            optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::new();
        (*this).pool = page_pool;
        (*this).normal_pages = UnorderedSetMemoryChunk::new();
        SetMemoryChunk::construct(&raw mut (*this).large_pages);
        Mutex::construct(&raw mut (*this).chunks_mutex);
        (*this).delayed_then_pooled_pages = VectorNormalPage_2::new();
        (*this).delayed_then_pooled_large_pages = VectorLargePage::new();
        (*this).delayed_then_released_pages = VectorMutablePage::new();
    }

    pub unsafe fn tear_down(this: *mut Self) {
        let pool = Self::memory_pool(this);
        if !pool.is_null() {
            MemoryPool::release_on_tear_down(pool, (*this).isolate);
        }
        // Check that spaces were torn down before MemoryAllocator.
        // TODO(gc) this will be true again when we fix FreeMemory.
        // DCHECK_EQ(0, size_executable);
        (*this).capacity = 0;
        if optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::to_bool(
            &raw const (*this).reserved_chunk_at_virtual_memory_limit,
        ) {
            VirtualMemory::free(optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::arrow_mut_2(
                &raw mut (*this).reserved_chunk_at_virtual_memory_limit,
            ));
        }
        (*this).code_page_allocator = std::ptr::null_mut::<PageAllocator>();
        (*this).data_page_allocator = std::ptr::null_mut::<PageAllocator>();
        (*this).read_only_page_allocator = std::ptr::null_mut::<PageAllocator>();
        (*this).trusted_page_allocator = std::ptr::null_mut::<PageAllocator>();
    }

    pub unsafe fn get_pooled_chunks_count(this: *mut Self) -> usize {
        if !Self::memory_pool(this).is_null() {
            MemoryPool::get_count(Self::memory_pool(this), (*this).isolate)
        } else {
            0
        }
    }

    pub unsafe fn get_shared_pooled_chunks_count(this: *mut Self) -> usize {
        if !Self::memory_pool(this).is_null() { MemoryPool::get_shared_count(Self::memory_pool(this)) } else { 0 }
    }

    pub unsafe fn get_total_pooled_chunks_count(this: *mut Self) -> usize {
        if !Self::memory_pool(this).is_null() { MemoryPool::get_total_count(Self::memory_pool(this)) } else { 0 }
    }

    pub unsafe fn release_pooled_chunks_immediately(this: *mut Self) {
        let pool = Self::memory_pool(this);
        if !pool.is_null() {
            MemoryPool::release_immediately(pool, (*this).isolate);
        }
    }

    /// Frees the given memory region.
    pub unsafe fn free_memory_region(this: *mut Self, page_allocator: *mut PageAllocator, base: usize, size: usize) {
        free_pages(page_allocator, base as *mut rt::c_void, size);
    }
}

pub unsafe fn handle_allocation_failure(heap: *mut Heap, executable: Executability) -> usize {
    if !Heap::deserialization_complete(heap) {
        Heap::fatal_process_out_of_memory(
            heap,
            if matches!(executable, Executability::EXECUTABLE) {
                c"Executable MemoryChunk allocation failed during deserialization.".as_ptr()
            } else {
                c"MemoryChunk allocation failed during deserialization.".as_ptr()
            },
        );
    }
    NULL_ADDRESS
}

impl MemoryAllocator {
    /// Internal raw allocation method that allocates an aligned MemoryChunk and
    /// sets the right memory permissions.
    pub unsafe fn allocate_aligned_memory(
        this: *mut Self,
        chunk_size: usize,
        area_size: usize,
        alignment: usize,
        space: AllocationSpace,
        executable: Executability,
        address_hint: *mut rt::c_void,
        controller: *mut VirtualMemory,
        page_size: PageSize,
        hint: AllocationHint,
    ) -> usize {
        let page_allocator = Self::page_allocator(this, space);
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
        if !VirtualMemory::is_reserved(reservation) {
            return handle_allocation_failure(Isolate::heap((*this).isolate), executable);
        }
        // We cannot use the last chunk in the address space because we would
        // overflow when comparing top and limit if this chunk is used for a
        // linear allocation area.
        if VirtualMemory::address(reservation).wrapping_add(chunk_size) == 0 {
            check!(
                !optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::to_bool(
                    &raw const (*this).reserved_chunk_at_virtual_memory_limit
                ),
                c"!reserved_chunk_at_virtual_memory_limit_"
            );
            optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::assign_v_virtual_memory(
                &raw mut (*this).reserved_chunk_at_virtual_memory_limit,
                reservation,
            );
            rt::check!(
                optional_2::<VirtualMemory, OptionalMoveBaseVirtualMemory>::to_bool(
                    &raw const (*this).reserved_chunk_at_virtual_memory_limit
                ),
                v8_fatal,
                c"reserved_chunk_at_virtual_memory_limit_"
            );
            // Retry reserve virtual memory.
            {
                rt::temp!(t, VirtualMemory);
                VirtualMemory::construct_with_page_allocator(
                    t.p(),
                    page_allocator,
                    chunk_size,
                    page_allocation_hint,
                    alignment,
                    permissions,
                );
                VirtualMemory::assign_move(reservation, t.live());
            }
            if !VirtualMemory::is_reserved(reservation) {
                return handle_allocation_failure(Isolate::heap((*this).isolate), executable);
            }
        }
        let base = VirtualMemory::address(reservation);
        // The sandbox reservation is marked MADV_DONTDUMP so that its multi-TB
        // virtual range doesn't force the kernel to walk the whole thing on crash.
        // Re-mark committed heap chunks as dumpable so crash investigations still
        // see live objects. Harmless no-op for chunks outside the sandbox.
        madvise(base as *mut rt::c_void, chunk_size, 17);
        if matches!(executable, Executability::EXECUTABLE) {
            ThreadIsolation::register_jit_page(base, chunk_size);
        }
        Self::update_allocated_space_limits(this, base, base.wrapping_add(chunk_size), executable);
        VirtualMemory::assign_move(controller, reservation);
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
        ret: *mut optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>,
        this: *mut Self,
        space: *mut BaseSpace,
        area_size: usize,
        executable: Executability,
        hint: usize,
        page_size: PageSize,
        allocation_hint: AllocationHint,
    ) {
        rt::object!(reservation = VirtualMemory::construct());
        let chunk_size = Self::compute_chunk_size(area_size, BaseSpace::identity(space));
        let base = Self::allocate_aligned_memory(
            this,
            chunk_size,
            area_size,
            MemoryChunk::get_alignment_for_allocation() as usize,
            BaseSpace::identity(space),
            executable,
            hint as *mut rt::c_void,
            reservation,
            page_size,
            allocation_hint,
        );
        if base == NULL_ADDRESS {
            *ret = optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::new();
            return;
        }
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).size.base, VirtualMemory::size(reservation));
        // Update executable memory size.
        if matches!(executable, Executability::EXECUTABLE) {
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*this).size_executable.base,
                VirtualMemory::size(reservation),
            );
        }
        if should_zap_garbage() {
            if matches!(executable, Executability::EXECUTABLE) {
                rt::object!(
                    memory_write_scope = CodePageMemoryModificationScopeForDebugging::construct_with_heap(
                        Isolate::heap((*this).isolate),
                        reservation,
                        AddressRegion::with_address(base, chunk_size)
                    )
                );
                zap_block(base, chunk_size, ZAP_VALUE);
            } else {
                // Zap both page header and object area at once. No guard page in-between.
                zap_block(base, chunk_size, ZAP_VALUE);
            }
        }
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::new_event(
                Isolate::v8_file_logger((*this).isolate),
                c"MemoryChunk".as_ptr(),
                base as *mut rt::c_void,
                chunk_size,
            );
        }
        let area_start =
            base.wrapping_add(MemoryChunkLayout::object_start_offset_in_memory_chunk(BaseSpace::identity(space)));
        let area_end = area_start.wrapping_add(area_size);
        {
            rt::temp!(t, MemoryChunkAllocationResult);
            let v = t.p();
            (*v).chunk = base as *mut rt::c_void;
            (*v).optional_metadata = std::ptr::null_mut::<rt::c_void>();
            (*v).size = chunk_size;
            (*v).area_start = area_start;
            (*v).area_end = area_end;
            VirtualMemory::construct_move(&raw mut (*v).reservation, reservation);
            optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::construct_from_v(
                ret,
                t.live(),
            );
        }
    }

    /// Partially release |bytes_to_free| bytes starting at |start_free|. Note that
    /// internally memory is freed from |start_free| to the end of the reservation.
    /// Additional memory beyond the page is not accounted though, so
    /// |bytes_to_free| is computed by the caller.
    pub unsafe fn partial_free_memory(
        this: *mut Self,
        chunk: *mut BasePage,
        start_free: usize,
        bytes_to_free: usize,
        new_area_end: usize,
    ) {
        let reservation = BasePage::reserved_memory(chunk);
        BasePage::set_size(chunk, BasePage::size(chunk).wrapping_sub(bytes_to_free));
        BasePage::set_area_end(chunk, new_area_end);
        if BasePage::is_executable(chunk) {
            // Add guard page at the end.
            let page_size = Self::get_commit_page_size() as usize;
            check!(
                VirtualMemory::set_permissions(
                    reservation,
                    BasePage::area_end(chunk),
                    page_size,
                    PageAllocatorPermission::NoAccess
                ),
                c"reservation->SetPermissions(chunk->area_end(), page_size, PageAllocator::kNoAccess)"
            );
        }
        // On e.g. Windows, a reservation may be larger than a page and releasing
        // partially starting at |start_free| will also release the potentially
        // unused part behind the current page.
        let released_bytes = VirtualMemory::release(reservation, start_free);
        AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).size.base, released_bytes);
    }

    pub unsafe fn unregister_shared_memory_chunk(this: *mut Self, chunk: *mut BasePage) {
        let reservation = BasePage::reserved_memory(chunk);
        let size: usize = if VirtualMemory::is_reserved(reservation) {
            VirtualMemory::size(reservation)
        } else {
            BasePage::size(chunk)
        };
        AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).size.base, size);
    }

    pub unsafe fn unregister_memory_chunk(this: *mut Self, base_page: *mut BasePage) {
        let chunk = BasePage::chunk(base_page);
        let reservation = BasePage::reserved_memory(base_page);
        let size: usize = if VirtualMemory::is_reserved(reservation) {
            VirtualMemory::size(reservation)
        } else {
            BasePage::size(base_page)
        };
        AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).size.base, size);
        if BasePage::is_executable(base_page) {
            AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).size_executable.base, size);
            ThreadIsolation::unregister_jit_page(MemoryChunk::address(chunk), BasePage::size(base_page));
        }
        // For non-RO pages we want to set them as UNREGISTERED to allow actually
        // freeing them.
        let mut page = std::ptr::null_mut::<MutablePage>();
        if try_cast_base_page::<MutablePage, CastTraitsMutablePage>(base_page, &raw mut page) {
            BasePage::set_is_unregistered(page as *mut BasePage);
        }
    }

    /// Performs all necessary bookkeeping to free the memory, but does not free
    /// it.
    pub unsafe fn unregister_mutable_memory_chunk(this: *mut Self, page: *mut MutablePage) {
        Self::unregister_memory_chunk(this, page as *mut BasePage);
    }

    pub unsafe fn unregister_read_only_page(this: *mut Self, page: *mut ReadOnlyPage) {
        Self::unregister_memory_chunk(this, page as *mut BasePage);
    }

    pub unsafe fn free_read_only_page(this: *mut Self, chunk: *mut ReadOnlyPage) {
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::delete_event(
                Isolate::v8_file_logger((*this).isolate),
                c"MemoryChunk".as_ptr(),
                chunk as *mut rt::c_void,
            );
        }
        Self::unregister_shared_memory_chunk(this, chunk as *mut BasePage);
        let allocator = Self::page_allocator(this, AllocationSpace::RO_SPACE);
        let reservation = BasePage::reserved_memory(chunk as *mut BasePage);
        if VirtualMemory::is_reserved(reservation) {
            VirtualMemory::free(reservation);
        } else {
            // Only read-only pages can have a non-initialized reservation object. This
            // happens when the pages are remapped to multiple locations and where the
            // reservation would therefore be invalid.
            Self::free_memory_region(
                this,
                allocator,
                BasePage::chunk_address(chunk as *const BasePage),
                round_up_usize(
                    BasePage::size(chunk as *const BasePage),
                    ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator) as isize,
                ),
            );
        }
        if !chunk.is_null() {
            ReadOnlyPage::destroy(chunk);
            rt::operator_delete(chunk as *mut rt::c_void);
        }
    }

    /// pre_free_memory logically frees the object, i.e., it unregisters the
    /// memory, logs a delete event and adds the chunk to remembered unmapped
    /// pages.
    pub unsafe fn pre_free_memory(this: *mut Self, chunk_metadata: *mut MutablePage) {
        if (*V8_FLAGS.p()).log.to_bool() {
            V8FileLogger::delete_event(
                Isolate::v8_file_logger((*this).isolate),
                c"MemoryChunk".as_ptr(),
                chunk_metadata as *mut rt::c_void,
            );
        }
        Self::record_memory_chunk_destroyed(this, chunk_metadata as *const BasePage);
        Self::unregister_mutable_memory_chunk(this, chunk_metadata);
        Heap::remember_unmapped_page(
            Isolate::heap((*this).isolate),
            chunk_metadata as usize,
            BasePage::is_evacuation_candidate(chunk_metadata as *const BasePage),
        );
        MutablePage::release_all_allocated_memory(chunk_metadata);
        BasePage::set_is_pre_freed(chunk_metadata as *mut BasePage);
    }

    /// perform_free_memory can be called concurrently when PreFree was executed
    /// before.
    pub unsafe fn perform_free_memory(this: *mut Self, chunk_metadata: *mut MutablePage) {
        Self::delete_memory_chunk(chunk_metadata);
    }

    pub unsafe fn free(this: *mut Self, mode: MemoryAllocatorFreeMode, page_metadata: *mut MutablePage) {
        Self::pre_free_memory(this, page_metadata);
        match mode {
            MemoryAllocatorFreeMode::Immediately => {
                Self::perform_free_memory(this, page_metadata);
            }
            MemoryAllocatorFreeMode::DelayThenPool | MemoryAllocatorFreeMode::DelayThenRelease => 'switch: {
                if mode == MemoryAllocatorFreeMode::DelayThenPool {
                    if !Self::memory_pool(this).is_null() {
                        if BasePage::is_large(page_metadata as *const BasePage) {
                            VectorLargePage::push_back_move_move(
                                &raw mut (*this).delayed_then_pooled_large_pages,
                                page_metadata as *mut LargePage,
                            );
                        } else {
                            VectorNormalPage_2::push_back_move_move(
                                &raw mut (*this).delayed_then_pooled_pages,
                                page_metadata as *mut NormalPage,
                            );
                        }
                        break 'switch;
                    }
                }
                VectorMutablePage::push_back(&raw mut (*this).delayed_then_released_pages, page_metadata);
            }
            MemoryAllocatorFreeMode::Pool => {
                let pool = Self::memory_pool(this);
                if !pool.is_null() {
                    MemoryPool::add(pool, (*this).isolate, page_metadata);
                } else {
                    Self::perform_free_memory(this, page_metadata);
                }
            }
        }
    }

    pub unsafe fn release_delayed_pages(this: *mut Self) {
        for delayed_page in rt::values(
            VectorMutablePage::begin(&raw mut (*this).delayed_then_released_pages).__i,
            VectorMutablePage::end(&raw mut (*this).delayed_then_released_pages).__i,
        ) {
            Self::perform_free_memory(this, delayed_page);
        }
        VectorMutablePage::clear(&raw mut (*this).delayed_then_released_pages);
        if Self::memory_pool(this).is_null() {
            return;
        }
        for delayed_page in rt::values(
            VectorNormalPage_2::begin(&raw mut (*this).delayed_then_pooled_pages).__i,
            VectorNormalPage_2::end(&raw mut (*this).delayed_then_pooled_pages).__i,
        ) {
            MemoryPool::add(Self::memory_pool(this), (*this).isolate, delayed_page as *mut MutablePage);
        }
        VectorNormalPage_2::clear(&raw mut (*this).delayed_then_pooled_pages);
        MemoryPool::add_large(
            Self::memory_pool(this),
            (*this).isolate,
            &raw mut (*this).delayed_then_pooled_large_pages,
        );
        // add_large() leaves pages that couldn't be pooled in the vector to be
        // released afterwards.
        for delayed_page in rt::values(
            VectorLargePage::begin(&raw mut (*this).delayed_then_pooled_large_pages).__i,
            VectorLargePage::end(&raw mut (*this).delayed_then_pooled_large_pages).__i,
        ) {
            Self::perform_free_memory(this, delayed_page as *mut MutablePage);
        }
        VectorLargePage::clear(&raw mut (*this).delayed_then_pooled_large_pages);
    }

    pub unsafe fn allocate_page(
        this: *mut Self,
        alloc_mode: AllocationMode,
        space: *mut Space,
        executable: Executability,
    ) -> *mut NormalPage {
        let size =
            MemoryChunkLayout::allocatable_memory_in_memory_chunk(BaseSpace::identity(space as *const BaseSpace));
        rt::scoped!(optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>, chunk_info = optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::new());
        if matches!(alloc_mode, AllocationMode::TryDelayedAndPooled) {
            {
                rt::temp!(t, optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>);
                Self::allocate_uninitialized_page_from_delayed_or_pool(t.p(), this, space);
                optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::assign_move_memory_chunk_allocation_result(&raw mut chunk_info, t.live());
            }
        }
        if !optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::to_bool_2(
            &raw const chunk_info,
        ) {
            {
                rt::temp!(t, optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>);
                Self::allocate_uninitialized_chunk(
                    t.p(),
                    this,
                    space as *mut BaseSpace,
                    size,
                    executable,
                    PageSize::Regular,
                    AllocationHint::new(),
                );
                optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::assign_move_memory_chunk_allocation_result(&raw mut chunk_info, t.live());
            }
        }
        if !optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::to_bool_2(
            &raw const chunk_info,
        ) {
            return std::ptr::null_mut::<NormalPage>();
        }
        let mut trusted_flags = <Flags<MemoryChunkFlag, usize>>::new_memory_chunk_flag();
        if (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
            &raw mut chunk_info,
        ))
        .optional_metadata
        .is_null()
        {
            (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                &raw mut chunk_info,
            ))
            .optional_metadata = rt::malloc(size_of::<NormalPage>());
        }
        let metadata: *mut NormalPage = {
            rt::temp!(t, VirtualMemory);
            let p = (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                &raw mut chunk_info,
            ))
            .optional_metadata as *mut NormalPage;
            NormalPage::construct(
                p,
                Isolate::heap((*this).isolate),
                space as *mut BaseSpace,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .size,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .area_start,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .area_end,
                {
                    VirtualMemory::construct_move(
                        t.p(),
                        &raw mut (*optional_2::<
                            MemoryChunkAllocationResult,
                            OptionalMoveBaseMemoryChunkAllocationResult,
                        >::arrow_mut(&raw mut chunk_info))
                        .reservation,
                    );
                    t.live()
                },
                executable,
                &raw mut trusted_flags,
            );
            p
        };
        if !matches!(executable, Executability::NOT_EXECUTABLE) {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize a new MemoryChunk.".as_ptr()));
            MemoryChunk::construct(
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .chunk as *mut MemoryChunk,
                trusted_flags,
                metadata as *mut BasePage,
            );
        } else {
            MemoryChunk::construct(
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .chunk as *mut MemoryChunk,
                trusted_flags,
                metadata as *mut BasePage,
            );
        }
        ((**(space as *const *const SpaceVtable)).initialize_page)(space, metadata as *mut MutablePage);
        Self::record_memory_chunk_created(this, metadata as *const BasePage);
        metadata
    }

    pub unsafe fn allocate_read_only_page(
        this: *mut Self,
        space: *mut ReadOnlySpace,
        hint: usize,
    ) -> *mut ReadOnlyPage {
        let size = MemoryChunkLayout::allocatable_memory_in_memory_chunk(AllocationSpace::RO_SPACE);
        rt::object!(optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>, chunk_info = Self::allocate_uninitialized_chunk_at(this, space as *mut BaseSpace, size, Executability::NOT_EXECUTABLE, hint, PageSize::Regular, AllocationHint::new()));
        if !optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::to_bool_2(
            chunk_info,
        ) {
            return std::ptr::null_mut::<ReadOnlyPage>();
        }
        check_null!(
            (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                chunk_info
            ))
            .optional_metadata,
            c"(chunk_info->optional_metadata) == nullptr"
        );
        let metadata: *mut ReadOnlyPage = {
            rt::temp!(t, VirtualMemory);
            let p = rt::operator_new(size_of::<ReadOnlyPage>()) as *mut ReadOnlyPage;
            ReadOnlyPage::construct(
                p,
                Isolate::heap((*this).isolate),
                space as *mut BaseSpace,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    chunk_info,
                ))
                .size,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    chunk_info,
                ))
                .area_start,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    chunk_info,
                ))
                .area_end,
                {
                    VirtualMemory::construct_move(
                        t.p(),
                        &raw mut (*optional_2::<
                            MemoryChunkAllocationResult,
                            OptionalMoveBaseMemoryChunkAllocationResult,
                        >::arrow_mut(chunk_info))
                        .reservation,
                    );
                    t.live()
                },
            );
            p
        };
        MemoryChunk::construct(
            (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                chunk_info,
            ))
            .chunk as *mut MemoryChunk,
            ReadOnlyPage::initial_flags(metadata),
            metadata as *mut BasePage,
        );
        metadata
    }

    pub unsafe fn remap_shared_page(
        this: *mut Self,
        shared_memory: *mut PageAllocatorSharedMemory,
        new_address: usize,
    ) -> UniquePtrSharedMemoryMapping {
        SharedMemory::remap_to(shared_memory as *const SharedMemory, new_address as *mut rt::c_void)
    }
}

pub unsafe fn is_page_pool_supported_for_large_space(space: *mut LargeObjectSpace) -> bool {
    let identity = BaseSpace::identity(space as *const BaseSpace);
    matches!(identity, AllocationSpace::NEW_LO_SPACE | AllocationSpace::LO_SPACE)
}

impl MemoryAllocator {
    pub unsafe fn allocate_large_page(
        this: *mut Self,
        space: *mut LargeObjectSpace,
        object_size: usize,
        executable: Executability,
        hint: AllocationHint,
    ) -> *mut LargePage {
        rt::scoped!(optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>, chunk_info = optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::new());
        if is_page_pool_supported_for_large_space(space) {
            {
                rt::temp!(t, optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>);
                Self::try_allocate_uninitialized_large_page_from_pool(t.p(), this, space as *mut Space, object_size);
                optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::assign_move_memory_chunk_allocation_result(&raw mut chunk_info, t.live());
            }
        }
        if !optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::to_bool_2(
            &raw const chunk_info,
        ) {
            {
                rt::temp!(t, optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>);
                Self::allocate_uninitialized_chunk(
                    t.p(),
                    this,
                    space as *mut BaseSpace,
                    object_size,
                    executable,
                    PageSize::Large,
                    hint,
                );
                optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::assign_move_memory_chunk_allocation_result(&raw mut chunk_info, t.live());
            }
        }
        if !optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::to_bool_2(
            &raw const chunk_info,
        ) {
            return std::ptr::null_mut::<LargePage>();
        }
        let mut trusted_flags = <Flags<MemoryChunkFlag, usize>>::new_memory_chunk_flag();
        if (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
            &raw mut chunk_info,
        ))
        .optional_metadata
        .is_null()
        {
            (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                &raw mut chunk_info,
            ))
            .optional_metadata = rt::malloc(size_of::<LargePage>());
        }
        let metadata: *mut LargePage = {
            rt::temp!(t, VirtualMemory);
            let p = (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                &raw mut chunk_info,
            ))
            .optional_metadata as *mut LargePage;
            LargePage::construct(
                p,
                Isolate::heap((*this).isolate),
                space as *mut BaseSpace,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .size,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .area_start,
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .area_end,
                {
                    VirtualMemory::construct_move(
                        t.p(),
                        &raw mut (*optional_2::<
                            MemoryChunkAllocationResult,
                            OptionalMoveBaseMemoryChunkAllocationResult,
                        >::arrow_mut(&raw mut chunk_info))
                        .reservation,
                    );
                    t.live()
                },
                executable,
                &raw mut trusted_flags,
            );
            p
        };
        if !matches!(executable, Executability::NOT_EXECUTABLE) {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize a new MemoryChunk.".as_ptr()));
            MemoryChunk::construct(
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .chunk as *mut MemoryChunk,
                trusted_flags,
                metadata as *mut BasePage,
            );
        } else {
            MemoryChunk::construct(
                (*optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::arrow_mut(
                    &raw mut chunk_info,
                ))
                .chunk as *mut MemoryChunk,
                trusted_flags,
                metadata as *mut BasePage,
            );
        }
        Self::record_memory_chunk_created(this, metadata as *const BasePage);
        metadata
    }

    pub unsafe fn resize_large_page(
        this: *mut Self,
        page: *mut LargePage,
        old_object_size: usize,
        new_object_size: usize,
    ) -> bool {
        let old_reservation_size = VirtualMemory::size(&raw const (*page).base.base.reservation);
        let old_page_end = VirtualMemory::end(&raw const (*page).base.base.reservation);
        let new_area_end = BasePage::area_start(page as *const BasePage).wrapping_add(new_object_size);
        let new_page_end = round_up_usize(new_area_end, Self::get_commit_page_size());
        let new_page_size = new_page_end.wrapping_sub(BasePage::chunk_address(page as *const BasePage));
        if old_page_end == new_page_end {
            // We were able to grow the object without growing its owning page.
            BasePage::set_area_end(page as *mut BasePage, new_area_end);
            return true;
        }
        // Currently we only support growing.
        if !VirtualMemory::resize(
            &raw mut (*page).base.base.reservation,
            BasePage::chunk_address(page as *const BasePage),
            new_page_size,
            PageAllocatorPermission::ReadWrite,
        ) {
            return false;
        }
        BasePage::set_area_end(page as *mut BasePage, new_area_end);
        BasePage::set_size(page as *mut BasePage, new_page_size);
        Self::update_allocated_space_limits(
            this,
            BasePage::chunk_address(page as *const BasePage),
            new_page_end,
            Executability::NOT_EXECUTABLE,
        );
        AtomicBaseTrue::<usize>::sub_assign(&raw mut (*this).size.base, old_reservation_size);
        AtomicBaseTrue::<usize>::add_assign(
            &raw mut (*this).size.base,
            VirtualMemory::size(&raw const (*page).base.base.reservation),
        );
        true
    }

    /// See allocate_page for public interface. Note that currently we only
    /// support pools for NOT_EXECUTABLE pages of size MemoryChunk::kPageSize.
    pub unsafe fn allocate_uninitialized_page_from_delayed_or_pool(
        ret: *mut optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>,
        this: *mut Self,
        space: *mut Space,
    ) {
        let mut maybe_result = optional::<PooledPageResult>::new();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::from_mutex(&raw mut (*this).chunks_mutex));
            if !VectorNormalPage_2::empty(&raw const (*this).delayed_then_pooled_pages) {
                let metadata = *VectorNormalPage_2::back(&raw mut (*this).delayed_then_pooled_pages);
                VectorNormalPage_2::pop_back(&raw mut (*this).delayed_then_pooled_pages);
                {
                    rt::temp!(t, PooledPage);
                    MemoryPool::create_pooled_page(t.p(), Self::memory_pool(this), metadata);
                    optional::<PooledPageResult>::assign_v_2(
                        &raw mut maybe_result,
                        &mut PooledPage::to_result(t.live()),
                    );
                }
            }
        }
        if !OptionalStorageBasePooledPageResult::has_value_3(&raw const maybe_result.base.base.base.base.base)
            && !Self::memory_pool(this).is_null()
        {
            maybe_result = MemoryPool::remove(Self::memory_pool(this), (*this).isolate);
        }
        if !OptionalStorageBasePooledPageResult::has_value_3(&raw const maybe_result.base.base.base.base.base) {
            *ret = optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::new();
            return;
        }
        let size = NormalPage::PAGE_SIZE;
        let start = (*optional::<PooledPageResult>::arrow_mut(&raw mut maybe_result)).uninitialized_chunk.begin();
        // Pooled pages are always regular data pages.
        rt::scoped!(
            VirtualMemory,
            reservation = VirtualMemory::new(Self::data_page_allocator(this), start, size as usize)
        );
        if should_zap_garbage() {
            zap_block(start, size as usize, ZAP_VALUE);
        }
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).size.base, size as usize);
        Self::update_allocated_space_limits(
            this,
            start,
            start.wrapping_add(size as usize),
            Executability::NOT_EXECUTABLE,
        );
        let area_start = start.wrapping_add(MemoryChunkLayout::object_start_offset_in_memory_chunk(
            BaseSpace::identity(space as *const BaseSpace),
        ));
        let area_end = start.wrapping_add(size as usize);
        {
            rt::temp!(t, MemoryChunkAllocationResult);
            let v = t.p();
            (*v).chunk = (*optional::<PooledPageResult>::arrow_mut(&raw mut maybe_result)).uninitialized_chunk.begin()
                as *mut rt::c_void;
            (*v).optional_metadata =
                (*optional::<PooledPageResult>::arrow_mut(&raw mut maybe_result)).uninitialized_metadata;
            (*v).size = size as usize;
            (*v).area_start = area_start;
            (*v).area_end = area_end;
            VirtualMemory::construct_move(&raw mut (*v).reservation, &raw mut reservation);
            optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::construct_from_v(
                ret,
                t.live(),
            );
        }
    }

    pub unsafe fn try_allocate_uninitialized_large_page_from_pool(
        ret: *mut optional_2<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>,
        this: *mut Self,
        space: *mut Space,
        object_size: usize,
    ) {
        if Self::memory_pool(this).is_null() {
            *ret = optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::new();
            return;
        }
        let object_start_offset =
            MemoryChunkLayout::object_start_offset_in_memory_chunk(BaseSpace::identity(space as *const BaseSpace));
        // Select a pooled large page which can store |object_size| bytes. In case the
        // page is larger than necessary, the next full GC will trim down its size.
        let mut maybe_result = MemoryPool::remove_large(
            Self::memory_pool(this),
            (*this).isolate,
            object_start_offset.wrapping_add(object_size),
        );
        if !OptionalStorageBasePooledPageResult::has_value_3(&raw const maybe_result.base.base.base.base.base) {
            *ret = optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::new();
            return;
        }
        let start = (*optional::<PooledPageResult>::arrow_mut(&raw mut maybe_result)).uninitialized_chunk.begin();
        let size = (*optional::<PooledPageResult>::arrow_mut(&raw mut maybe_result)).uninitialized_chunk.size();
        let area_start = start.wrapping_add(object_start_offset);
        let area_end = start.wrapping_add(size);
        rt::scoped!(VirtualMemory, reservation = VirtualMemory::new(Self::data_page_allocator(this), start, size));
        if should_zap_garbage() {
            zap_block(start, size, ZAP_VALUE);
        }
        AtomicBaseTrue::<usize>::add_assign(&raw mut (*this).size.base, size);
        Self::update_allocated_space_limits(this, start, start.wrapping_add(size), Executability::NOT_EXECUTABLE);
        {
            rt::temp!(t, MemoryChunkAllocationResult);
            let v = t.p();
            (*v).chunk = (*optional::<PooledPageResult>::arrow_mut(&raw mut maybe_result)).uninitialized_chunk.begin()
                as *mut rt::c_void;
            (*v).optional_metadata =
                (*optional::<PooledPageResult>::arrow_mut(&raw mut maybe_result)).uninitialized_metadata;
            (*v).size = size;
            (*v).area_start = area_start;
            (*v).area_end = area_end;
            VirtualMemory::construct_move(&raw mut (*v).reservation, &raw mut reservation);
            optional_2::<MemoryChunkAllocationResult, OptionalMoveBaseMemoryChunkAllocationResult>::construct_from_v(
                ret,
                t.live(),
            );
        }
    }

    /// Initialize page sizes field in V8::Initialize.
    pub unsafe fn initialize_once_per_process() {
        *COMMIT_PAGE_SIZE.p() = if (*V8_FLAGS.p()).v8_os_page_size.to_i32() > 0 {
            (*V8_FLAGS.p()).v8_os_page_size.to_i32().wrapping_mul(KB) as usize
        } else {
            commit_page_size()
        };
        check!(is_power_of_two_usize(*COMMIT_PAGE_SIZE.p()), c"base::bits::IsPowerOfTwo(commit_page_size_)");
        *COMMIT_PAGE_SIZE_BITS.p() = which_power_of_two(*COMMIT_PAGE_SIZE.p()) as usize;
    }

    /// Sets memory permissions on executable memory chunks. This entails page
    /// header (RW), guard pages (no access) and the object area (code modification
    /// permissions).
    pub unsafe fn set_permissions_on_executable_memory_chunk(
        this: *mut Self,
        vm: *mut VirtualMemory,
        start: usize,
        chunk_size: usize,
    ) -> bool {
        // All addresses and sizes must be aligned to the commit page size.
        if Isolate::requires_code_range((*this).isolate) {
            // The pages of the code range are already mapped RWX, we just need to
            // recommit them.
            VirtualMemory::recommit_pages(vm, start, chunk_size, PageAllocatorPermission::ReadWriteExecute)
        } else {
            VirtualMemory::set_permissions(vm, start, chunk_size, MutablePage::get_code_modification_permission())
        }
    }

    pub unsafe fn lookup_chunk_containing_address(this: *const Self, addr: usize) -> *const MemoryChunk {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).chunks_mutex));
        Self::lookup_chunk_containing_address_in_safepoint(this, addr)
    }

    pub unsafe fn lookup_chunk_containing_address_in_safepoint(this: *const Self, addr: usize) -> *const MemoryChunk {
        // All threads should be either parked or in a safepoint whenever this method
        // is called, thus pages cannot be allocated or freed at the same time and a
        // mutex is not required here.
        // As the address may not correspond to a valid heap object, the chunk we
        // obtain below is not necessarily a valid chunk.
        let chunk = MemoryChunk::from_address(addr);
        // Check if it corresponds to a known normal or large page.
        let normal_page_it = UnorderedSetMemoryChunk::find_const(
            &raw const (*this).normal_pages,
            &raw const chunk as *const *const MemoryChunk,
        );
        if ne_hash_const_iterator::<*const MemoryChunk, *const MemoryChunk>(
            normal_page_it,
            UnorderedSetMemoryChunk::end_const(&raw const (*this).normal_pages),
        ) {
            // This code can run from the shared heap isolate and the slot may point
            // into a client heap isolate, so ignore the isolate check.
            if BasePage::contains(MemoryChunk::metadata_no_isolate_check(chunk), addr) {
                return chunk;
            }
        } else {
            let large_page_it = SetMemoryChunk::upper_bound_memory_chunk(
                &raw const (*this).large_pages,
                &raw const chunk as *const *const MemoryChunk,
            );
            if ne_tree_const_iterator::<*const MemoryChunk, __tree_node<*const MemoryChunk, *const MemoryChunk>>(
                large_page_it,
                SetMemoryChunk::begin_const(&raw const (*this).large_pages),
            ) {
                // The chunk could be inside a large page.
                let large_page_chunk = *TreeConstIteratorMemoryChunk::deref::<*const MemoryChunk>(&next::<
                    TreeConstIteratorMemoryChunk,
                >(
                    large_page_it, -1
                ));
                // This code can run from the shared heap isolate and the slot may point
                // into a client heap isolate, so ignore the isolate check.
                if BasePage::contains(MemoryChunk::metadata_no_isolate_check_const(large_page_chunk), addr) {
                    return large_page_chunk;
                }
            }
        }
        // Not found in any page.
        std::ptr::null::<MemoryChunk>()
    }

    /// Insert and remove normal and large pages that are owned by this allocator.
    pub unsafe fn record_memory_chunk_created(this: *mut Self, metadata: *const BasePage) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).chunks_mutex));
        if BasePage::is_large(metadata) {
            SetMemoryChunk::insert_move_move_2::<
                __tree_node<*const MemoryChunk, *const MemoryChunk>,
                (),
                (),
                AllocatorMemoryChunkPtrTreeNode,
            >(&raw mut (*this).large_pages, &mut BasePage::chunk_const(metadata));
        } else {
            UnorderedSetMemoryChunk::insert(&raw mut (*this).normal_pages, &mut BasePage::chunk_const(metadata));
        }
    }

    pub unsafe fn record_memory_chunk_destroyed(this: *mut Self, metadata: *const BasePage) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).chunks_mutex));
        if BasePage::is_large(metadata) {
            SetMemoryChunk::erase_k::<
                __tree_node<*const MemoryChunk, *const MemoryChunk>,
                AllocatorMemoryChunkPtrTreeNode,
            >(&raw mut (*this).large_pages, &BasePage::chunk_const(metadata));
        } else {
            UnorderedSetMemoryChunk::erase_k(&raw mut (*this).normal_pages, &BasePage::chunk_const(metadata));
        }
    }

    pub unsafe fn delete_memory_chunk(metadata: *mut MutablePage) {
        // The Metadata contains a VirtualMemory reservation and the destructor will
        // release the MemoryChunk.
        if BasePage::is_large(metadata as *const BasePage) {
            LargePage::destroy(metadata as *mut LargePage);
        } else {
            NormalPage::destroy(metadata as *mut NormalPage);
        }
        rt::free(metadata as *mut rt::c_void);
    }

    pub unsafe fn update_allocated_space_limits(this: *mut Self, low: usize, high: usize, executable: Executability) {
        // The use of atomic primitives does not guarantee correctness (wrt.
        // desired semantics) by default. The loop here ensures that we update the
        // values only if they did not change in between.
        let mut ptr: usize;
        match executable {
            Executability::NOT_EXECUTABLE => {
                ptr = AtomicBaseUsize::load(
                    &raw const (*this).lowest_not_executable_ever_allocated.base.base,
                    MEMORY_ORDER_RELAXED,
                );
                while low < ptr
                    && !AtomicBaseUsize::compare_exchange_weak(
                        &raw mut (*this).lowest_not_executable_ever_allocated.base.base,
                        &raw mut ptr,
                        low,
                        MEMORY_ORDER_ACQ_REL,
                    )
                {}
                ptr = AtomicBaseUsize::load(
                    &raw const (*this).highest_not_executable_ever_allocated.base.base,
                    MEMORY_ORDER_RELAXED,
                );
                while high > ptr
                    && !AtomicBaseUsize::compare_exchange_weak(
                        &raw mut (*this).highest_not_executable_ever_allocated.base.base,
                        &raw mut ptr,
                        high,
                        MEMORY_ORDER_ACQ_REL,
                    )
                {}
            }
            Executability::EXECUTABLE => {
                ptr = AtomicBaseUsize::load(
                    &raw const (*this).lowest_executable_ever_allocated.base.base,
                    MEMORY_ORDER_RELAXED,
                );
                while low < ptr
                    && !AtomicBaseUsize::compare_exchange_weak(
                        &raw mut (*this).lowest_executable_ever_allocated.base.base,
                        &raw mut ptr,
                        low,
                        MEMORY_ORDER_ACQ_REL,
                    )
                {}
                ptr = AtomicBaseUsize::load(
                    &raw const (*this).highest_executable_ever_allocated.base.base,
                    MEMORY_ORDER_RELAXED,
                );
                while high > ptr
                    && !AtomicBaseUsize::compare_exchange_weak(
                        &raw mut (*this).highest_executable_ever_allocated.base.base,
                        &raw mut ptr,
                        high,
                        MEMORY_ORDER_ACQ_REL,
                    )
                {}
            }
        }
    }
}
