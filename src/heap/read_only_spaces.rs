// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-spaces.cc, src/heap/read-only-spaces.h

use std::ptr;
use crate::include::v8_internal::{ExternalPointerTag, KB, NULL_ADDRESS};
use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{NewWith3Values, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional_2;
use crate::lib::vector::vector;
use crate::src::base::build_config::{MINIMUM_OS_PAGE_SIZE, REGULAR_PAGE_SIZE};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_implies, check_le, check_not_null, cmp_le_impl_lhs_i32, unreachable, v8_fatal,
};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::common::globals::{AllocationAlignment, AllocationSpace, Executability};
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::copies::lib::memory::make_unique_shared_read_only_space;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::allocation_result::AllocationResult;
use crate::src::heap::allocation_stats::AllocationStats;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::objects::casting::AllowFromWithPage;
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::utils::allocation::{Malloced, VirtualMemory, set_permissions};
use crate::src::utils::utils::print_isolate;
use rt::{Place as _, Ptr, Text as _};

/// Read-only page that can be sealed to protect from any writes after
/// initialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPage {
    pub base: BasePage,
}

rt::derives!(ReadOnlyPage, base: BasePage);

impl ReadOnlyPage {
    #[inline]
    pub unsafe fn destroy(&self) { BasePage::destroy(self); }

    /// Returns the address for a given offset in this page.
    #[inline]
    pub unsafe fn offset_to_address(&self, offset: usize) -> usize {
        let address_in_page = self.chunk_address().wrapping_add(offset);
        rt::dcheck!(address_in_page >= BasePage::area_start(self));
        rt::dcheck!(address_in_page < BasePage::area_end(self));
        address_in_page
    }

    /// Returns the start area of the page without using area_start() which cannot
    /// return the correct result when the page is remapped multiple times.
    #[inline]
    pub unsafe fn get_area_start(&self) -> usize {
        self.chunk_address()
            .wrapping_add(MemoryChunkLayout::object_start_offset_in_memory_chunk(AllocationSpace::RO_SPACE))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsReadOnlyPage {
    pub _empty: u8,
}

impl CastTraitsReadOnlyPage {
    #[inline]
    pub unsafe fn allow_from(page: Ptr<BasePage>) -> bool { page.is_read_only_page() }
}

rt::forward!(CastTraitsReadOnlyPage as AllowFromWithPage: allow_from(page: Ptr<BasePage>) -> bool = Self::allow_from);

/// -----------------------------------------------------------------------------
/// Artifacts used to construct a new SharedReadOnlySpace
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyArtifacts {
    pub pages: vector<Ptr<ReadOnlyPage>, allocator<Ptr<ReadOnlyPage>>>,
    pub stats: AllocationStats,
    pub shared_read_only_space: unique_ptr<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>,
    pub read_only_heap: unique_ptr<ReadOnlyHeap, default_delete<ReadOnlyHeap>>,
    pub initial_next_unique_sfi_id: u32,
    pub external_pointer_registry: vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>,
    pub trusted_pointer_registry: vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>,
    pub page_allocator: Ptr<PageAllocator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerRegistryEntry {
    pub handle: u32,
    pub value: usize,
    pub tag: ExternalPointerTag,
}

impl ExternalPointerRegistryEntry {
    #[inline]
    pub unsafe fn new(handle: u32, value: usize, tag: ExternalPointerTag) -> Self { Self { handle, value, tag } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerRegistryEntry {
    pub handle: u32,
    pub value: usize,
    pub tag: TrustedPointerTag,
}

impl TrustedPointerRegistryEntry {
    #[inline]
    pub unsafe fn new(handle: u32, value: usize, tag: TrustedPointerTag) -> Self { Self { handle, value, tag } }
}

impl ReadOnlyArtifacts {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().pages = vector::<Ptr<ReadOnlyPage>, allocator<Ptr<ReadOnlyPage>>>::new();
        self.stats.construct();
        self.m().shared_read_only_space = unique_ptr::<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>::new();
        self.m().read_only_heap = unique_ptr::<ReadOnlyHeap, default_delete<ReadOnlyHeap>>::new();
        self.m().initial_next_unique_sfi_id = 0;
        self.m().external_pointer_registry =
            vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::new();
        self.m().trusted_pointer_registry =
            vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::new();
        self.m().page_allocator = Ptr::null();
    }

    #[inline]
    pub unsafe fn pages(&self) -> Ptr<vector<Ptr<ReadOnlyPage>, allocator<Ptr<ReadOnlyPage>>>> { self.pages.p() }

    #[inline]
    pub unsafe fn accounting_stats(&self) -> Ptr<AllocationStats> { self.stats.p() }

    #[inline]
    pub unsafe fn shared_read_only_space(&self) -> Ptr<SharedReadOnlySpace> { self.shared_read_only_space.get() }

    #[inline]
    pub unsafe fn read_only_heap(&self) -> Ptr<ReadOnlyHeap> { self.read_only_heap.get() }

    #[inline]
    pub unsafe fn set_initial_next_unique_sfi_id(&self, id: u32) { self.m().initial_next_unique_sfi_id = id; }

    #[inline]
    pub unsafe fn initial_next_unique_sfi_id(&self) -> u32 { self.initial_next_unique_sfi_id }

    #[inline]
    pub unsafe fn set_external_pointer_registry(
        &self,
        registry: Ptr<vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>>,
    ) {
        // DCHECK(external_pointer_registry.empty());
        self.external_pointer_registry.assign_move(registry);
    }

    #[inline]
    pub unsafe fn external_pointer_registry(
        &self,
    ) -> Ptr<vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>> {
        self.external_pointer_registry.p()
    }

    #[inline]
    pub unsafe fn set_trusted_pointer_registry(
        &self,
        registry: Ptr<vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>>,
    ) {
        // DCHECK(trusted_pointer_registry.empty());
        self.trusted_pointer_registry.assign_move(registry);
    }

    #[inline]
    pub unsafe fn trusted_pointer_registry(
        &self,
    ) -> Ptr<vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>> {
        self.trusted_pointer_registry.p()
    }
}

rt::forward!(ExternalPointerRegistryEntry as NewWith3Values<u32, usize, ExternalPointerTag>: new(handle: u32, value: usize, tag: ExternalPointerTag) -> Self = Self::new);
rt::forward!(TrustedPointerRegistryEntry as NewWith3Values<u32, usize, TrustedPointerTag>: new(handle: u32, value: usize, tag: TrustedPointerTag) -> Self = Self::new);

/// -----------------------------------------------------------------------------
/// Read Only space for all Immortal Immovable and Immutable objects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySpace {
    pub base: BaseSpace,
    pub is_marked_read_only: bool,
    /// Accounting information for this space.
    pub accounting_stats: AllocationStats,
    pub pages: vector<Ptr<ReadOnlyPage>, allocator<Ptr<ReadOnlyPage>>>,
    pub top: usize,
    pub limit: usize,
}

rt::derives!(ReadOnlySpace, base: BaseSpace);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SealMode {
    DetachFromHeap,
    DetachFromHeapAndUnregisterMemory,
    DoNotDetachFromHeap,
}

impl ReadOnlySpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ReadOnlySpaceVtable>>()).delete)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn dyn_tear_down(&self, memory_allocator: Ptr<MemoryAllocator>) {
        ((*self.p().cast::<Ptr<ReadOnlySpaceVtable>>()).tear_down)(self.p().raw(), memory_allocator.raw())
    }

    #[inline]
    pub unsafe fn writable(&self) -> bool { !self.is_marked_read_only }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.accounting_stats.size() }

    #[inline]
    pub unsafe fn pages(&self) -> Ptr<vector<Ptr<ReadOnlyPage>, allocator<Ptr<ReadOnlyPage>>>> { self.pages.p() }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { self.accounting_stats.capacity() }

    #[inline]
    pub unsafe fn first_page_address(&self) -> usize { (*self.pages.front()).chunk_address() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySpaceVtable {
    pub committed_memory: unsafe fn(*const ReadOnlySpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const ReadOnlySpace) -> usize,
    pub size: unsafe fn(*const ReadOnlySpace) -> usize,
    pub destroy: unsafe fn(*mut ReadOnlySpace),
    pub delete: unsafe fn(*mut ReadOnlySpace),
    pub tear_down: unsafe fn(*mut ReadOnlySpace, *mut MemoryAllocator),
}

pub static READ_ONLY_SPACE_VTABLE: rt::Const<(rt::VTable<ReadOnlySpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ReadOnlySpaceVtable {
        committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
        committed_physical_memory: |p0| unsafe { (*p0).committed_physical_memory() },
        size: |p0| unsafe { (*p0).size() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        tear_down: |p0, p1| unsafe { (*p0).tear_down(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedReadOnlySpace {
    pub base: ReadOnlySpace,
}

rt::derives!(SharedReadOnlySpace, base: ReadOnlySpace);

impl SharedReadOnlySpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SharedReadOnlySpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ReadOnlySpace::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        ReadOnlySpace::construct(self, heap);
        self.m().vptr = Ptr::new(rt::table!(SHARED_READ_ONLY_SPACE_VTABLE));
        self.m().is_marked_read_only = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedReadOnlySpaceVtable {
    pub committed_memory: unsafe fn(*const SharedReadOnlySpace) -> usize,
    pub committed_physical_memory: unsafe fn(*const SharedReadOnlySpace) -> usize,
    pub size: unsafe fn(*const SharedReadOnlySpace) -> usize,
    pub destroy: unsafe fn(*mut SharedReadOnlySpace),
    pub delete: unsafe fn(*mut SharedReadOnlySpace),
    pub tear_down: unsafe fn(*mut SharedReadOnlySpace, *mut MemoryAllocator),
}

pub static SHARED_READ_ONLY_SPACE_VTABLE: rt::Const<(rt::VTable<SharedReadOnlySpaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SharedReadOnlySpaceVtable {
            committed_memory: |p0| unsafe { Ptr::new(p0 as *mut BaseSpace).committed_memory() },
            committed_physical_memory: |p0| unsafe { Ptr::new(p0 as *mut ReadOnlySpace).committed_physical_memory() },
            size: |p0| unsafe { Ptr::new(p0 as *mut ReadOnlySpace).size() },
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                Malloced::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            tear_down: |p0, p1| unsafe { (*p0).tear_down(Ptr::new(p1)) },
        },
    },));

impl ReadOnlyArtifacts {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        // SharedReadOnlySpace is aware that it doesn't actually own the pages.
        self.shared_read_only_space.tear_down(Ptr::null());
        for metadata in rt::values(self.pages.begin_mut().__i, self.pages.end_mut().__i) {
            let chunk_address = Ptr::new(metadata.chunk_address() as *mut rt::c_void);
            let size = round_up_usize(metadata.size(), self.page_allocator.allocate_page_size() as isize);
            check!(
                self.page_allocator.free_pages(chunk_address, size),
                c"page_allocator_->FreePages(chunk_address, size)"
            );
            if !metadata.is_null() {
                metadata.destroy();
                rt::operator_delete(metadata.cast::<rt::c_void>());
            }
        }
        self.trusted_pointer_registry.destroy();
        self.external_pointer_registry.destroy();
        self.read_only_heap.destroy::<(), (), (), ()>();
        self.shared_read_only_space.destroy::<(), (), (), ()>();
        self.pages.destroy();
    }

    /// Initialize the ReadOnlyArtifacts from an Isolate that has just been created
    /// either by serialization or by creating the objects directly.
    pub unsafe fn initialize(
        &self,
        isolate: Ptr<Isolate>,
        pages: Ptr<vector<Ptr<ReadOnlyPage>, allocator<Ptr<ReadOnlyPage>>>>,
        stats: Ptr<AllocationStats>,
    ) {
        self.m().page_allocator = isolate.isolate_group().read_only_page_allocator();
        self.pages.assign_move(pages);
        self.stats.assign(stats);
        self.shared_read_only_space.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(make_unique_shared_read_only_space(isolate.heap_mut(), self.p())).0,
        ));
    }

    /// This replaces the ReadOnlySpace in the given Heap with a newly constructed
    /// SharedReadOnlySpace that has pages created from the ReadOnlyArtifacts. This
    /// is only called for the first Isolate, where the ReadOnlySpace is created
    /// during the bootstrap process.
    pub unsafe fn reinstall_read_only_space(&self, isolate: Ptr<Isolate>) {
        isolate.heap_mut().replace_read_only_space(self.shared_read_only_space());
    }

    pub unsafe fn verify_heap_and_space_relationships(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(self.read_only_heap().read_only_space() == self.shared_read_only_space().cast());
        // Confirm the Isolate is using the shared ReadOnlyHeap and ReadOnlySpace.
        rt::dcheck!(self.read_only_heap() == isolate.read_only_heap());
        rt::dcheck!(self.shared_read_only_space().cast() == isolate.heap_mut().read_only_space());
    }

    pub unsafe fn set_read_only_heap(
        &self,
        mut read_only_heap: unique_ptr<ReadOnlyHeap, default_delete<ReadOnlyHeap>>,
    ) {
        let _read_only_heap = rt::guard(read_only_heap.p());
        self.read_only_heap.assign_move::<(), (), ()>(read_only_heap.p());
    }

    pub unsafe fn initialize_checksum(&self, read_only_snapshot_data: Ptr<SnapshotData>) {}

    pub unsafe fn verify_checksum(&self, read_only_snapshot_data: Ptr<SnapshotData>, read_only_heap_created: bool) {}
}

impl ReadOnlySpace {
    // -----------------------------------------------------------------------------
    // ReadOnlySpace implementation

    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        *self.p().cast::<BaseSpace>().m() = BaseSpace::new(heap, AllocationSpace::RO_SPACE);
        self.m().vptr = Ptr::new(rt::table!(READ_ONLY_SPACE_VTABLE));
        self.m().is_marked_read_only = false;
        self.accounting_stats.construct();
        self.m().pages = vector::<Ptr<ReadOnlyPage>, allocator<Ptr<ReadOnlyPage>>>::new();
        self.m().top = NULL_ADDRESS;
        self.m().limit = NULL_ADDRESS;
    }

    /// Needs to be defined in the cc file to force the vtable to be emitted in
    /// component builds.
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(READ_ONLY_SPACE_VTABLE));
        self.pages.destroy();
        BaseSpace::destroy(self);
    }
}

impl SharedReadOnlySpace {
    pub unsafe fn tear_down(&self, memory_allocator: Ptr<MemoryAllocator>) {
        // SharedReadOnlySpaces do not tear down their own pages since they are either
        // freed down by the ReadOnlyArtifacts that contains them.
        self.pages.clear();
        self.accounting_stats.clear();
    }
}

impl ReadOnlySpace {
    pub unsafe fn tear_down(&self, memory_allocator: Ptr<MemoryAllocator>) {
        for chunk in rt::values(self.pages.begin_mut().__i, self.pages.end_mut().__i) {
            memory_allocator.free_read_only_page(chunk);
        }
        self.pages.clear();
        self.accounting_stats.clear();
    }

    /// Detach the pages and add them to artifacts for using in creating a
    /// SharedReadOnlySpace. Since the current space no longer has any pages, it
    /// should be replaced straight after this in its Heap.
    pub unsafe fn detach_pages_and_add_to_artifacts(&self, artifacts: Ptr<ReadOnlyArtifacts>) {
        let heap = self.heap();
        // ReadOnlySpace pages are directly shared between all heaps in
        // the isolate group and so must be unregistered from
        // their originating allocator.
        self.seal(SealMode::DetachFromHeapAndUnregisterMemory);
        artifacts.initialize(heap.isolate(), self.pages.p(), self.accounting_stats.p());
    }
}

impl ReadOnlyPage {
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        space: Ptr<BaseSpace>,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: Ptr<VirtualMemory>,
    ) {
        {
            rt::object!(t = VirtualMemory::construct_move(reservation));
            BasePage::construct(self, heap, space, chunk_size, area_start, area_end, t, Executability::NOT_EXECUTABLE);
        }
        self.m().allocated_bytes = 0;
        self.set_never_evacuate();
        self.set_is_read_only_page();
    }

    pub unsafe fn initial_flags(&self) -> Flags<MemoryChunkFlag, usize> {
        let flags = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        flags
    }

    /// Clears any pointers in the header that point out of the page that would
    /// otherwise make the header non-relocatable.
    pub unsafe fn make_header_relocatable_and_mark_as_sealed(&self) {
        self.m().heap = Ptr::null();
        self.owner.assign(Ptr::null());
        self.reservation.reset();
        self.set_is_sealed_ro_space();
    }
}

impl ReadOnlySpace {
    pub unsafe fn set_permissions_for_pages(
        &self,
        memory_allocator: Ptr<MemoryAllocator>,
        access: PageAllocatorPermission,
    ) {
        let begin = self.pages.begin_mut();
        let end = self.pages.end_mut();
        while !eq_wrap_iter(begin, end) {
            let chunk = (*begin.deref()).cast::<BasePage>();
            // Read only pages don't have valid reservation object so we get proper
            // page allocator manually.
            let page_allocator = memory_allocator.page_allocator(AllocationSpace::RO_SPACE);
            check!(
                set_permissions(page_allocator, chunk.chunk_address(), chunk.size(), access),
                c"SetPermissions(page_allocator, chunk->ChunkAddress(), chunk->size(), access)"
            );
            begin.inc();
        }
    }

    /// During boot the free_space_map is created, and afterwards we may need
    /// to write it into the free space nodes that were already created.
    /// After we have booted, we have created a map which represents free space
    /// on the heap.  If there was already a free list then the elements on it
    /// were created with the wrong FreeSpaceMap (normally nullptr), so we need to
    /// fix them.
    pub unsafe fn repair_free_spaces_before_serialization(&self) {
        BasePage::update_high_water_mark(self.top);
        // Each page may have a small free space that is not tracked by a free list.
        // Those free spaces still contain null as their map pointer.
        // Overwrite them with new fillers.
        let begin = self.pages.begin_mut();
        let end_2 = self.pages.end_mut();
        while !eq_wrap_iter(begin, end_2) {
            let chunk = (*begin.deref()).cast::<BasePage>();
            let start = chunk.high_water_mark();
            let end = chunk.area_end();
            // Put a filler object in the gap between the end of the allocated objects
            // and the end of the allocatable area.
            if start < end {
                self.heap().create_filler_object_at(
                    start,
                    end.wrapping_sub(start) as i32,
                    ClearFreedMemoryMode::new(false),
                    optional_2::new(),
                );
            }
            begin.inc();
        }
    }

    pub unsafe fn seal(&self, ro_mode: SealMode) {
        rt::dcheck!(!self.is_marked_read_only);
        self.free_linear_allocation_area();
        self.m().is_marked_read_only = true;
        let memory_allocator = self.heap().memory_allocator_mut();
        if !matches!(ro_mode, SealMode::DoNotDetachFromHeap) {
            self.m().heap = Ptr::null();
            for ro_page in rt::values(self.pages.begin_mut().__i, self.pages.end_mut().__i) {
                if matches!(ro_mode, SealMode::DetachFromHeapAndUnregisterMemory) {
                    memory_allocator.unregister_read_only_page(ro_page);
                }
                ro_page.make_header_relocatable_and_mark_as_sealed();
            }
        }
        self.set_permissions_for_pages(memory_allocator, PageAllocatorPermission::Read);
    }

    pub unsafe fn contains_slow(&self, addr: usize) -> bool {
        let chunk = MemoryChunk::from_address(addr);
        let begin = self.pages.begin();
        let end = self.pages.end();
        while !eq_wrap_iter(begin, end) {
            let metadata = (*begin.deref()).cast::<BasePage>();
            if metadata.chunk_mut() == chunk {
                return metadata.contains(addr);
            }
            begin.inc();
        }
        false
    }

    pub unsafe fn committed_physical_memory(&self) -> usize {
        if !OS::has_lazy_commits() {
            return self.committed_memory();
        }
        BasePage::update_high_water_mark(self.top);
        let mut size: usize = 0;
        for chunk in rt::values(self.pages.begin().__i, self.pages.end().__i) {
            size = size.wrapping_add(chunk.size());
        }
        size
    }

    pub unsafe fn free_linear_allocation_area(&self) {
        // Mark the old linear allocation area with a free space map so it can be
        // skipped when scanning the heap.
        if self.top == NULL_ADDRESS {
            rt::dcheck!(NULL_ADDRESS == self.limit);
            return;
        }
        self.heap().create_filler_object_at(
            self.top,
            self.limit.wrapping_sub(self.top) as i32,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        BasePage::update_high_water_mark(self.top);
        self.m().top = NULL_ADDRESS;
        self.m().limit = NULL_ADDRESS;
    }

    /// Ensure the read only space has at least one allocated page
    pub unsafe fn ensure_page(&self) {
        if self.pages.empty() {
            self.ensure_space_for_allocation(1);
        }
        check!(!self.pages.empty(), c"!pages_.empty()");
        // For all configurations where static roots are supported the read only roots
        // are currently allocated in the first page of the cage.
        check_implies!(
            true,
            self.heap.isolate().cage_base() == (*self.pages.back_mut()).chunk_address(),
            c"V8_STATIC_ROOTS_BOOL implies heap_->isolate()->cage_base() == pages_.back()->ChunkAddress()"
        );
    }

    pub unsafe fn ensure_space_for_allocation(&self, size_in_bytes: i32) {
        if self.top.wrapping_add(size_in_bytes as usize) <= self.limit {
            return;
        }
        rt::dcheck!(size_in_bytes >= 0);
        self.free_linear_allocation_area();
        let metadata = self.heap().memory_allocator_mut().allocate_read_only_page(self.p(), NULL_ADDRESS);
        check_not_null!(metadata, c"(metadata) != nullptr");
        self.accounting_stats.increase_capacity(metadata.area_size());
        self.account_committed(metadata.size());
        self.pages.push_back_copy(metadata);
        self.heap().create_filler_object_at(
            metadata.area_start(),
            metadata.area_size() as i32,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        self.m().top = metadata.area_start();
        self.m().limit = metadata.area_end();
    }

    pub unsafe fn allocate_raw_unmappable_allocation(
        &self,
        mapped_prefix_in_bytes: i32,
        unmapped_payload_in_bytes: i32,
    ) -> AllocationResult {
        let largest_possible_os_page_size = (64 * KB) as usize;
        const { assert!((64 * KB) as usize >= MINIMUM_OS_PAGE_SIZE as usize) };
        // The unmapped payload should be a multiple of the largest possible OS page
        // size, so that it can always be unmapped.
        check_eq_3!(
            unmapped_payload_in_bytes as usize % largest_possible_os_page_size,
            0,
            c"unmapped_payload_in_bytes % kLargestPossibleOSPageSize == 0"
        );
        // The prefix + aligned unmapped payload (i.e. one OS page for the prefix and
        // N pages for the payload) should fit in a single V8 page.
        let _cmp = cmp_le_impl_lhs_i32(
            largest_possible_os_page_size.wrapping_add(unmapped_payload_in_bytes as usize),
            REGULAR_PAGE_SIZE,
        );
        rt::check!(_cmp, v8_fatal, c"kLargestPossibleOSPageSize + unmapped_payload_in_bytes <= kRegularPageSize");
        // Check if we can align the unmapped payload to kLargestPossibleOSPageSize
        // without falling off the end of the page.
        let mut rounded_top = round_up_usize(
            self.top.wrapping_add(mapped_prefix_in_bytes as usize),
            largest_possible_os_page_size as isize,
        );
        // If we cannot, then ensure space on a new page for the allocation.
        if rounded_top.wrapping_add(unmapped_payload_in_bytes as usize) > self.limit {
            self.ensure_space_for_allocation(
                (largest_possible_os_page_size as i32).wrapping_add(unmapped_payload_in_bytes),
            );
            rounded_top = round_up_usize(
                self.top.wrapping_add(mapped_prefix_in_bytes as usize),
                largest_possible_os_page_size as isize,
            );
        }
        // Now add padding up to the mapped prefix.
        let allocation_start = rounded_top.wrapping_sub(mapped_prefix_in_bytes as usize);
        let filler_size = checked_cast_i32_usize(allocation_start.wrapping_sub(self.top));
        let filler_address = self.allocate_raw_unaligned(filler_size).to_address();
        self.heap().create_filler_object_at(
            filler_address,
            filler_size,
            ClearFreedMemoryMode::new(true),
            optional_2::new(),
        );
        check_eq!(allocation_start, self.top, c"allocation_start == top_");
        check_le!(
            allocation_start
                .wrapping_add(mapped_prefix_in_bytes as usize)
                .wrapping_add(unmapped_payload_in_bytes as usize),
            self.limit,
            c"allocation_start + mapped_prefix_in_bytes + unmapped_payload_in_bytes <= limit_"
        );
        // Finally allocate and return the requested size.
        let result = self.allocate_raw_unaligned(mapped_prefix_in_bytes.wrapping_add(unmapped_payload_in_bytes));
        check_eq_3!(
            result.to_address().wrapping_add(mapped_prefix_in_bytes as usize) % largest_possible_os_page_size,
            0,
            c"(result.ToAddress() + mapped_prefix_in_bytes) % kLargestPossibleOSPageSize == 0"
        );
        result
    }

    pub unsafe fn try_allocate_linearly_aligned(
        &self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        size_in_bytes = size_in_bytes;
        let current_top = self.top;
        let filler_size = MainAllocator::get_fill_to_align(current_top, alignment);
        let new_top = current_top.wrapping_add(filler_size as usize).wrapping_add(size_in_bytes as usize);
        if new_top > self.limit {
            return TaggedHeapObject::new();
        }
        // Allocation always occurs in the last chunk for RO_SPACE.
        let chunk = (*self.pages.back_mut()).cast::<BasePage>();
        let allocated_size = filler_size.wrapping_add(size_in_bytes);
        self.accounting_stats.increase_allocated_bytes(allocated_size as usize, chunk);
        chunk.increase_allocated_bytes(allocated_size as usize);
        self.m().top = new_top;
        if filler_size > 0 {
            return self.heap().precede_with_filler(HeapObject::from_address(current_top), filler_size);
        }
        HeapObject::from_address(current_top)
    }

    pub unsafe fn allocate_raw_aligned(
        &self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        // DCHECK(!is_detached());
        size_in_bytes = size_in_bytes;
        let mut allocation_size = size_in_bytes;
        let mut object = self.try_allocate_linearly_aligned(allocation_size, alignment);
        if object.is_null() {
            // We don't know exactly how much filler we need to align until space is
            // allocated, so assume the worst case.
            self.ensure_space_for_allocation(
                allocation_size.wrapping_add(MainAllocator::get_maximum_fill_to_align(alignment)),
            );
            allocation_size = size_in_bytes;
            object = self.try_allocate_linearly_aligned(size_in_bytes, alignment);
            check!(!object.is_null(), c"!object.is_null()");
        }
        AllocationResult::from_object(object)
    }

    pub unsafe fn allocate_raw_unaligned(&self, mut size_in_bytes: i32) -> AllocationResult {
        // DCHECK(!is_detached());
        size_in_bytes = size_in_bytes;
        self.ensure_space_for_allocation(size_in_bytes);
        let current_top = self.top;
        let new_top = current_top.wrapping_add(size_in_bytes as usize);
        rt::dcheck!(new_top <= self.limit);
        self.m().top = new_top;
        let object = HeapObject::from_address(current_top);
        rt::dcheck!(!object.is_null());
        // Allocation always occurs in the last chunk for RO_SPACE.
        let chunk = (*self.pages.back_mut()).cast::<BasePage>();
        self.accounting_stats.increase_allocated_bytes(size_in_bytes as usize, chunk);
        chunk.increase_allocated_bytes(size_in_bytes as usize);
        AllocationResult::from_object(object)
    }

    pub unsafe fn allocate_raw(&self, size_in_bytes: i32, alignment: AllocationAlignment) -> AllocationResult {
        if !matches!(alignment, AllocationAlignment::TaggedAligned) {
            self.allocate_raw_aligned(size_in_bytes, alignment)
        } else {
            self.allocate_raw_unaligned(size_in_bytes)
        }
    }
}

impl ReadOnlyPage {
    pub unsafe fn shrink_to_high_water_mark(&self) -> usize {
        // Shrink pages to high water mark. The water mark points either to a filler
        // or the area_end.
        let filler = HeapObject::from_address(self.high_water_mark());
        if filler.address() == self.area_end() {
            return 0;
        }
        check!(is_free_space_or_filler(filler), c"IsFreeSpaceOrFiller(filler)");
        rt::dcheck!(filler.address().wrapping_add(filler.arrow().size() as usize) == BasePage::area_end(self));
        let unused =
            round_down_usize(self.area_end().wrapping_sub(filler.address()), MemoryAllocator::get_commit_page_size());
        if unused > 0 {
            rt::dcheck!(0 == rt::rem(unused, MemoryAllocator::get_commit_page_size() as usize));
            if V8_FLAGS.trace_gc_verbose.to_value() {
                print_isolate(
                    self.heap().isolate().cast(),
                    c"Shrinking page %p: end %p -> %p\n".p(),
                    rt::va!(
                        self.p().cast::<rt::c_void>(),
                        Ptr::new(self.area_end() as *mut rt::c_void),
                        Ptr::new(self.area_end().wrapping_sub(unused) as *mut rt::c_void)
                    ),
                );
            }
            self.heap().create_filler_object_at(
                filler.address(),
                self.area_end().wrapping_sub(filler.address()).wrapping_sub(unused) as i32,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            self.heap().memory_allocator_mut().partial_free_memory(
                self.p().cast(),
                self.chunk_address().wrapping_add(self.size()).wrapping_sub(unused),
                unused,
                self.area_end().wrapping_sub(unused),
            );
            if filler.address() != self.area_end() {
                check!(is_free_space_or_filler(filler), c"IsFreeSpaceOrFiller(filler)");
                check_eq!(
                    filler.address().wrapping_add(filler.size() as usize),
                    self.area_end(),
                    c"filler.address() + filler->Size() == area_end()"
                );
            }
        }
        unused
    }
}

impl ReadOnlySpace {
    pub unsafe fn shrink_pages(&self) {
        BasePage::update_high_water_mark(self.top);
        self.heap().create_filler_object_at(
            self.top,
            self.limit.wrapping_sub(self.top) as i32,
            ClearFreedMemoryMode::new(false),
            optional_2::new(),
        );
        for page in rt::values(self.pages.begin_mut().__i, self.pages.end_mut().__i) {
            rt::dcheck!(BasePage::never_evacuate(&*page));
            let unused = page.shrink_to_high_water_mark();
            self.accounting_stats.decrease_capacity(unused);
            self.account_uncommitted(unused);
        }
        self.m().limit = (*self.pages.back_mut()).area_end();
    }
}

impl SharedReadOnlySpace {
    pub unsafe fn construct_with_artifacts(&self, heap: Ptr<Heap>, artifacts: Ptr<ReadOnlyArtifacts>) {
        self.construct(heap);
        self.accounting_stats.assign(artifacts.accounting_stats());
        self.pages.assign_value(artifacts.pages());
    }
}

impl ReadOnlySpace {
    /// Returns the index within pages. The chunk must be part of this space.
    pub unsafe fn index_of(&self, chunk: Ptr<BasePage>) -> usize {
        for i in 0..self.pages.size() {
            if chunk == (*self.pages.index(i)).cast() {
                return i;
            }
        }
        unreachable!()
    }

    /// Return the index within pages of the newly allocated page.
    pub unsafe fn allocate_next_page(&self) -> usize {
        let page = self.heap.memory_allocator_mut().allocate_read_only_page(self.p(), NULL_ADDRESS);
        self.account_committed(page.size());
        self.pages.push_back_copy(page);
        self.pages.size().wrapping_sub(1)
    }

    pub unsafe fn allocate_next_page_at(&self, pos: usize) -> usize {
        check!(is_aligned_usize_i32(pos, REGULAR_PAGE_SIZE), c"IsAligned(pos, kRegularPageSize)");
        let page = self.heap.memory_allocator_mut().allocate_read_only_page(self.p(), pos);
        if page.is_null() {
            self.heap.fatal_process_out_of_memory(c"ReadOnly allocation failure".p());
        }
        // If this fails we got a wrong page. This means something allocated a page in
        // the shared cage before us, stealing our required page (i.e.,
        // ReadOnlyHeap::set_up was called too late).
        check_eq!(pos, page.chunk_address(), c"pos == page->ChunkAddress()");
        self.account_committed(page.size());
        self.pages.push_back_copy(page);
        self.pages.size().wrapping_sub(1)
    }

    pub unsafe fn initialize_page_for_deserialization(&self, page: Ptr<ReadOnlyPage>, area_size_in_bytes: usize) {
        page.increase_allocated_bytes(area_size_in_bytes);
        self.m().top = page.area_start().wrapping_add(area_size_in_bytes);
        self.m().limit = self.top;
        page.high_water_mark.assign((*page).offset(self.top) as isize);
    }

    pub unsafe fn finalize_space_for_deserialization(&self, sfi_id: i32) {
        // The ReadOnlyRoots table is now initialized. Create fillers, shrink pages,
        // and update accounting stats.
        for page in rt::values(self.pages.begin_mut().__i, self.pages.end_mut().__i) {
            let top = page.chunk_address().wrapping_add(page.high_water_mark.to_value() as usize);
            self.heap().create_filler_object_at(
                top,
                page.area_end().wrapping_sub(top) as i32,
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            page.shrink_to_high_water_mark();
            self.accounting_stats.increase_capacity(page.area_size());
            self.accounting_stats.increase_allocated_bytes(page.allocated_bytes(), page.cast());
        }
        self.heap().isolate().initialize_next_unique_sfi_id(sfi_id as u32);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/read_only_spaces.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
