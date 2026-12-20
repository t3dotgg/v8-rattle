// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-allocator.cc, src/heap/memory-allocator.h

use crate::imports::madvise;
use crate::include::v8_internal::{KB, kNullAddress};
use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_Permission, PageAllocator_SharedMemory,
    PageAllocator_vtable,
};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed};
use crate::lib::__hash_table::__Cr_op_ne_T_T_abc4b;
use crate::lib::__iterator::next::__Cr_next_T_isize_28_3408b;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_SharedMemoryMapping_ef776;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_MemoryChunkAllocationResult_0,
    __optional_move_base_VirtualMemory_0, __optional_storage_base_Result_,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_5034};
use crate::lib::__vector::vector::{__Cr_vector_NormalPage_ptr_f8e8a, vector_LargePage_ptr, vector_MutablePage_ptr};
use crate::lib::set::set_const_MemoryChunk_ptr;
use crate::lib::unordered_set::unordered_set_c981;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bits::{IsPowerOfTwo_usize, WhichPowerOfTwo_usize};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::page_allocator::SharedMemory;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::common::code_memory_access::{RwxMemoryWriteScope, ThreadIsolation};
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, CODE_LO_SPACE, CODE_SPACE, EXECUTABLE, Executability, LO_SPACE, NEW_LO_SPACE,
    NEW_SPACE, NOT_EXECUTABLE, OLD_SPACE, PageSize, RO_SPACE, SHARED_LO_SPACE, SHARED_SPACE, SHARED_TRUSTED_LO_SPACE,
    SHARED_TRUSTED_SPACE, TRUSTED_LO_SPACE, TRUSTED_SPACE, kZapValue, page_size,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::{CodePageMemoryModificationScopeForDebugging, Heap};
use crate::src::heap::large_page::LargePage;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunk_Flag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::memory_pool::{MemoryPool, PooledPage, PooledPage_Result_};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::{ReadOnlyPage, ReadOnlySpace};
use crate::src::heap::spaces::{Space, Space_vtable};
use crate::src::heap::zapping::{ShouldZapGarbage, ZapBlock};
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::TryCast_MutablePage_BasePage;
use crate::src::utils::allocation::{CommitPageSize, FreePages, VirtualMemory};

pub static MemoryAllocator_commit_page_size_: rt::Global<usize> = rt::Global::new(0);

pub static MemoryAllocator_commit_page_size_bits_: rt::Global<usize> = rt::Global::new(0);

impl MemoryAllocator {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        code_page_allocator: *mut PageAllocator,
        trusted_page_allocator: *mut PageAllocator,
        page_pool: *mut MemoryPool,
        capacity: usize,
    ) {
        (*this).isolate_ = isolate;
        (*this).data_page_allocator_ = Isolate::page_allocator(isolate);
        (*this).read_only_page_allocator_ = IsolateGroup::read_only_page_allocator(IsolateGroup::current());
        (*this).code_page_allocator_ = code_page_allocator;
        (*this).trusted_page_allocator_ = trusted_page_allocator;
        (*this).capacity_ = RoundUp_usize(capacity, NormalPage::kPageSize as isize);
        (*this).size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).size_executable_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).lowest_not_executable_ever_allocated_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(usize::MAX);
        (*this).highest_not_executable_ever_allocated_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(kNullAddress);
        (*this).lowest_executable_ever_allocated_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(usize::MAX);
        (*this).highest_executable_ever_allocated_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(kNullAddress);
        (*this).reserved_chunk_at_virtual_memory_limit_ =
            __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_new_5e35f();
        (*this).pool_ = page_pool;
        (*this).normal_pages_ = unordered_set_c981::new();
        set_const_MemoryChunk_ptr::ctor(&raw mut (*this).large_pages_);
        Mutex::ctor(&raw mut (*this).chunks_mutex_);
        (*this).delayed_then_pooled_pages_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).delayed_then_pooled_large_pages_ = vector_LargePage_ptr::new();
        (*this).delayed_then_released_pages_ = vector_MutablePage_ptr::new();
    }

    pub unsafe fn TearDown(this: *mut Self) {
        let pool = Self::memory_pool(this);
        if !pool.is_null() {
            MemoryPool::ReleaseOnTearDown(pool, (*this).isolate_);
        }
        // Check that spaces were torn down before MemoryAllocator.
        // TODO(gc) this will be true again when we fix FreeMemory.
        // DCHECK_EQ(0, size_executable_);
        (*this).capacity_ = 0;
        if __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_to_bool_const_a5a8d(
            &raw const (*this).reserved_chunk_at_virtual_memory_limit_,
        ) {
            VirtualMemory::Free(
                __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_op_arrow_85e75(
                    &raw mut (*this).reserved_chunk_at_virtual_memory_limit_,
                ),
            );
        }
        (*this).code_page_allocator_ = std::ptr::null_mut::<PageAllocator>();
        (*this).data_page_allocator_ = std::ptr::null_mut::<PageAllocator>();
        (*this).read_only_page_allocator_ = std::ptr::null_mut::<PageAllocator>();
        (*this).trusted_page_allocator_ = std::ptr::null_mut::<PageAllocator>();
    }

    pub unsafe fn GetPooledChunksCount(this: *mut Self) -> usize {
        if !Self::memory_pool(this).is_null() {
            MemoryPool::GetCount(Self::memory_pool(this), (*this).isolate_)
        } else {
            0
        }
    }

    pub unsafe fn GetSharedPooledChunksCount(this: *mut Self) -> usize {
        if !Self::memory_pool(this).is_null() { MemoryPool::GetSharedCount(Self::memory_pool(this)) } else { 0 }
    }

    pub unsafe fn GetTotalPooledChunksCount(this: *mut Self) -> usize {
        if !Self::memory_pool(this).is_null() { MemoryPool::GetTotalCount(Self::memory_pool(this)) } else { 0 }
    }

    pub unsafe fn ReleasePooledChunksImmediately(this: *mut Self) {
        let pool = Self::memory_pool(this);
        if !pool.is_null() {
            MemoryPool::ReleaseImmediately(pool, (*this).isolate_);
        }
    }

    /// Frees the given memory region.
    pub unsafe fn FreeMemoryRegion(this: *mut Self, page_allocator: *mut PageAllocator, base: usize, size: usize) {
        FreePages(page_allocator, base as *mut rt::c_void, size);
    }
}

pub unsafe fn HandleAllocationFailure(heap: *mut Heap, executable: Executability) -> usize {
    if !Heap::deserialization_complete(heap) {
        Heap::FatalProcessOutOfMemory(
            heap,
            if executable == EXECUTABLE {
                c"Executable MemoryChunk allocation failed during deserialization.".as_ptr()
            } else {
                c"MemoryChunk allocation failed during deserialization.".as_ptr()
            },
        );
    }
    kNullAddress
}

impl MemoryAllocator {
    /// Internal raw allocation method that allocates an aligned MemoryChunk and
    /// sets the right memory permissions.
    pub unsafe fn AllocateAlignedMemory(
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
        let permissions: PageAllocator_Permission = if executable == EXECUTABLE {
            MutablePage::GetCodeModificationPermission()
        } else {
            PageAllocator::kReadWrite
        };
        let mut page_allocation_hint = PageAllocator_AllocationHint::new().WithAddress(address_hint);
        if hint.MayGrow() {
            page_allocation_hint = page_allocation_hint.WithMayGrow();
        }
        rt::local!(reservation, VirtualMemory);
        VirtualMemory::ctor_PageAllocator_ptr(
            reservation,
            page_allocator,
            chunk_size,
            page_allocation_hint,
            alignment,
            permissions,
        );
        let _reservation = rt::guard(reservation);
        if !VirtualMemory::IsReserved(reservation) {
            return HandleAllocationFailure(Isolate::heap((*this).isolate_), executable);
        }
        // We cannot use the last chunk in the address space because we would
        // overflow when comparing top and limit if this chunk is used for a
        // linear allocation area.
        if VirtualMemory::address(reservation).wrapping_add(chunk_size) == 0 {
            rt::check!(
                !__Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_to_bool_const_a5a8d(
                    &raw const (*this).reserved_chunk_at_virtual_memory_limit_
                ),
                V8_Fatal,
                c"!reserved_chunk_at_virtual_memory_limit_"
            );
            __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::op_assign_VirtualMemory_0(
                &raw mut (*this).reserved_chunk_at_virtual_memory_limit_,
                reservation,
            );
            rt::check!(
                __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_to_bool_const_a5a8d(
                    &raw const (*this).reserved_chunk_at_virtual_memory_limit_
                ),
                V8_Fatal,
                c"reserved_chunk_at_virtual_memory_limit_"
            );
            // Retry reserve virtual memory.
            {
                rt::temp!(t_1, VirtualMemory);
                VirtualMemory::ctor_PageAllocator_ptr(
                    t_1.p(),
                    page_allocator,
                    chunk_size,
                    page_allocation_hint,
                    alignment,
                    permissions,
                );
                VirtualMemory::op_assign(reservation, t_1.live());
            }
            if !VirtualMemory::IsReserved(reservation) {
                return HandleAllocationFailure(Isolate::heap((*this).isolate_), executable);
            }
        }
        let base = VirtualMemory::address(reservation);
        // The sandbox reservation is marked MADV_DONTDUMP so that its multi-TB
        // virtual range doesn't force the kernel to walk the whole thing on crash.
        // Re-mark committed heap chunks as dumpable so crash investigations still
        // see live objects. Harmless no-op for chunks outside the sandbox.
        madvise(base as *mut rt::c_void, chunk_size, 17);
        if executable == EXECUTABLE {
            ThreadIsolation::RegisterJitPage(base, chunk_size);
        }
        Self::UpdateAllocatedSpaceLimits(this, base, base.wrapping_add(chunk_size), executable);
        VirtualMemory::op_assign(controller, reservation);
        base
    }

    /// Computes the size of a MemoryChunk from the size of the object_area.
    pub unsafe fn ComputeChunkSize(area_size: usize, space: AllocationSpace) -> usize {
        //
        // +----------------------------+<- base aligned at MemoryChunk::kAlignment
        // |          Header            |
        // +----------------------------+<- area_start_ (base + area_start_)
        // |           Area             |
        // +----------------------------+<- area_end_ (area_start + area_size)
        // |  Committed but not used    |
        // +----------------------------+<- base + chunk_size
        //

        RoundUp_usize(
            MemoryChunkLayout::ObjectStartOffsetInMemoryChunk(space).wrapping_add(area_size),
            Self::GetCommitPageSize(),
        )
    }

    pub unsafe fn AllocateUninitializedChunkAt(
        ret: *mut __Cr_optional_695cf<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >,
        this: *mut Self,
        space: *mut BaseSpace,
        area_size: usize,
        executable: Executability,
        hint: usize,
        page_size: PageSize,
        allocation_hint: AllocationHint,
    ) {
        rt::local!(reservation, VirtualMemory);
        VirtualMemory::ctor(reservation);
        let _reservation = rt::guard(reservation);
        let chunk_size = Self::ComputeChunkSize(area_size, BaseSpace::identity(space));
        let base = Self::AllocateAlignedMemory(
            this,
            chunk_size,
            area_size,
            MemoryChunk::GetAlignmentForAllocation() as usize,
            BaseSpace::identity(space),
            executable,
            hint as *mut rt::c_void,
            reservation,
            page_size,
            allocation_hint,
        );
        if base == kNullAddress {
            *ret = __Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_new_5e35f();
            return;
        }
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*this).size_.base, VirtualMemory::size(reservation));
        // Update executable memory size.
        if executable == EXECUTABLE {
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*this).size_executable_.base,
                VirtualMemory::size(reservation),
            );
        }
        if ShouldZapGarbage() {
            if executable == EXECUTABLE {
                rt::local!(memory_write_scope, CodePageMemoryModificationScopeForDebugging);
                CodePageMemoryModificationScopeForDebugging::ctor_Heap_ptr(
                    memory_write_scope,
                    Isolate::heap((*this).isolate_),
                    reservation,
                    AddressRegion::new_usize(base, chunk_size),
                );
                let _memory_write_scope = rt::guard(memory_write_scope);
                ZapBlock(base, chunk_size, kZapValue);
            } else {
                // Zap both page header and object area at once. No guard page in-between.
                ZapBlock(base, chunk_size, kZapValue);
            }
        }
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::NewEvent(
                Isolate::v8_file_logger((*this).isolate_),
                c"MemoryChunk".as_ptr(),
                base as *mut rt::c_void,
                chunk_size,
            );
        }
        let area_start =
            base.wrapping_add(MemoryChunkLayout::ObjectStartOffsetInMemoryChunk(BaseSpace::identity(space)));
        let area_end = area_start.wrapping_add(area_size);
        {
            rt::temp!(t_1, MemoryAllocator_MemoryChunkAllocationResult);
            let v_2 = t_1.p();
            (*v_2).chunk = base as *mut rt::c_void;
            (*v_2).optional_metadata = std::ptr::null_mut::<rt::c_void>();
            (*v_2).size = chunk_size;
            (*v_2).area_start = area_start;
            (*v_2).area_end = area_end;
            VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*v_2).reservation, reservation);
            __Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::ctor_MemoryChunkAllocationResult_0(ret, t_1.live());
        }
    }

    /// Partially release |bytes_to_free| bytes starting at |start_free|. Note that
    /// internally memory is freed from |start_free| to the end of the reservation.
    /// Additional memory beyond the page is not accounted though, so
    /// |bytes_to_free| is computed by the caller.
    pub unsafe fn PartialFreeMemory(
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
            let page_size = Self::GetCommitPageSize() as usize;
            rt::check!(
                VirtualMemory::SetPermissions(
                    reservation,
                    BasePage::area_end(chunk),
                    page_size,
                    PageAllocator::kNoAccess
                ),
                V8_Fatal,
                c"reservation->SetPermissions(chunk->area_end(), page_size, PageAllocator::kNoAccess)"
            );
        }
        // On e.g. Windows, a reservation may be larger than a page and releasing
        // partially starting at |start_free| will also release the potentially
        // unused part behind the current page.
        let released_bytes = VirtualMemory::Release(reservation, start_free);
        __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(&raw mut (*this).size_.base, released_bytes);
    }

    pub unsafe fn UnregisterSharedMemoryChunk(this: *mut Self, chunk: *mut BasePage) {
        let reservation = BasePage::reserved_memory(chunk);
        let size: usize = if VirtualMemory::IsReserved(reservation) {
            VirtualMemory::size(reservation)
        } else {
            BasePage::size(chunk)
        };
        __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(&raw mut (*this).size_.base, size);
    }

    pub unsafe fn UnregisterMemoryChunk(this: *mut Self, base_page: *mut BasePage) {
        let chunk = BasePage::Chunk(base_page);
        let reservation = BasePage::reserved_memory(base_page);
        let size: usize = if VirtualMemory::IsReserved(reservation) {
            VirtualMemory::size(reservation)
        } else {
            BasePage::size(base_page)
        };
        __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(&raw mut (*this).size_.base, size);
        if BasePage::is_executable(base_page) {
            __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(&raw mut (*this).size_executable_.base, size);
            ThreadIsolation::UnregisterJitPage(MemoryChunk::address(chunk), BasePage::size(base_page));
        }
        // For non-RO pages we want to set them as UNREGISTERED to allow actually
        // freeing them.
        let mut page = std::ptr::null_mut::<MutablePage>();
        if TryCast_MutablePage_BasePage(base_page, &raw mut page) {
            BasePage::set_is_unregistered(page as *mut BasePage);
        }
    }

    /// Performs all necessary bookkeeping to free the memory, but does not free
    /// it.
    pub unsafe fn UnregisterMutableMemoryChunk(this: *mut Self, page: *mut MutablePage) {
        Self::UnregisterMemoryChunk(this, page as *mut BasePage);
    }

    pub unsafe fn UnregisterReadOnlyPage(this: *mut Self, page: *mut ReadOnlyPage) {
        Self::UnregisterMemoryChunk(this, page as *mut BasePage);
    }

    pub unsafe fn FreeReadOnlyPage(this: *mut Self, chunk: *mut ReadOnlyPage) {
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::DeleteEvent(
                Isolate::v8_file_logger((*this).isolate_),
                c"MemoryChunk".as_ptr(),
                chunk as *mut rt::c_void,
            );
        }
        Self::UnregisterSharedMemoryChunk(this, chunk as *mut BasePage);
        let allocator = Self::page_allocator(this, RO_SPACE);
        let reservation = BasePage::reserved_memory(chunk as *mut BasePage);
        if VirtualMemory::IsReserved(reservation) {
            VirtualMemory::Free(reservation);
        } else {
            // Only read-only pages can have a non-initialized reservation object. This
            // happens when the pages are remapped to multiple locations and where the
            // reservation would therefore be invalid.
            Self::FreeMemoryRegion(
                this,
                allocator,
                BasePage::ChunkAddress(chunk as *const BasePage),
                RoundUp_usize(
                    BasePage::size(chunk as *const BasePage),
                    ((**(allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(allocator) as isize,
                ),
            );
        }
        if !chunk.is_null() {
            ReadOnlyPage::dtor(chunk);
            rt::operator_delete(chunk as *mut rt::c_void);
        }
    }

    /// PreFreeMemory logically frees the object, i.e., it unregisters the
    /// memory, logs a delete event and adds the chunk to remembered unmapped
    /// pages.
    pub unsafe fn PreFreeMemory(this: *mut Self, chunk_metadata: *mut MutablePage) {
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::DeleteEvent(
                Isolate::v8_file_logger((*this).isolate_),
                c"MemoryChunk".as_ptr(),
                chunk_metadata as *mut rt::c_void,
            );
        }
        Self::RecordMemoryChunkDestroyed(this, chunk_metadata as *const BasePage);
        Self::UnregisterMutableMemoryChunk(this, chunk_metadata);
        Heap::RememberUnmappedPage(
            Isolate::heap((*this).isolate_),
            chunk_metadata as usize,
            BasePage::is_evacuation_candidate(chunk_metadata as *const BasePage),
        );
        MutablePage::ReleaseAllAllocatedMemory(chunk_metadata);
        BasePage::set_is_pre_freed(chunk_metadata as *mut BasePage);
    }

    /// PerformFreeMemory can be called concurrently when PreFree was executed
    /// before.
    pub unsafe fn PerformFreeMemory(this: *mut Self, chunk_metadata: *mut MutablePage) {
        Self::DeleteMemoryChunk(chunk_metadata);
    }

    pub unsafe fn Free(this: *mut Self, mode: MemoryAllocator_FreeMode, page_metadata: *mut MutablePage) {
        Self::PreFreeMemory(this, page_metadata);
        match mode {
            memory_allocator_free_mode::kImmediately => {
                Self::PerformFreeMemory(this, page_metadata);
            }
            memory_allocator_free_mode::kDelayThenPool | memory_allocator_free_mode::kDelayThenRelease => 'switch: {
                if mode == memory_allocator_free_mode::kDelayThenPool {
                    if !Self::memory_pool(this).is_null() {
                        if BasePage::is_large(page_metadata as *const BasePage) {
                            vector_LargePage_ptr::__Cr_push_back_T_780bf(
                                &raw mut (*this).delayed_then_pooled_large_pages_,
                                page_metadata as *mut LargePage,
                            );
                        } else {
                            __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_T_780bf(
                                &raw mut (*this).delayed_then_pooled_pages_,
                                page_metadata as *mut NormalPage,
                            );
                        }
                        break 'switch;
                    }
                }
                vector_MutablePage_ptr::__Cr_push_back_T_7444b(
                    &raw mut (*this).delayed_then_released_pages_,
                    page_metadata,
                );
            }
            memory_allocator_free_mode::kPool => {
                let pool = Self::memory_pool(this);
                if !pool.is_null() {
                    MemoryPool::Add(pool, (*this).isolate_, page_metadata);
                } else {
                    Self::PerformFreeMemory(this, page_metadata);
                }
            }
            _ => {}
        }
    }

    pub unsafe fn ReleaseDelayedPages(this: *mut Self) {
        for delayed_page in rt::values(
            vector_MutablePage_ptr::begin(&raw mut (*this).delayed_then_released_pages_).__i_,
            vector_MutablePage_ptr::end(&raw mut (*this).delayed_then_released_pages_).__i_,
        ) {
            Self::PerformFreeMemory(this, delayed_page);
        }
        vector_MutablePage_ptr::__Cr_clear_b473f(&raw mut (*this).delayed_then_released_pages_);
        if Self::memory_pool(this).is_null() {
            return;
        }
        for delayed_page in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin(&raw mut (*this).delayed_then_pooled_pages_).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end(&raw mut (*this).delayed_then_pooled_pages_).__i_,
        ) {
            MemoryPool::Add(Self::memory_pool(this), (*this).isolate_, delayed_page as *mut MutablePage);
        }
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_clear_b473f(&raw mut (*this).delayed_then_pooled_pages_);
        MemoryPool::AddLarge(
            Self::memory_pool(this),
            (*this).isolate_,
            &raw mut (*this).delayed_then_pooled_large_pages_,
        );
        // AddLarge() leaves pages that couldn't be pooled in the vector to be
        // released afterwards.
        for delayed_page in rt::values(
            vector_LargePage_ptr::begin(&raw mut (*this).delayed_then_pooled_large_pages_).__i_,
            vector_LargePage_ptr::end(&raw mut (*this).delayed_then_pooled_large_pages_).__i_,
        ) {
            Self::PerformFreeMemory(this, delayed_page as *mut MutablePage);
        }
        vector_LargePage_ptr::__Cr_clear_b473f(&raw mut (*this).delayed_then_pooled_large_pages_);
    }

    pub unsafe fn AllocatePage(
        this: *mut Self,
        alloc_mode: MemoryAllocator_AllocationMode,
        space: *mut Space,
        executable: Executability,
    ) -> *mut NormalPage {
        let size = MemoryChunkLayout::AllocatableMemoryInMemoryChunk(BaseSpace::identity(space as *const BaseSpace));
        let mut chunk_info = __Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_new_5e35f();
        let _chunk_info = rt::guard(&raw mut chunk_info);
        if alloc_mode == memory_allocator_allocation_mode::kTryDelayedAndPooled {
            {
                rt::temp!(t_1, __Cr_optional_695cf<MemoryAllocator_MemoryChunkAllocationResult, __optional_move_base_MemoryChunkAllocationResult_0>);
                Self::AllocateUninitializedPageFromDelayedOrPool(t_1.p(), this, space);
                __Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::op_assign_optional_MemoryChunkAllocationResult_ref(&raw mut chunk_info, t_1.live());
            }
        }
        if !__Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_to_bool_const_a816d(&raw const chunk_info)
        {
            {
                rt::temp!(t_2, __Cr_optional_695cf<MemoryAllocator_MemoryChunkAllocationResult, __optional_move_base_MemoryChunkAllocationResult_0>);
                Self::AllocateUninitializedChunk(
                    t_2.p(),
                    this,
                    space as *mut BaseSpace,
                    size,
                    executable,
                    page_size::kRegular,
                    AllocationHint::new(),
                );
                __Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::op_assign_optional_MemoryChunkAllocationResult_ref(&raw mut chunk_info, t_2.live());
            }
        }
        if !__Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_to_bool_const_a816d(&raw const chunk_info)
        {
            return std::ptr::null_mut::<NormalPage>();
        }
        let mut trusted_flags = Flags::<MemoryChunk_Flag, usize>::base_new_c3c67();
        if (*__Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_op_arrow_f3827(&raw mut chunk_info))
        .optional_metadata
        .is_null()
        {
            (*__Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_op_arrow_f3827(&raw mut chunk_info))
            .optional_metadata = rt::malloc(size_of::<NormalPage>());
        }
        let metadata: *mut NormalPage = {
            rt::temp!(t_4, VirtualMemory);
            let p_3 = (*__Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_op_arrow_f3827(&raw mut chunk_info))
            .optional_metadata as *mut NormalPage;
            NormalPage::ctor(
                p_3,
                Isolate::heap((*this).isolate_),
                space as *mut BaseSpace,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .size,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .area_start,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .area_end,
                {
                    VirtualMemory::ctor_VirtualMemory_ref(
                        t_4.p(),
                        &raw mut (*__Cr_optional_695cf::<
                            MemoryAllocator_MemoryChunkAllocationResult,
                            __optional_move_base_MemoryChunkAllocationResult_0,
                        >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                        .reservation,
                    );
                    t_4.live()
                },
                executable,
                &raw mut trusted_flags,
            );
            p_3
        };
        if executable != 0 {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize a new MemoryChunk.".as_ptr()));
            MemoryChunk::ctor(
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .chunk as *mut MemoryChunk,
                trusted_flags,
                metadata as *mut BasePage,
            );
        } else {
            MemoryChunk::ctor(
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .chunk as *mut MemoryChunk,
                trusted_flags,
                metadata as *mut BasePage,
            );
        }
        ((**(space as *const *const Space_vtable)).InitializePage)(space, metadata as *mut MutablePage);
        Self::RecordMemoryChunkCreated(this, metadata as *const BasePage);
        metadata
    }

    pub unsafe fn AllocateReadOnlyPage(this: *mut Self, space: *mut ReadOnlySpace, hint: usize) -> *mut ReadOnlyPage {
        let size = MemoryChunkLayout::AllocatableMemoryInMemoryChunk(RO_SPACE);
        rt::local!(chunk_info, __Cr_optional_695cf<MemoryAllocator_MemoryChunkAllocationResult, __optional_move_base_MemoryChunkAllocationResult_0>);
        Self::AllocateUninitializedChunkAt(
            chunk_info,
            this,
            space as *mut BaseSpace,
            size,
            NOT_EXECUTABLE,
            hint,
            page_size::kRegular,
            AllocationHint::new(),
        );
        let _chunk_info = rt::guard(chunk_info);
        if !__Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_to_bool_const_a816d(chunk_info)
        {
            return std::ptr::null_mut::<ReadOnlyPage>();
        }
        rt::check!(
            (*__Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_op_arrow_f3827(chunk_info))
            .optional_metadata
            .is_null(),
            V8_Fatal,
            c"(chunk_info->optional_metadata) == nullptr"
        );
        let metadata: *mut ReadOnlyPage = {
            rt::temp!(t_2, VirtualMemory);
            let p_1 = rt::operator_new(size_of::<ReadOnlyPage>()) as *mut ReadOnlyPage;
            ReadOnlyPage::ctor(
                p_1,
                Isolate::heap((*this).isolate_),
                space as *mut BaseSpace,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(chunk_info))
                .size,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(chunk_info))
                .area_start,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(chunk_info))
                .area_end,
                {
                    VirtualMemory::ctor_VirtualMemory_ref(
                        t_2.p(),
                        &raw mut (*__Cr_optional_695cf::<
                            MemoryAllocator_MemoryChunkAllocationResult,
                            __optional_move_base_MemoryChunkAllocationResult_0,
                        >::__Cr_op_arrow_f3827(chunk_info))
                        .reservation,
                    );
                    t_2.live()
                },
            );
            p_1
        };
        MemoryChunk::ctor(
            (*__Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_op_arrow_f3827(chunk_info))
            .chunk as *mut MemoryChunk,
            ReadOnlyPage::InitialFlags(metadata),
            metadata as *mut BasePage,
        );
        metadata
    }

    pub unsafe fn RemapSharedPage(
        this: *mut Self,
        shared_memory: *mut PageAllocator_SharedMemory,
        new_address: usize,
    ) -> __Cr_unique_ptr_SharedMemoryMapping_ef776 {
        SharedMemory::RemapTo(shared_memory as *const SharedMemory, new_address as *mut rt::c_void)
    }
}

pub unsafe fn IsPagePoolSupportedForLargeSpace(space: *mut LargeObjectSpace) -> bool {
    let identity = BaseSpace::identity(space as *const BaseSpace);
    identity == NEW_LO_SPACE || identity == LO_SPACE
}

impl MemoryAllocator {
    pub unsafe fn AllocateLargePage(
        this: *mut Self,
        space: *mut LargeObjectSpace,
        object_size: usize,
        executable: Executability,
        hint: AllocationHint,
    ) -> *mut LargePage {
        let mut chunk_info = __Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_new_5e35f();
        let _chunk_info = rt::guard(&raw mut chunk_info);
        if IsPagePoolSupportedForLargeSpace(space) {
            {
                rt::temp!(t_1, __Cr_optional_695cf<MemoryAllocator_MemoryChunkAllocationResult, __optional_move_base_MemoryChunkAllocationResult_0>);
                Self::TryAllocateUninitializedLargePageFromPool(t_1.p(), this, space as *mut Space, object_size);
                __Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::op_assign_optional_MemoryChunkAllocationResult_ref(&raw mut chunk_info, t_1.live());
            }
        }
        if !__Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_to_bool_const_a816d(&raw const chunk_info)
        {
            {
                rt::temp!(t_2, __Cr_optional_695cf<MemoryAllocator_MemoryChunkAllocationResult, __optional_move_base_MemoryChunkAllocationResult_0>);
                Self::AllocateUninitializedChunk(
                    t_2.p(),
                    this,
                    space as *mut BaseSpace,
                    object_size,
                    executable,
                    page_size::kLarge,
                    hint,
                );
                __Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::op_assign_optional_MemoryChunkAllocationResult_ref(&raw mut chunk_info, t_2.live());
            }
        }
        if !__Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_to_bool_const_a816d(&raw const chunk_info)
        {
            return std::ptr::null_mut::<LargePage>();
        }
        let mut trusted_flags = Flags::<MemoryChunk_Flag, usize>::base_new_c3c67();
        if (*__Cr_optional_695cf::<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >::__Cr_op_arrow_f3827(&raw mut chunk_info))
        .optional_metadata
        .is_null()
        {
            (*__Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_op_arrow_f3827(&raw mut chunk_info))
            .optional_metadata = rt::malloc(size_of::<LargePage>());
        }
        let metadata: *mut LargePage = {
            rt::temp!(t_4, VirtualMemory);
            let p_3 = (*__Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_op_arrow_f3827(&raw mut chunk_info))
            .optional_metadata as *mut LargePage;
            LargePage::ctor(
                p_3,
                Isolate::heap((*this).isolate_),
                space as *mut BaseSpace,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .size,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .area_start,
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .area_end,
                {
                    VirtualMemory::ctor_VirtualMemory_ref(
                        t_4.p(),
                        &raw mut (*__Cr_optional_695cf::<
                            MemoryAllocator_MemoryChunkAllocationResult,
                            __optional_move_base_MemoryChunkAllocationResult_0,
                        >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                        .reservation,
                    );
                    t_4.live()
                },
                executable,
                &raw mut trusted_flags,
            );
            p_3
        };
        if executable != 0 {
            let _scope = rt::scoped(RwxMemoryWriteScope::new(c"Initialize a new MemoryChunk.".as_ptr()));
            MemoryChunk::ctor(
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .chunk as *mut MemoryChunk,
                trusted_flags,
                metadata as *mut BasePage,
            );
        } else {
            MemoryChunk::ctor(
                (*__Cr_optional_695cf::<
                    MemoryAllocator_MemoryChunkAllocationResult,
                    __optional_move_base_MemoryChunkAllocationResult_0,
                >::__Cr_op_arrow_f3827(&raw mut chunk_info))
                .chunk as *mut MemoryChunk,
                trusted_flags,
                metadata as *mut BasePage,
            );
        }
        Self::RecordMemoryChunkCreated(this, metadata as *const BasePage);
        metadata
    }

    pub unsafe fn ResizeLargePage(
        this: *mut Self,
        page: *mut LargePage,
        old_object_size: usize,
        new_object_size: usize,
    ) -> bool {
        let old_reservation_size = VirtualMemory::size(&raw const (*page).base.base.reservation_);
        let old_page_end = VirtualMemory::end(&raw const (*page).base.base.reservation_);
        let new_area_end = BasePage::area_start(page as *const BasePage).wrapping_add(new_object_size);
        let new_page_end = RoundUp_usize(new_area_end, Self::GetCommitPageSize());
        let new_page_size = new_page_end.wrapping_sub(BasePage::ChunkAddress(page as *const BasePage));
        if old_page_end == new_page_end {
            // We were able to grow the object without growing its owning page.
            BasePage::set_area_end(page as *mut BasePage, new_area_end);
            return true;
        }
        // Currently we only support growing.
        if !VirtualMemory::Resize(
            &raw mut (*page).base.base.reservation_,
            BasePage::ChunkAddress(page as *const BasePage),
            new_page_size,
            PageAllocator::kReadWrite,
        ) {
            return false;
        }
        BasePage::set_area_end(page as *mut BasePage, new_area_end);
        BasePage::set_size(page as *mut BasePage, new_page_size);
        Self::UpdateAllocatedSpaceLimits(
            this,
            BasePage::ChunkAddress(page as *const BasePage),
            new_page_end,
            NOT_EXECUTABLE,
        );
        __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(&raw mut (*this).size_.base, old_reservation_size);
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*this).size_.base,
            VirtualMemory::size(&raw const (*page).base.base.reservation_),
        );
        true
    }

    /// See AllocatePage for public interface. Note that currently we only
    /// support pools for NOT_EXECUTABLE pages of size MemoryChunk::kPageSize.
    pub unsafe fn AllocateUninitializedPageFromDelayedOrPool(
        ret: *mut __Cr_optional_695cf<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >,
        this: *mut Self,
        space: *mut Space,
    ) {
        let mut maybe_result = __Cr_optional_15d95::<PooledPage_Result_>::__Cr_new_0c043();
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new_Mutex_ref(&raw mut (*this).chunks_mutex_));
            if !__Cr_vector_NormalPage_ptr_f8e8a::empty(&raw const (*this).delayed_then_pooled_pages_) {
                let metadata = *__Cr_vector_NormalPage_ptr_f8e8a::back(&raw mut (*this).delayed_then_pooled_pages_);
                __Cr_vector_NormalPage_ptr_f8e8a::__Cr_pop_back_a6347(&raw mut (*this).delayed_then_pooled_pages_);
                {
                    rt::temp!(t_1, PooledPage);
                    MemoryPool::CreatePooledPage(t_1.p(), Self::memory_pool(this), metadata);
                    __Cr_optional_15d95::<PooledPage_Result_>::__Cr_op_assign_T_444_0ee33(
                        &raw mut maybe_result,
                        &mut PooledPage::ToResult(t_1.live()),
                    );
                }
            }
        }
        if !__optional_storage_base_Result_::__Cr_has_value_const_8f61d(
            &raw const maybe_result.base.base.base.base.base,
        ) && !Self::memory_pool(this).is_null()
        {
            maybe_result = MemoryPool::Remove(Self::memory_pool(this), (*this).isolate_);
        }
        if !__optional_storage_base_Result_::__Cr_has_value_const_8f61d(
            &raw const maybe_result.base.base.base.base.base,
        ) {
            *ret = __Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_new_5e35f();
            return;
        }
        let size = NormalPage::kPageSize;
        let start = (*__Cr_optional_15d95::<PooledPage_Result_>::__Cr_op_arrow_35013(&raw mut maybe_result))
            .uninitialized_chunk
            .begin();
        // Pooled pages are always regular data pages.
        let mut reservation = VirtualMemory::new(Self::data_page_allocator(this), start, size as usize);
        let _reservation = rt::guard(&raw mut reservation);
        if ShouldZapGarbage() {
            ZapBlock(start, size as usize, kZapValue);
        }
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*this).size_.base, size as usize);
        Self::UpdateAllocatedSpaceLimits(this, start, start.wrapping_add(size as usize), NOT_EXECUTABLE);
        let area_start = start.wrapping_add(MemoryChunkLayout::ObjectStartOffsetInMemoryChunk(BaseSpace::identity(
            space as *const BaseSpace,
        )));
        let area_end = start.wrapping_add(size as usize);
        {
            rt::temp!(t_2, MemoryAllocator_MemoryChunkAllocationResult);
            let v_3 = t_2.p();
            (*v_3).chunk = (*__Cr_optional_15d95::<PooledPage_Result_>::__Cr_op_arrow_35013(&raw mut maybe_result))
                .uninitialized_chunk
                .begin() as *mut rt::c_void;
            (*v_3).optional_metadata =
                (*__Cr_optional_15d95::<PooledPage_Result_>::__Cr_op_arrow_35013(&raw mut maybe_result))
                    .uninitialized_metadata;
            (*v_3).size = size as usize;
            (*v_3).area_start = area_start;
            (*v_3).area_end = area_end;
            VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*v_3).reservation, &raw mut reservation);
            __Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::ctor_MemoryChunkAllocationResult_0(ret, t_2.live());
        }
    }

    pub unsafe fn TryAllocateUninitializedLargePageFromPool(
        ret: *mut __Cr_optional_695cf<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >,
        this: *mut Self,
        space: *mut Space,
        object_size: usize,
    ) {
        if Self::memory_pool(this).is_null() {
            *ret = __Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_new_5e35f();
            return;
        }
        let object_start_offset =
            MemoryChunkLayout::ObjectStartOffsetInMemoryChunk(BaseSpace::identity(space as *const BaseSpace));
        // Select a pooled large page which can store |object_size| bytes. In case the
        // page is larger than necessary, the next full GC will trim down its size.
        let mut maybe_result = MemoryPool::RemoveLarge(
            Self::memory_pool(this),
            (*this).isolate_,
            object_start_offset.wrapping_add(object_size),
        );
        if !__optional_storage_base_Result_::__Cr_has_value_const_8f61d(
            &raw const maybe_result.base.base.base.base.base,
        ) {
            *ret = __Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::__Cr_new_5e35f();
            return;
        }
        let start = (*__Cr_optional_15d95::<PooledPage_Result_>::__Cr_op_arrow_35013(&raw mut maybe_result))
            .uninitialized_chunk
            .begin();
        let size = (*__Cr_optional_15d95::<PooledPage_Result_>::__Cr_op_arrow_35013(&raw mut maybe_result))
            .uninitialized_chunk
            .size();
        let area_start = start.wrapping_add(object_start_offset);
        let area_end = start.wrapping_add(size);
        let mut reservation = VirtualMemory::new(Self::data_page_allocator(this), start, size);
        let _reservation = rt::guard(&raw mut reservation);
        if ShouldZapGarbage() {
            ZapBlock(start, size, kZapValue);
        }
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*this).size_.base, size);
        Self::UpdateAllocatedSpaceLimits(this, start, start.wrapping_add(size), NOT_EXECUTABLE);
        {
            rt::temp!(t_1, MemoryAllocator_MemoryChunkAllocationResult);
            let v_2 = t_1.p();
            (*v_2).chunk = (*__Cr_optional_15d95::<PooledPage_Result_>::__Cr_op_arrow_35013(&raw mut maybe_result))
                .uninitialized_chunk
                .begin() as *mut rt::c_void;
            (*v_2).optional_metadata =
                (*__Cr_optional_15d95::<PooledPage_Result_>::__Cr_op_arrow_35013(&raw mut maybe_result))
                    .uninitialized_metadata;
            (*v_2).size = size;
            (*v_2).area_start = area_start;
            (*v_2).area_end = area_end;
            VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*v_2).reservation, &raw mut reservation);
            __Cr_optional_695cf::<
                MemoryAllocator_MemoryChunkAllocationResult,
                __optional_move_base_MemoryChunkAllocationResult_0,
            >::ctor_MemoryChunkAllocationResult_0(ret, t_1.live());
        }
    }

    /// Initialize page sizes field in V8::Initialize.
    pub unsafe fn InitializeOncePerProcess() {
        *MemoryAllocator_commit_page_size_.p() = if (*v8_flags.p()).v8_os_page_size.to_i32() > 0 {
            (*v8_flags.p()).v8_os_page_size.to_i32().wrapping_mul(KB) as usize
        } else {
            CommitPageSize()
        };
        rt::check!(
            IsPowerOfTwo_usize(*MemoryAllocator_commit_page_size_.p()),
            V8_Fatal,
            c"base::bits::IsPowerOfTwo(commit_page_size_)"
        );
        *MemoryAllocator_commit_page_size_bits_.p() =
            WhichPowerOfTwo_usize(*MemoryAllocator_commit_page_size_.p()) as usize;
    }

    /// Sets memory permissions on executable memory chunks. This entails page
    /// header (RW), guard pages (no access) and the object area (code modification
    /// permissions).
    pub unsafe fn SetPermissionsOnExecutableMemoryChunk(
        this: *mut Self,
        vm: *mut VirtualMemory,
        start: usize,
        chunk_size: usize,
    ) -> bool {
        // All addresses and sizes must be aligned to the commit page size.
        if Isolate::RequiresCodeRange((*this).isolate_) {
            // The pages of the code range are already mapped RWX, we just need to
            // recommit them.
            VirtualMemory::RecommitPages(vm, start, chunk_size, PageAllocator::kReadWriteExecute)
        } else {
            VirtualMemory::SetPermissions(vm, start, chunk_size, MutablePage::GetCodeModificationPermission())
        }
    }

    pub unsafe fn LookupChunkContainingAddress(this: *const Self, addr: usize) -> *const MemoryChunk {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).chunks_mutex_));
        Self::LookupChunkContainingAddressInSafepoint(this, addr)
    }

    pub unsafe fn LookupChunkContainingAddressInSafepoint(this: *const Self, addr: usize) -> *const MemoryChunk {
        // All threads should be either parked or in a safepoint whenever this method
        // is called, thus pages cannot be allocated or freed at the same time and a
        // mutex is not required here.
        // As the address may not correspond to a valid heap object, the chunk we
        // obtain below is not necessarily a valid chunk.
        let chunk = MemoryChunk::FromAddress(addr);
        // Check if it corresponds to a known normal or large page.
        let normal_page_it = unordered_set_c981::find_MemoryChunk_ptr_ref(
            &raw const (*this).normal_pages_,
            &raw const chunk as *const *const MemoryChunk,
        );
        if __Cr_op_ne_T_T_abc4b::<*const MemoryChunk, *const MemoryChunk>(
            normal_page_it,
            unordered_set_c981::__Cr_end_const_f7e45(&raw const (*this).normal_pages_),
        ) {
            // This code can run from the shared heap isolate and the slot may point
            // into a client heap isolate, so ignore the isolate check.
            if BasePage::Contains(MemoryChunk::MetadataNoIsolateCheck(chunk), addr) {
                return chunk;
            }
        } else {
            let large_page_it = set_const_MemoryChunk_ptr::upper_bound_MemoryChunk_ptr_ref(
                &raw const (*this).large_pages_,
                &raw const chunk as *const *const MemoryChunk,
            );
            if __Cr_op_ne_T_T_76893::<*const MemoryChunk, __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>>(
                large_page_it,
                set_const_MemoryChunk_ptr::__Cr_begin_const_c3da7::<
                    __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>,
                >(&raw const (*this).large_pages_),
            ) {
                // The chunk could be inside a large page.
                let large_page_chunk =
                    *__tree_const_iterator_5034::__Cr_op_deref_const_5e1ef(&__Cr_next_T_isize_28_3408b::<
                        *const MemoryChunk,
                        __Cr___tree_node_c55ed<*const MemoryChunk, *const MemoryChunk>,
                    >(large_page_it, -1));
                // This code can run from the shared heap isolate and the slot may point
                // into a client heap isolate, so ignore the isolate check.
                if BasePage::Contains(MemoryChunk::MetadataNoIsolateCheck_const(large_page_chunk), addr) {
                    return large_page_chunk;
                }
            }
        }
        // Not found in any page.
        std::ptr::null::<MemoryChunk>()
    }

    /// Insert and remove normal and large pages that are owned by this allocator.
    pub unsafe fn RecordMemoryChunkCreated(this: *mut Self, metadata: *const BasePage) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).chunks_mutex_));
        if BasePage::is_large(metadata) {
            set_const_MemoryChunk_ptr::insert_MemoryChunk_ptr_ref(
                &raw mut (*this).large_pages_,
                &mut BasePage::Chunk_const(metadata),
            );
        } else {
            unordered_set_c981::insert_MemoryChunk_ptr_ref(
                &raw mut (*this).normal_pages_,
                &mut BasePage::Chunk_const(metadata),
            );
        }
    }

    pub unsafe fn RecordMemoryChunkDestroyed(this: *mut Self, metadata: *const BasePage) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).chunks_mutex_));
        if BasePage::is_large(metadata) {
            set_const_MemoryChunk_ptr::__Cr_erase_T_49d91(
                &raw mut (*this).large_pages_,
                &BasePage::Chunk_const(metadata),
            );
        } else {
            unordered_set_c981::erase_MemoryChunk_ptr_ref(
                &raw mut (*this).normal_pages_,
                &BasePage::Chunk_const(metadata),
            );
        }
    }

    pub unsafe fn DeleteMemoryChunk(metadata: *mut MutablePage) {
        // The Metadata contains a VirtualMemory reservation and the destructor will
        // release the MemoryChunk.
        if BasePage::is_large(metadata as *const BasePage) {
            LargePage::dtor(metadata as *mut LargePage);
        } else {
            NormalPage::dtor(metadata as *mut NormalPage);
        }
        rt::free(metadata as *mut rt::c_void);
    }

    pub unsafe fn UpdateAllocatedSpaceLimits(this: *mut Self, low: usize, high: usize, executable: Executability) {
        // The use of atomic primitives does not guarantee correctness (wrt.
        // desired semantics) by default. The loop here ensures that we update the
        // values only if they did not change in between.
        let mut ptr: usize = 0;
        match executable {
            NOT_EXECUTABLE => {
                ptr = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).lowest_not_executable_ever_allocated_.base.base,
                    memory_order_relaxed,
                );
                while low < ptr
                    && !__atomic_base_usize_0::compare_exchange_weak(
                        &raw mut (*this).lowest_not_executable_ever_allocated_.base.base,
                        &raw mut ptr,
                        low,
                        memory_order_acq_rel,
                    )
                {}
                ptr = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).highest_not_executable_ever_allocated_.base.base,
                    memory_order_relaxed,
                );
                while high > ptr
                    && !__atomic_base_usize_0::compare_exchange_weak(
                        &raw mut (*this).highest_not_executable_ever_allocated_.base.base,
                        &raw mut ptr,
                        high,
                        memory_order_acq_rel,
                    )
                {}
            }
            EXECUTABLE => {
                ptr = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).lowest_executable_ever_allocated_.base.base,
                    memory_order_relaxed,
                );
                while low < ptr
                    && !__atomic_base_usize_0::compare_exchange_weak(
                        &raw mut (*this).lowest_executable_ever_allocated_.base.base,
                        &raw mut ptr,
                        low,
                        memory_order_acq_rel,
                    )
                {}
                ptr = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).highest_executable_ever_allocated_.base.base,
                    memory_order_relaxed,
                );
                while high > ptr
                    && !__atomic_base_usize_0::compare_exchange_weak(
                        &raw mut (*this).highest_executable_ever_allocated_.base.base,
                        &raw mut ptr,
                        high,
                        memory_order_acq_rel,
                    )
                {}
            }
            _ => {}
        }
    }
}

/// `MemoryAllocator` provides infrastructure to allocate and release pages of
/// different kinds. It sits between higher level V8 spaces and
/// the OS or a memory pool.  It is designed to be Isolate-local which means that
/// pages never get reused across Isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocator {
    pub isolate_: *mut Isolate,
    /// Page allocator used for allocating data pages. Depending on the
    /// configuration it may be a page allocator instance provided by v8::Platform
    /// or a BoundedPageAllocator (when pointer compression is enabled).
    pub data_page_allocator_: *mut PageAllocator,
    /// Allocator for read-only pages.
    pub read_only_page_allocator_: *mut PageAllocator,
    /// Page allocator used for allocating code pages. Depending on the
    /// configuration it may be a page allocator instance provided by v8::Platform
    /// or a BoundedPageAllocator from Heap::code_range_ (when pointer compression
    /// is enabled or on those 64-bit architectures where pc-relative 32-bit
    /// displacement can be used for call and jump instructions).
    pub code_page_allocator_: *mut PageAllocator,
    /// Page allocator used for allocating trusted pages. When the sandbox is
    /// enabled, trusted pages are allocated outside of the sandbox so that their
    /// content cannot be corrupted by an attacker. When the sandbox is disabled,
    /// this is the same as data_page_allocator_.
    pub trusted_page_allocator_: *mut PageAllocator,
    /// Maximum space size in bytes.
    pub capacity_: usize,
    /// Allocated space size in bytes.
    pub size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Allocated executable space size in bytes.
    pub size_executable_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// We keep the lowest and highest addresses allocated as a quick way
    /// of determining that pointers are outside the heap. The estimate is
    /// conservative, i.e. not all addresses in 'allocated' space are allocated
    /// to our heap. The range is [lowest, highest[, inclusive on the low end
    /// and exclusive on the high end. Addresses are distinguished between
    /// executable and not-executable, as they may generally be placed in distinct
    /// areas of the heap.
    pub lowest_not_executable_ever_allocated_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub highest_not_executable_ever_allocated_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub lowest_executable_ever_allocated_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub highest_executable_ever_allocated_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub reserved_chunk_at_virtual_memory_limit_:
        __Cr_optional_695cf<VirtualMemory, __optional_move_base_VirtualMemory_0>,
    pub pool_: *mut MemoryPool,
    /// Allocated normal and large pages are stored here, to be used during
    /// conservative stack scanning.
    pub normal_pages_: unordered_set_c981,
    pub large_pages_: set_const_MemoryChunk_ptr,
    pub chunks_mutex_: Mutex,
    /// Delayed pages that can be returned with `ReleaseDelayedPages()`. Until
    /// returned they are kept locally to this allocator essentially making them
    /// private to this Isolate. This is useful for callers that want to eventually
    /// free memory but want to keep the memory Isolate-local until it is returned.
    ///
    /// Set of regular pages that are delayed then pool. Delayed pages can be
    /// immediately reused for allocations.
    pub delayed_then_pooled_pages_: __Cr_vector_NormalPage_ptr_f8e8a,
    /// Set of large delayed then pooled pages. Delayed pages cannot be reused (not
    /// implemented).
    pub delayed_then_pooled_large_pages_: vector_LargePage_ptr,
    /// Set of delayed then released pages. No reuse is possible here.
    pub delayed_then_released_pages_: vector_MutablePage_ptr,
}

impl MemoryAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_MutablePage_ptr::__Cr_dtor_6810b(&raw mut (*this).delayed_then_released_pages_);
        vector_LargePage_ptr::__Cr_dtor_6810b(&raw mut (*this).delayed_then_pooled_large_pages_);
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_dtor_6810b(&raw mut (*this).delayed_then_pooled_pages_);
        Mutex::dtor(&raw mut (*this).chunks_mutex_);
        set_const_MemoryChunk_ptr::__Cr_dtor_573f9(&raw mut (*this).large_pages_);
        unordered_set_c981::__Cr_dtor_eee2f(&raw mut (*this).normal_pages_);
        __Cr_optional_695cf::<VirtualMemory, __optional_move_base_VirtualMemory_0>::__Cr_dtor_6a243(
            &raw mut (*this).reserved_chunk_at_virtual_memory_limit_,
        );
    }
}

pub type MemoryAllocator_AllocationMode = i32;
pub mod memory_allocator_allocation_mode {
    /// Regular allocation path. Does not use pooled or delayed pages.
    pub const kRegular: i32 = 0;
    /// Tries allocating a page from delayed and pooled pages before allocating a
    /// new page.
    pub const kTryDelayedAndPooled: i32 = 1;
}

pub type MemoryAllocator_FreeMode = i32;
pub mod memory_allocator_free_mode {
    /// Frees page immediately on the main thread.
    pub const kImmediately: i32 = 0;
    /// Allows the page to be pooled. Pooling may fail for various reasons. E.g.,
    /// the page pool may be disabled or some pooling quotas may be reached.
    pub const kPool: i32 = 1;
    /// Requires that freeing the page is delayed until `ReleaseDelayedPages()`
    /// is called. Such pages can be reused for allocation but since they are not
    /// shared globally the caller is guaranteed that the pages stays around
    /// temporarily. This is necessary for e.g. pointers updating that needs
    /// freed pages to still stay around.
    pub const kDelayThenRelease: i32 = 2;
    /// Same as `kDelayThenRelease` with the difference that pages are pooled
    /// instead of released after delaying.
    pub const kDelayThenPool: i32 = 3;
}

impl MemoryAllocator {
    #[inline(always)]
    pub unsafe fn GetCommitPageSize() -> isize { *MemoryAllocator_commit_page_size_.p() as isize }

    #[inline(always)]
    pub unsafe fn GetCommitPageSizeBits() -> isize { *MemoryAllocator_commit_page_size_bits_.p() as isize }

    /// Returns allocated spaces in bytes.
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).size_.base.base)
    }

    /// Returns allocated executable spaces in bytes.
    #[inline]
    pub unsafe fn SizeExecutable(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).size_executable_.base.base)
    }

    /// Returns the maximum available bytes of heaps.
    #[inline]
    pub unsafe fn Available(this: *const Self) -> usize {
        let size = Self::Size(this);
        if (*this).capacity_ < size { 0 } else { (*this).capacity_.wrapping_sub(size) }
    }

    /// Returns an indication of whether a pointer is in a space that has
    /// been allocated by this MemoryAllocator. It is conservative, allowing
    /// false negatives (i.e., if a pointer is outside the allocated space, it may
    /// return false) but not false positives (i.e., if a pointer is inside the
    /// allocated space, it will definitely return false).
    #[inline(always)]
    pub unsafe fn IsOutsideAllocatedSpace(this: *const Self, address: usize) -> bool {
        Self::IsOutsideAllocatedSpace_Executability(this, address, NOT_EXECUTABLE)
            && Self::IsOutsideAllocatedSpace_Executability(this, address, EXECUTABLE)
    }

    #[inline(always)]
    pub unsafe fn IsOutsideAllocatedSpace_Executability(
        this: *const Self,
        address: usize,
        executable: Executability,
    ) -> bool {
        match executable {
            NOT_EXECUTABLE => {
                return address
                    < __atomic_base_usize_0::to_usize(
                        &raw const (*this).lowest_not_executable_ever_allocated_.base.base,
                    )
                    || address
                        >= __atomic_base_usize_0::to_usize(
                            &raw const (*this).highest_not_executable_ever_allocated_.base.base,
                        );
            }
            EXECUTABLE => {
                return address
                    < __atomic_base_usize_0::to_usize(&raw const (*this).lowest_executable_ever_allocated_.base.base)
                    || address
                        >= __atomic_base_usize_0::to_usize(
                            &raw const (*this).highest_executable_ever_allocated_.base.base,
                        );
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Page allocator instance for allocating non-executable pages.
    /// Guaranteed to be a valid pointer.
    #[inline]
    pub unsafe fn data_page_allocator(this: *const Self) -> *mut PageAllocator { (*this).data_page_allocator_ }

    /// Page allocator instance for allocating executable pages.
    /// Guaranteed to be a valid pointer.
    #[inline]
    pub unsafe fn code_page_allocator(this: *const Self) -> *mut PageAllocator { (*this).code_page_allocator_ }

    /// Returns page allocator suitable for allocating pages for the given space.
    #[inline]
    pub unsafe fn page_allocator(this: *const Self, space: AllocationSpace) -> *mut PageAllocator {
        match space {
            RO_SPACE => return (*this).read_only_page_allocator_,
            CODE_SPACE | CODE_LO_SPACE => return (*this).code_page_allocator_,
            TRUSTED_SPACE | SHARED_TRUSTED_SPACE | TRUSTED_LO_SPACE | SHARED_TRUSTED_LO_SPACE => {
                return (*this).trusted_page_allocator_;
            }
            NEW_SPACE | NEW_LO_SPACE | OLD_SPACE | LO_SPACE | SHARED_SPACE | SHARED_LO_SPACE => {
                return (*this).data_page_allocator_;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// Used to store all data about MemoryChunk allocation, e.g. in
/// AllocateUninitializedChunk.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryAllocator_MemoryChunkAllocationResult {
    pub chunk: *mut rt::c_void,
    /// If we reuse a pooled chunk return the metadata allocation here to be
    /// reused.
    pub optional_metadata: *mut rt::c_void,
    pub size: usize,
    pub area_start: usize,
    pub area_end: usize,
    pub reservation: VirtualMemory,
}

impl rt::Destroy for MemoryAllocator_MemoryChunkAllocationResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryAllocator_MemoryChunkAllocationResult) {
        MemoryAllocator_MemoryChunkAllocationResult::dtor(this)
    }
}

impl MemoryAllocator_MemoryChunkAllocationResult {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).chunk = (*p1).chunk;
        (*this).optional_metadata = (*p1).optional_metadata;
        (*this).size = (*p1).size;
        (*this).area_start = (*p1).area_start;
        (*this).area_end = (*p1).area_end;
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).reservation, &raw mut (*p1).reservation);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).chunk = (*p1).chunk;
        (*this).optional_metadata = (*p1).optional_metadata;
        (*this).size = (*p1).size;
        (*this).area_start = (*p1).area_start;
        (*this).area_end = (*p1).area_end;
        VirtualMemory::op_assign(&raw mut (*this).reservation, &raw mut (*p1).reservation);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VirtualMemory::dtor(&raw mut (*this).reservation); }
}

impl MemoryAllocator {
    #[inline]
    pub unsafe fn memory_pool(this: *mut Self) -> *mut MemoryPool { (*this).pool_ }

    /// Internal allocation method for all pages/memory chunks. Returns data about
    /// the uninitialized memory region.
    #[inline]
    pub unsafe fn AllocateUninitializedChunk(
        ret: *mut __Cr_optional_695cf<
            MemoryAllocator_MemoryChunkAllocationResult,
            __optional_move_base_MemoryChunkAllocationResult_0,
        >,
        this: *mut Self,
        space: *mut BaseSpace,
        area_size: usize,
        executable: Executability,
        page_size: PageSize,
        hint: AllocationHint,
    ) {
        Self::AllocateUninitializedChunkAt(ret, this, space, area_size, executable, kNullAddress, page_size, hint);
    }
}
