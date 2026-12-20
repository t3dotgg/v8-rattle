// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-spaces.cc, src/heap/read-only-spaces.h

use crate::include::v8_internal::{ExternalPointerTag, KB, kNullAddress};
use crate::include::v8_platform::{PageAllocator, PageAllocator_Permission, PageAllocator_vtable};
use crate::lib::__atomic::atomic::{__atomic_base_isize_0, atomic_isize};
use crate::src::base::build_config::kRegularPageSize;
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::{RoundDown_usize, RoundUp_usize};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_usize;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::common::globals::{AllocationAlignment, NOT_EXECUTABLE, RO_SPACE, kTaggedAligned};
use crate::src::copies::base::flags::Flags_Flag_usize;
use crate::src::copies::base::logging::{CmpEQImpl_usize_i32, CmpLEImpl_usize_i32};
use crate::src::copies::base::macros::IsAligned_usize_i32;
use crate::src::copies::lib::__atomic::atomic::atomic_BaseSpace_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_ReadOnlyPage_ptr_ptr, __wrap_iter_const_ReadOnlyPage_ptr_ptr,
    op_eq___wrap_iter_ReadOnlyPage_ptr_ptr_ref, op_eq___wrap_iter_const_ReadOnlyPage_ptr_ptr_ref,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_24be, unique_ptr_ReadOnlyHeap, unique_ptr_SharedReadOnlySpace,
};
use crate::src::copies::lib::__optional::optional::optional_AllocationType;
use crate::src::copies::lib::__vector::vector::{
    vector_ExternalPointerRegistryEntry, vector_ReadOnlyPage_ptr, vector_TrustedPointerRegistryEntry,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::allocation_result::AllocationResult;
use crate::src::heap::allocation_stats::AllocationStats;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::{BaseSpace, BaseSpace_TYPE_INFO};
use crate::src::heap::heap::Heap;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::heap_object::{HeapObject, IsFreeSpaceOrFiller};
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::utils::allocation::{Malloced, SetPermissions, VirtualMemory};
use crate::src::utils::utils::PrintIsolate;

impl ReadOnlyArtifacts {
    pub unsafe fn dtor(this: *mut Self) {
        // SharedReadOnlySpace is aware that it doesn't actually own the pages.
        let this_1 = (*this).shared_read_only_space_.op_arrow();
        SharedReadOnlySpace::TearDown(this_1, std::ptr::null_mut::<MemoryAllocator>());
        for metadata in rt::values(
            vector_ReadOnlyPage_ptr::begin(&raw mut (*this).pages_).__i_,
            vector_ReadOnlyPage_ptr::end(&raw mut (*this).pages_).__i_,
        ) {
            let chunk_address = BasePage::ChunkAddress(metadata as *const BasePage) as *mut rt::c_void;
            let size = RoundUp_usize(
                BasePage::size(metadata as *const BasePage),
                ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).AllocatePageSize)(
                    (*this).page_allocator_,
                ) as isize,
            );
            rt::check!(
                ((**((*this).page_allocator_ as *const *const PageAllocator_vtable)).FreePages)(
                    (*this).page_allocator_,
                    chunk_address,
                    size
                ),
                V8_Fatal,
                c"page_allocator_->FreePages(chunk_address, size)"
            );
            if !metadata.is_null() {
                ReadOnlyPage::dtor(metadata);
                rt::operator_delete(metadata as *mut rt::c_void);
            }
        }
        vector_TrustedPointerRegistryEntry::dtor(&raw mut (*this).trusted_pointer_registry_);
        vector_ExternalPointerRegistryEntry::dtor(&raw mut (*this).external_pointer_registry_);
        unique_ptr_ReadOnlyHeap::dtor(&raw mut (*this).read_only_heap_);
        unique_ptr_SharedReadOnlySpace::dtor(&raw mut (*this).shared_read_only_space_);
        vector_ReadOnlyPage_ptr::dtor(&raw mut (*this).pages_);
    }

    pub unsafe fn Initialize(
        this: *mut Self,
        isolate: *mut Isolate,
        pages: *mut vector_ReadOnlyPage_ptr,
        stats: *const AllocationStats,
    ) {
        (*this).page_allocator_ = IsolateGroup::read_only_page_allocator(Isolate::isolate_group(isolate));
        vector_ReadOnlyPage_ptr::__Cr_op_assign_vector_ReadOnlyPage_ptr_ref_b41ac(&raw mut (*this).pages_, pages);
        AllocationStats::op_assign(&raw mut (*this).stats_, stats);
        unique_ptr_SharedReadOnlySpace::op_assign(
            &raw mut (*this).shared_read_only_space_,
            &mut rt::scoped(make_unique_24be(Isolate::heap(isolate), this)).0,
        );
    }

    pub unsafe fn ReinstallReadOnlySpace(this: *mut Self, isolate: *mut Isolate) {
        Heap::ReplaceReadOnlySpace(Isolate::heap(isolate), Self::shared_read_only_space(this));
    }

    pub unsafe fn VerifyHeapAndSpaceRelationships(this: *mut Self, isolate: *mut Isolate) {}

    pub unsafe fn set_read_only_heap(this: *mut Self, mut read_only_heap: unique_ptr_ReadOnlyHeap) {
        let _read_only_heap = rt::guard(&raw mut read_only_heap);
        unique_ptr_ReadOnlyHeap::op_assign(&raw mut (*this).read_only_heap_, &raw mut read_only_heap);
    }

    pub unsafe fn InitializeChecksum(this: *mut Self, read_only_snapshot_data: *mut SnapshotData) {}

    pub unsafe fn VerifyChecksum(
        this: *mut Self,
        read_only_snapshot_data: *mut SnapshotData,
        read_only_heap_created: bool,
    ) {
    }
}

impl ReadOnlySpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        *(this as *mut BaseSpace) = BaseSpace::new(heap, RO_SPACE);
        (*this).base.vptr = &raw const ReadOnlySpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).is_marked_read_only_ = false;
        AllocationStats::ctor(&raw mut (*this).accounting_stats_);
        (*this).pages_ = vector_ReadOnlyPage_ptr::new();
        (*this).top_ = kNullAddress;
        (*this).limit_ = kNullAddress;
    }

    // Needs to be defined in the cc file to force the vtable to be emitted in
    // component builds.
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ReadOnlySpace_VTABLE.0.0.slots as *const rt::Table;
        vector_ReadOnlyPage_ptr::dtor(&raw mut (*this).pages_);
        BaseSpace::dtor(this as *mut BaseSpace);
    }
}

impl SharedReadOnlySpace {
    pub unsafe fn TearDown(this: *mut Self, memory_allocator: *mut MemoryAllocator) {
        // SharedReadOnlySpaces do not tear down their own pages since they are either
        // freed down by the ReadOnlyArtifacts that contains them.
        vector_ReadOnlyPage_ptr::clear(&raw mut (*this).base.pages_);
        AllocationStats::Clear(&raw mut (*this).base.accounting_stats_);
    }
}

impl ReadOnlySpace {
    pub unsafe fn TearDown(this: *mut Self, memory_allocator: *mut MemoryAllocator) {
        for chunk in rt::values(
            vector_ReadOnlyPage_ptr::begin(&raw mut (*this).pages_).__i_,
            vector_ReadOnlyPage_ptr::end(&raw mut (*this).pages_).__i_,
        ) {
            MemoryAllocator::FreeReadOnlyPage(memory_allocator, chunk);
        }
        vector_ReadOnlyPage_ptr::clear(&raw mut (*this).pages_);
        AllocationStats::Clear(&raw mut (*this).accounting_stats_);
    }

    pub unsafe fn DetachPagesAndAddToArtifacts(this: *mut Self, artifacts: *mut ReadOnlyArtifacts) {
        let heap = BaseSpace::heap(this as *const BaseSpace);
        // ReadOnlySpace pages are directly shared between all heaps in
        // the isolate group and so must be unregistered from
        // their originating allocator.
        Self::Seal(this, read_only_space_seal_mode::kDetachFromHeapAndUnregisterMemory);
        ReadOnlyArtifacts::Initialize(
            artifacts,
            Heap::isolate(heap),
            &raw mut (*this).pages_,
            &raw const (*this).accounting_stats_,
        );
    }
}

impl ReadOnlyPage {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
    ) {
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), reservation);
            BasePage::ctor(
                this as *mut BasePage,
                heap,
                space,
                chunk_size,
                area_start,
                area_end,
                t_1.live(),
                NOT_EXECUTABLE,
            );
        }
        (*this).base.allocated_bytes_ = 0;
        BasePage::set_never_evacuate(this as *mut BasePage);
        BasePage::set_is_read_only_page(this as *mut BasePage);
    }

    pub unsafe fn InitialFlags(this: *const Self) -> Flags_Flag_usize {
        let flags = Flags_Flag_usize::new_Flag(MemoryChunk::NO_FLAGS);
        flags
    }

    pub unsafe fn MakeHeaderRelocatableAndMarkAsSealed(this: *mut Self) {
        (*this).base.heap_ = std::ptr::null_mut::<Heap>();
        atomic_BaseSpace_ptr::op_assign(&raw mut (*this).base.owner_, std::ptr::null_mut::<BaseSpace>());
        VirtualMemory::Reset(&raw mut (*this).base.reservation_);
        BasePage::set_is_sealed_ro_space(this as *mut BasePage);
    }
}

impl ReadOnlySpace {
    pub unsafe fn SetPermissionsForPages(
        this: *mut Self,
        memory_allocator: *mut MemoryAllocator,
        access: PageAllocator_Permission,
    ) {
        let mut begin_1 = vector_ReadOnlyPage_ptr::begin(&raw mut (*this).pages_);
        let end_1 = vector_ReadOnlyPage_ptr::end(&raw mut (*this).pages_);
        while !op_eq___wrap_iter_ReadOnlyPage_ptr_ptr_ref(begin_1, end_1) {
            let chunk = *begin_1.op_deref() as *mut BasePage;
            // Read only pages don't have valid reservation object so we get proper
            // page allocator manually.
            let page_allocator = MemoryAllocator::page_allocator(memory_allocator, RO_SPACE);
            rt::check!(
                SetPermissions(page_allocator, BasePage::ChunkAddress(chunk), BasePage::size(chunk), access),
                V8_Fatal,
                c"SetPermissions(page_allocator, chunk->ChunkAddress(), chunk->size(), access)"
            );
            __wrap_iter_ReadOnlyPage_ptr_ptr::op_inc(&raw mut begin_1);
        }
    }

    // After we have booted, we have created a map which represents free space
    // on the heap.  If there was already a free list then the elements on it
    // were created with the wrong FreeSpaceMap (normally nullptr), so we need to
    // fix them.
    pub unsafe fn RepairFreeSpacesBeforeSerialization(this: *mut Self) {
        BasePage::UpdateHighWaterMark((*this).top_);
        // Each page may have a small free space that is not tracked by a free list.
        // Those free spaces still contain null as their map pointer.
        // Overwrite them with new fillers.
        let mut begin_1 = vector_ReadOnlyPage_ptr::begin(&raw mut (*this).pages_);
        let end_1 = vector_ReadOnlyPage_ptr::end(&raw mut (*this).pages_);
        while !op_eq___wrap_iter_ReadOnlyPage_ptr_ptr_ref(begin_1, end_1) {
            let chunk = *begin_1.op_deref() as *mut BasePage;
            let start = BasePage::HighWaterMark(chunk);
            let end = BasePage::area_end(chunk);
            // Put a filler object in the gap between the end of the allocated objects
            // and the end of the allocatable area.
            if start < end {
                Heap::CreateFillerObjectAt(
                    BaseSpace::heap(this as *const BaseSpace),
                    start,
                    end.wrapping_sub(start) as i32,
                    ClearFreedMemoryMode::new(false),
                    optional_AllocationType::new(),
                );
            }
            __wrap_iter_ReadOnlyPage_ptr_ptr::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn Seal(this: *mut Self, ro_mode: ReadOnlySpace_SealMode) {
        Self::FreeLinearAllocationArea(this);
        (*this).is_marked_read_only_ = true;
        let memory_allocator = Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace));
        if ro_mode != read_only_space_seal_mode::kDoNotDetachFromHeap {
            (*this).base.heap_ = std::ptr::null_mut::<Heap>();
            for ro_page in rt::values(
                vector_ReadOnlyPage_ptr::begin(&raw mut (*this).pages_).__i_,
                vector_ReadOnlyPage_ptr::end(&raw mut (*this).pages_).__i_,
            ) {
                if ro_mode == read_only_space_seal_mode::kDetachFromHeapAndUnregisterMemory {
                    MemoryAllocator::UnregisterReadOnlyPage(memory_allocator, ro_page);
                }
                ReadOnlyPage::MakeHeaderRelocatableAndMarkAsSealed(ro_page);
            }
        }
        Self::SetPermissionsForPages(this, memory_allocator, PageAllocator::kRead);
    }

    pub unsafe fn ContainsSlow(this: *const Self, addr: usize) -> bool {
        let chunk = MemoryChunk::FromAddress(addr);
        let mut begin_1 = vector_ReadOnlyPage_ptr::begin_const(&raw const (*this).pages_);
        let end_1 = vector_ReadOnlyPage_ptr::end_const(&raw const (*this).pages_);
        while !op_eq___wrap_iter_const_ReadOnlyPage_ptr_ptr_ref(begin_1, end_1) {
            let metadata = *begin_1.op_deref() as *mut BasePage;
            if BasePage::Chunk(metadata) == chunk {
                return BasePage::Contains(metadata, addr);
            }
            __wrap_iter_const_ReadOnlyPage_ptr_ptr::op_inc(&raw mut begin_1);
        }
        false
    }

    pub unsafe fn CommittedPhysicalMemory(this: *const Self) -> usize {
        if !OS::HasLazyCommits() {
            return BaseSpace::CommittedMemory(this as *const BaseSpace);
        }
        BasePage::UpdateHighWaterMark((*this).top_);
        let mut size: usize = 0;
        for chunk in rt::values(
            vector_ReadOnlyPage_ptr::begin_const(&raw const (*this).pages_).__i_,
            vector_ReadOnlyPage_ptr::end_const(&raw const (*this).pages_).__i_,
        ) {
            size = size.wrapping_add(BasePage::size(chunk as *const BasePage));
        }
        size
    }

    pub unsafe fn FreeLinearAllocationArea(this: *mut Self) {
        // Mark the old linear allocation area with a free space map so it can be
        // skipped when scanning the heap.
        if (*this).top_ == kNullAddress {
            return;
        }
        Heap::CreateFillerObjectAt(
            BaseSpace::heap(this as *const BaseSpace),
            (*this).top_,
            (*this).limit_.wrapping_sub((*this).top_) as i32,
            ClearFreedMemoryMode::new(false),
            optional_AllocationType::new(),
        );
        BasePage::UpdateHighWaterMark((*this).top_);
        (*this).top_ = kNullAddress;
        (*this).limit_ = kNullAddress;
    }

    pub unsafe fn EnsurePage(this: *mut Self) {
        if vector_ReadOnlyPage_ptr::empty(&raw const (*this).pages_) {
            Self::EnsureSpaceForAllocation(this, 1);
        }
        rt::check!(!vector_ReadOnlyPage_ptr::empty(&raw const (*this).pages_), V8_Fatal, c"!pages_.empty()");
        rt::check!(
            Isolate::cage_base(Heap::isolate((*this).base.heap_))
                == BasePage::ChunkAddress(*vector_ReadOnlyPage_ptr::back(&raw mut (*this).pages_) as *const BasePage),
            V8_Fatal,
            c"V8_STATIC_ROOTS_BOOL implies heap_->isolate()->cage_base() == pages_.back()->ChunkAddress()"
        );
    }

    pub unsafe fn EnsureSpaceForAllocation(this: *mut Self, size_in_bytes: i32) {
        if (*this).top_.wrapping_add(size_in_bytes as usize) <= (*this).limit_ {
            return;
        }
        Self::FreeLinearAllocationArea(this);
        let metadata = MemoryAllocator::AllocateReadOnlyPage(
            Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)),
            this,
            kNullAddress,
        );
        rt::check!(!metadata.is_null(), V8_Fatal, c"(metadata) != nullptr");
        AllocationStats::IncreaseCapacity(
            &raw mut (*this).accounting_stats_,
            BasePage::area_size(metadata as *const BasePage),
        );
        BaseSpace::AccountCommitted(this as *mut BaseSpace, BasePage::size(metadata as *const BasePage));
        vector_ReadOnlyPage_ptr::push_back(&raw mut (*this).pages_, &raw const metadata);
        Heap::CreateFillerObjectAt(
            BaseSpace::heap(this as *const BaseSpace),
            BasePage::area_start(metadata as *const BasePage),
            BasePage::area_size(metadata as *const BasePage) as i32,
            ClearFreedMemoryMode::new(false),
            optional_AllocationType::new(),
        );
        (*this).top_ = BasePage::area_start(metadata as *const BasePage);
        (*this).limit_ = BasePage::area_end(metadata as *const BasePage);
    }

    pub unsafe fn AllocateRawUnmappableAllocation(
        this: *mut Self,
        mapped_prefix_in_bytes: i32,
        unmapped_payload_in_bytes: i32,
    ) -> AllocationResult {
        let kLargestPossibleOSPageSize = (64 * KB) as usize;
        let _cmp = CmpEQImpl_usize_i32(unmapped_payload_in_bytes as usize % kLargestPossibleOSPageSize, 0);
        rt::check!(_cmp, V8_Fatal, c"unmapped_payload_in_bytes % kLargestPossibleOSPageSize == 0");
        let _cmp = CmpLEImpl_usize_i32(
            kLargestPossibleOSPageSize.wrapping_add(unmapped_payload_in_bytes as usize),
            kRegularPageSize,
        );
        rt::check!(_cmp, V8_Fatal, c"kLargestPossibleOSPageSize + unmapped_payload_in_bytes <= kRegularPageSize");
        // Check if we can align the unmapped payload to kLargestPossibleOSPageSize
        // without falling off the end of the page.
        let mut rounded_top = RoundUp_usize(
            (*this).top_.wrapping_add(mapped_prefix_in_bytes as usize),
            kLargestPossibleOSPageSize as isize,
        );
        // If we cannot, then ensure space on a new page for the allocation.
        if rounded_top.wrapping_add(unmapped_payload_in_bytes as usize) > (*this).limit_ {
            Self::EnsureSpaceForAllocation(
                this,
                (kLargestPossibleOSPageSize as i32).wrapping_add(unmapped_payload_in_bytes),
            );
            rounded_top = RoundUp_usize(
                (*this).top_.wrapping_add(mapped_prefix_in_bytes as usize),
                kLargestPossibleOSPageSize as isize,
            );
        }
        // Now add padding up to the mapped prefix.
        let allocation_start: usize = rounded_top.wrapping_sub(mapped_prefix_in_bytes as usize);
        let filler_size = checked_cast_i32_CheckOnFailure_usize(allocation_start.wrapping_sub((*this).top_));
        let filler_address: usize = Self::AllocateRawUnaligned(this, filler_size).ToAddress();
        Heap::CreateFillerObjectAt(
            BaseSpace::heap(this as *const BaseSpace),
            filler_address,
            filler_size,
            ClearFreedMemoryMode::new(true),
            optional_AllocationType::new(),
        );
        let _cmp = CmpEQImpl_usize_usize(allocation_start, (*this).top_);
        rt::check!(_cmp, V8_Fatal, c"allocation_start == top_");
        let _cmp = CmpLEImpl_usize_usize(
            allocation_start
                .wrapping_add(mapped_prefix_in_bytes as usize)
                .wrapping_add(unmapped_payload_in_bytes as usize),
            (*this).limit_,
        );
        rt::check!(_cmp, V8_Fatal, c"allocation_start + mapped_prefix_in_bytes + unmapped_payload_in_bytes <= limit_");
        // Finally allocate and return the requested size.
        let result = Self::AllocateRawUnaligned(this, mapped_prefix_in_bytes.wrapping_add(unmapped_payload_in_bytes));
        let _cmp = CmpEQImpl_usize_i32(
            result.ToAddress().wrapping_add(mapped_prefix_in_bytes as usize) % kLargestPossibleOSPageSize,
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"(result.ToAddress() + mapped_prefix_in_bytes) % kLargestPossibleOSPageSize == 0");
        result
    }

    pub unsafe fn TryAllocateLinearlyAligned(
        this: *mut Self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> Tagged_HeapObject {
        size_in_bytes = size_in_bytes;
        let current_top = (*this).top_;
        let filler_size = MainAllocator::GetFillToAlign(current_top, alignment);
        let new_top: usize = current_top.wrapping_add(filler_size as usize).wrapping_add(size_in_bytes as usize);
        if new_top > (*this).limit_ {
            return Tagged_HeapObject::new();
        }
        // Allocation always occurs in the last chunk for RO_SPACE.
        let chunk = *vector_ReadOnlyPage_ptr::back(&raw mut (*this).pages_) as *mut BasePage;
        let allocated_size: i32 = filler_size.wrapping_add(size_in_bytes);
        AllocationStats::IncreaseAllocatedBytes(&raw mut (*this).accounting_stats_, allocated_size as usize, chunk);
        BasePage::IncreaseAllocatedBytes(chunk, allocated_size as usize);
        (*this).top_ = new_top;
        if filler_size > 0 {
            return Heap::PrecedeWithFiller(
                BaseSpace::heap(this as *const BaseSpace),
                HeapObject::FromAddress(current_top),
                filler_size,
            );
        }
        HeapObject::FromAddress(current_top)
    }

    pub unsafe fn AllocateRawAligned(
        this: *mut Self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        let mut allocation_size = size_in_bytes;
        let mut object = Self::TryAllocateLinearlyAligned(this, allocation_size, alignment);
        if object.is_null() {
            // We don't know exactly how much filler we need to align until space is
            // allocated, so assume the worst case.
            Self::EnsureSpaceForAllocation(
                this,
                allocation_size.wrapping_add(MainAllocator::GetMaximumFillToAlign(alignment)),
            );
            allocation_size = size_in_bytes;
            object = Self::TryAllocateLinearlyAligned(this, size_in_bytes, alignment);
            rt::check!(!object.is_null(), V8_Fatal, c"!object.is_null()");
        }
        AllocationResult::FromObject(object)
    }

    pub unsafe fn AllocateRawUnaligned(this: *mut Self, mut size_in_bytes: i32) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        Self::EnsureSpaceForAllocation(this, size_in_bytes);
        let current_top = (*this).top_;
        let new_top: usize = current_top.wrapping_add(size_in_bytes as usize);
        (*this).top_ = new_top;
        let object = HeapObject::FromAddress(current_top);
        // Allocation always occurs in the last chunk for RO_SPACE.
        let chunk = *vector_ReadOnlyPage_ptr::back(&raw mut (*this).pages_) as *mut BasePage;
        AllocationStats::IncreaseAllocatedBytes(&raw mut (*this).accounting_stats_, size_in_bytes as usize, chunk);
        BasePage::IncreaseAllocatedBytes(chunk, size_in_bytes as usize);
        AllocationResult::FromObject(object)
    }

    pub unsafe fn AllocateRaw(this: *mut Self, size_in_bytes: i32, alignment: AllocationAlignment) -> AllocationResult {
        if alignment != kTaggedAligned {
            Self::AllocateRawAligned(this, size_in_bytes, alignment)
        } else {
            Self::AllocateRawUnaligned(this, size_in_bytes)
        }
    }
}

impl ReadOnlyPage {
    pub unsafe fn ShrinkToHighWaterMark(this: *mut Self) -> usize {
        // Shrink pages to high water mark. The water mark points either to a filler
        // or the area_end.
        let filler = HeapObject::FromAddress(BasePage::HighWaterMark(this as *const BasePage));
        if filler.address() == BasePage::area_end(this as *const BasePage) {
            return 0;
        }
        rt::check!(IsFreeSpaceOrFiller(filler), V8_Fatal, c"IsFreeSpaceOrFiller(filler)");
        let unused = RoundDown_usize(
            BasePage::area_end(this as *const BasePage).wrapping_sub(filler.address()),
            MemoryAllocator::GetCommitPageSize(),
        );
        if unused > 0 {
            if (*v8_flags.p()).trace_gc_verbose.to_bool() {
                PrintIsolate(
                    Heap::isolate(BasePage::heap(this as *const BasePage)) as *mut rt::c_void,
                    c"Shrinking page %p: end %p -> %p\n".as_ptr(),
                    rt::va!(
                        this as *mut rt::c_void,
                        BasePage::area_end(this as *const BasePage) as *mut rt::c_void,
                        BasePage::area_end(this as *const BasePage).wrapping_sub(unused) as *mut rt::c_void
                    ),
                );
            }
            Heap::CreateFillerObjectAt(
                BasePage::heap(this as *const BasePage),
                filler.address(),
                BasePage::area_end(this as *const BasePage).wrapping_sub(filler.address()).wrapping_sub(unused) as i32,
                ClearFreedMemoryMode::new(false),
                optional_AllocationType::new(),
            );
            MemoryAllocator::PartialFreeMemory(
                Heap::memory_allocator(BasePage::heap(this as *const BasePage)),
                this as *mut BasePage,
                BasePage::ChunkAddress(this as *const BasePage)
                    .wrapping_add(BasePage::size(this as *const BasePage))
                    .wrapping_sub(unused),
                unused,
                BasePage::area_end(this as *const BasePage).wrapping_sub(unused),
            );
            if filler.address() != BasePage::area_end(this as *const BasePage) {
                rt::check!(IsFreeSpaceOrFiller(filler), V8_Fatal, c"IsFreeSpaceOrFiller(filler)");
                let _cmp = CmpEQImpl_usize_usize(
                    filler.address().wrapping_add(HeapObject::Size(filler.op_arrow()) as usize),
                    BasePage::area_end(this as *const BasePage),
                );
                rt::check!(_cmp, V8_Fatal, c"filler.address() + filler->Size() == area_end()");
            }
        }
        unused
    }
}

impl ReadOnlySpace {
    pub unsafe fn ShrinkPages(this: *mut Self) {
        BasePage::UpdateHighWaterMark((*this).top_);
        Heap::CreateFillerObjectAt(
            BaseSpace::heap(this as *const BaseSpace),
            (*this).top_,
            (*this).limit_.wrapping_sub((*this).top_) as i32,
            ClearFreedMemoryMode::new(false),
            optional_AllocationType::new(),
        );
        for page in rt::values(
            vector_ReadOnlyPage_ptr::begin(&raw mut (*this).pages_).__i_,
            vector_ReadOnlyPage_ptr::end(&raw mut (*this).pages_).__i_,
        ) {
            let unused = ReadOnlyPage::ShrinkToHighWaterMark(page);
            AllocationStats::DecreaseCapacity(&raw mut (*this).accounting_stats_, unused);
            BaseSpace::AccountUncommitted(this as *mut BaseSpace, unused);
        }
        (*this).limit_ = BasePage::area_end(*vector_ReadOnlyPage_ptr::back(&raw mut (*this).pages_) as *const BasePage);
    }
}

impl SharedReadOnlySpace {
    pub unsafe fn ctor_ReadOnlyArtifacts_ptr(this: *mut Self, heap: *mut Heap, artifacts: *mut ReadOnlyArtifacts) {
        Self::ctor(this, heap);
        AllocationStats::op_assign(
            &raw mut (*this).base.accounting_stats_,
            ReadOnlyArtifacts::accounting_stats(artifacts),
        );
        vector_ReadOnlyPage_ptr::__Cr_op_assign_vector_ReadOnlyPage_ptr_ref_49735(
            &raw mut (*this).base.pages_,
            ReadOnlyArtifacts::pages(artifacts),
        );
    }
}

impl ReadOnlySpace {
    pub unsafe fn IndexOf(this: *const Self, chunk: *const BasePage) -> usize {
        for i in 0..vector_ReadOnlyPage_ptr::size(&raw const (*this).pages_) {
            if chunk == *vector_ReadOnlyPage_ptr::op_index(&raw const (*this).pages_, i) as *const BasePage {
                return i;
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn AllocateNextPage(this: *mut Self) -> usize {
        let page =
            MemoryAllocator::AllocateReadOnlyPage(Heap::memory_allocator((*this).base.heap_), this, kNullAddress);
        BaseSpace::AccountCommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        vector_ReadOnlyPage_ptr::push_back(&raw mut (*this).pages_, &raw const page);
        vector_ReadOnlyPage_ptr::size(&raw const (*this).pages_).wrapping_sub(1)
    }

    pub unsafe fn AllocateNextPageAt(this: *mut Self, pos: usize) -> usize {
        rt::check!(IsAligned_usize_i32(pos, kRegularPageSize), V8_Fatal, c"IsAligned(pos, kRegularPageSize)");
        let page = MemoryAllocator::AllocateReadOnlyPage(Heap::memory_allocator((*this).base.heap_), this, pos);
        if page.is_null() {
            Heap::FatalProcessOutOfMemory((*this).base.heap_, c"ReadOnly allocation failure".as_ptr());
        }
        let _cmp = CmpEQImpl_usize_usize(pos, BasePage::ChunkAddress(page as *const BasePage));
        rt::check!(_cmp, V8_Fatal, c"pos == page->ChunkAddress()");
        BaseSpace::AccountCommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        vector_ReadOnlyPage_ptr::push_back(&raw mut (*this).pages_, &raw const page);
        vector_ReadOnlyPage_ptr::size(&raw const (*this).pages_).wrapping_sub(1)
    }

    pub unsafe fn InitializePageForDeserialization(
        this: *mut Self,
        page: *mut ReadOnlyPage,
        area_size_in_bytes: usize,
    ) {
        BasePage::IncreaseAllocatedBytes(page as *mut BasePage, area_size_in_bytes);
        (*this).top_ = BasePage::area_start(page as *const BasePage).wrapping_add(area_size_in_bytes);
        (*this).limit_ = (*this).top_;
        atomic_isize::op_assign(
            &raw mut (*page).base.high_water_mark_,
            BasePage::Offset(page as *const BasePage, (*this).top_) as isize,
        );
    }

    pub unsafe fn FinalizeSpaceForDeserialization(this: *mut Self, sfi_id: i32) {
        // The ReadOnlyRoots table is now initialized. Create fillers, shrink pages,
        // and update accounting stats.
        for page in rt::values(
            vector_ReadOnlyPage_ptr::begin(&raw mut (*this).pages_).__i_,
            vector_ReadOnlyPage_ptr::end(&raw mut (*this).pages_).__i_,
        ) {
            let top: usize = BasePage::ChunkAddress(page as *const BasePage).wrapping_add(
                __atomic_base_isize_0::to_isize(&raw const (*page).base.high_water_mark_.base.base) as usize,
            );
            Heap::CreateFillerObjectAt(
                BaseSpace::heap(this as *const BaseSpace),
                top,
                BasePage::area_end(page as *const BasePage).wrapping_sub(top) as i32,
                ClearFreedMemoryMode::new(false),
                optional_AllocationType::new(),
            );
            ReadOnlyPage::ShrinkToHighWaterMark(page);
            AllocationStats::IncreaseCapacity(
                &raw mut (*this).accounting_stats_,
                BasePage::area_size(page as *const BasePage),
            );
            AllocationStats::IncreaseAllocatedBytes(
                &raw mut (*this).accounting_stats_,
                BasePage::allocated_bytes(page as *const BasePage),
                page as *const BasePage,
            );
        }
        Isolate::InitializeNextUniqueSfiId(Heap::isolate(BaseSpace::heap(this as *const BaseSpace)), sfi_id as u32);
    }
}

// Read-only page that can be sealed to protect from any writes after
// initialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPage {
    pub base: BasePage,
}

impl ReadOnlyPage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasePage::dtor(this as *mut BasePage); }

    // Returns the address for a given offset in this page.
    #[inline]
    pub unsafe fn OffsetToAddress(this: *const Self, offset: usize) -> usize {
        let address_in_page: usize = BasePage::ChunkAddress(this as *const BasePage).wrapping_add(offset);
        address_in_page
    }

    // Returns the start area of the page without using area_start() which cannot
    // return the correct result when the page is remapped multiple times.
    #[inline]
    pub unsafe fn GetAreaStart(this: *const Self) -> usize {
        BasePage::ChunkAddress(this as *const BasePage)
            .wrapping_add(MemoryChunkLayout::ObjectStartOffsetInMemoryChunk(RO_SPACE))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_ReadOnlyPage {
    pub _empty: u8,
}

impl CastTraits_ReadOnlyPage {
    #[inline]
    pub unsafe fn AllowFrom(page: *const BasePage) -> bool { BasePage::IsReadOnlyPage(page) }
}

// -----------------------------------------------------------------------------
// Artifacts used to construct a new SharedReadOnlySpace
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyArtifacts {
    pub pages_: vector_ReadOnlyPage_ptr,
    pub stats_: AllocationStats,
    pub shared_read_only_space_: unique_ptr_SharedReadOnlySpace,
    pub read_only_heap_: unique_ptr_ReadOnlyHeap,
    pub initial_next_unique_sfi_id_: u32,
    pub external_pointer_registry_: vector_ExternalPointerRegistryEntry,
    pub trusted_pointer_registry_: vector_TrustedPointerRegistryEntry,
    pub page_allocator_: *mut PageAllocator,
}

impl ReadOnlyArtifacts {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).pages_ = vector_ReadOnlyPage_ptr::new();
        AllocationStats::ctor(&raw mut (*this).stats_);
        (*this).shared_read_only_space_ = unique_ptr_SharedReadOnlySpace::new_7426();
        (*this).read_only_heap_ = unique_ptr_ReadOnlyHeap::new_default_delete_ReadOnlyHeap_0();
        (*this).initial_next_unique_sfi_id_ = 0;
        (*this).external_pointer_registry_ = vector_ExternalPointerRegistryEntry::new();
        (*this).trusted_pointer_registry_ = vector_TrustedPointerRegistryEntry::new();
        (*this).page_allocator_ = std::ptr::null_mut::<PageAllocator>();
    }

    #[inline]
    pub unsafe fn pages(this: *mut Self) -> *mut vector_ReadOnlyPage_ptr { &raw mut (*this).pages_ }

    #[inline]
    pub unsafe fn accounting_stats(this: *const Self) -> *const AllocationStats { &raw const (*this).stats_ }

    #[inline]
    pub unsafe fn shared_read_only_space(this: *mut Self) -> *mut SharedReadOnlySpace {
        (*this).shared_read_only_space_.get()
    }

    #[inline]
    pub unsafe fn read_only_heap(this: *const Self) -> *mut ReadOnlyHeap { (*this).read_only_heap_.get() }

    #[inline]
    pub unsafe fn set_initial_next_unique_sfi_id(this: *mut Self, id: u32) { (*this).initial_next_unique_sfi_id_ = id; }

    #[inline]
    pub unsafe fn initial_next_unique_sfi_id(this: *const Self) -> u32 { (*this).initial_next_unique_sfi_id_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyArtifacts_ExternalPointerRegistryEntry {
    pub handle: u32,
    pub value: usize,
    pub tag: ExternalPointerTag,
}

impl ReadOnlyArtifacts_ExternalPointerRegistryEntry {
    #[inline]
    pub unsafe fn new(handle: u32, value: usize, tag: ExternalPointerTag) -> Self { Self { handle, value, tag } }
}

impl ReadOnlyArtifacts {
    #[inline]
    pub unsafe fn set_external_pointer_registry(this: *mut Self, registry: *mut vector_ExternalPointerRegistryEntry) {
        vector_ExternalPointerRegistryEntry::op_assign(&raw mut (*this).external_pointer_registry_, registry);
    }

    #[inline]
    pub unsafe fn external_pointer_registry(this: *const Self) -> *const vector_ExternalPointerRegistryEntry {
        &raw const (*this).external_pointer_registry_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyArtifacts_TrustedPointerRegistryEntry {
    pub handle: u32,
    pub value: usize,
    pub tag: TrustedPointerTag,
}

impl ReadOnlyArtifacts_TrustedPointerRegistryEntry {
    #[inline]
    pub unsafe fn new(handle: u32, value: usize, tag: TrustedPointerTag) -> Self { Self { handle, value, tag } }
}

impl ReadOnlyArtifacts {
    #[inline]
    pub unsafe fn set_trusted_pointer_registry(this: *mut Self, registry: *mut vector_TrustedPointerRegistryEntry) {
        vector_TrustedPointerRegistryEntry::op_assign(&raw mut (*this).trusted_pointer_registry_, registry);
    }

    #[inline]
    pub unsafe fn trusted_pointer_registry(this: *const Self) -> *const vector_TrustedPointerRegistryEntry {
        &raw const (*this).trusted_pointer_registry_
    }
}

pub static ReadOnlySpace_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal13ReadOnlySpaceE", BaseSpace_TYPE_INFO.p() as *const rt::TypeInfo),
);

// -----------------------------------------------------------------------------
// Read Only space for all Immortal Immovable and Immutable objects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySpace_vtable {
    pub CommittedMemory: unsafe fn(*const ReadOnlySpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const ReadOnlySpace) -> usize,
    pub Size: unsafe fn(*const ReadOnlySpace) -> usize,
    pub destroy: unsafe fn(*mut ReadOnlySpace),
    pub delete: unsafe fn(*mut ReadOnlySpace),
    pub TearDown: unsafe fn(*mut ReadOnlySpace, *mut MemoryAllocator),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySpace {
    pub base: BaseSpace,
    pub is_marked_read_only_: bool,
    // Accounting information for this space.
    pub accounting_stats_: AllocationStats,
    pub pages_: vector_ReadOnlyPage_ptr,
    pub top_: usize,
    pub limit_: usize,
}

pub static ReadOnlySpace_VTABLE: rt::Const<(rt::VTable<ReadOnlySpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReadOnlySpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: ReadOnlySpace::CommittedPhysicalMemory,
        Size: ReadOnlySpace::Size,
        destroy: ReadOnlySpace::dtor,
        delete: |p0| unsafe {
            ReadOnlySpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        TearDown: ReadOnlySpace::TearDown,
    },
},));

impl ReadOnlySpace {
    #[inline]
    pub unsafe fn writable(this: *const Self) -> bool { !(*this).is_marked_read_only_ }
}

pub type ReadOnlySpace_SealMode = i32;
pub mod read_only_space_seal_mode {
    pub const kDetachFromHeap: i32 = 0;
    pub const kDetachFromHeapAndUnregisterMemory: i32 = 1;
    pub const kDoNotDetachFromHeap: i32 = 2;
}

impl ReadOnlySpace {
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { AllocationStats::Size(&raw const (*this).accounting_stats_) }

    #[inline]
    pub unsafe fn pages(this: *const Self) -> *const vector_ReadOnlyPage_ptr { &raw const (*this).pages_ }

    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> usize {
        AllocationStats::Capacity(&raw const (*this).accounting_stats_)
    }

    #[inline]
    pub unsafe fn FirstPageAddress(this: *const Self) -> usize {
        BasePage::ChunkAddress(*vector_ReadOnlyPage_ptr::front(&raw const (*this).pages_) as *const BasePage)
    }
}

pub static SharedReadOnlySpace_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal19SharedReadOnlySpaceE", ReadOnlySpace_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedReadOnlySpace_vtable {
    pub CommittedMemory: unsafe fn(*const SharedReadOnlySpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const SharedReadOnlySpace) -> usize,
    pub Size: unsafe fn(*const SharedReadOnlySpace) -> usize,
    pub destroy: unsafe fn(*mut SharedReadOnlySpace),
    pub delete: unsafe fn(*mut SharedReadOnlySpace),
    pub TearDown: unsafe fn(*mut SharedReadOnlySpace, *mut MemoryAllocator),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedReadOnlySpace {
    pub base: ReadOnlySpace,
}

pub static SharedReadOnlySpace_VTABLE: rt::Const<(rt::VTable<SharedReadOnlySpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: SharedReadOnlySpace_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: SharedReadOnlySpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe { ReadOnlySpace::CommittedPhysicalMemory(p0 as *const ReadOnlySpace) },
            Size: |p0| unsafe { ReadOnlySpace::Size(p0 as *const ReadOnlySpace) },
            destroy: SharedReadOnlySpace::dtor,
            delete: |p0| unsafe {
                SharedReadOnlySpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            TearDown: SharedReadOnlySpace::TearDown,
        },
    },));

impl SharedReadOnlySpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReadOnlySpace::dtor(this as *mut ReadOnlySpace); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        ReadOnlySpace::ctor(this as *mut ReadOnlySpace, heap);
        (*this).base.base.vptr = &raw const SharedReadOnlySpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.is_marked_read_only_ = true;
    }
}
