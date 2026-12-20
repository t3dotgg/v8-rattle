// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-spaces.cc, src/heap/read-only-spaces.h

use crate::include::v8_internal::{ExternalPointerTag, KB, NULL_ADDRESS};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_platform::{PageAllocator, PageAllocatorPermission};
use crate::lib::atomic::{AtomicBaseTrue, AtomicPtr, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{Construct, Delete, NewWith3T, allocator, default_delete, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::vector::vector;
use crate::src::base::build_config::{MINIMUM_OS_PAGE_SIZE, REGULAR_PAGE_SIZE};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    check, check_eq_3, check_implies, check_le, check_not_null, cmp_eq_impl_i32_lhs, cmp_le_impl_i32_lhs, unreachable,
    v8_fatal,
};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::ClearFreedMemoryMode;
use crate::src::common::globals::{AllocationAlignment, AllocationSpace, AllocationType, Executability};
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
use crate::src::init::isolate_group::IsolateGroup;
use crate::src::objects::casting::AllowFromWithPage;
use crate::src::objects::heap_object::{HeapObject, is_free_space_or_filler};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::utils::allocation::{Malloced, VirtualMemory, set_permissions};
use crate::src::utils::utils::print_isolate;

/// Read-only page that can be sealed to protect from any writes after
/// initialization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPage {
    pub base: BasePage,
}

impl ReadOnlyPage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasePage::destroy(this as *mut BasePage); }

    /// Returns the address for a given offset in this page.
    #[inline]
    pub unsafe fn offset_to_address(this: *const Self, offset: usize) -> usize {
        let address_in_page = BasePage::chunk_address(this as *const BasePage).wrapping_add(offset);
        address_in_page
    }

    /// Returns the start area of the page without using area_start() which cannot
    /// return the correct result when the page is remapped multiple times.
    #[inline]
    pub unsafe fn get_area_start(this: *const Self) -> usize {
        BasePage::chunk_address(this as *const BasePage)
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
    pub unsafe fn allow_from(page: *const BasePage) -> bool { BasePage::is_read_only_page(page) }
}

rt::forward!(CastTraitsReadOnlyPage as AllowFromWithPage: allow_from(page: *const BasePage) -> bool = Self::allow_from);

/// -----------------------------------------------------------------------------
/// Artifacts used to construct a new SharedReadOnlySpace
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyArtifacts {
    pub pages: vector<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>,
    pub stats: AllocationStats,
    pub shared_read_only_space: unique_ptr<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>,
    pub read_only_heap: unique_ptr<ReadOnlyHeap, default_delete<ReadOnlyHeap>>,
    pub initial_next_unique_sfi_id: u32,
    pub external_pointer_registry: vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>,
    pub trusted_pointer_registry: vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>,
    pub page_allocator: *mut PageAllocator,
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).pages = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::new();
        AllocationStats::construct(&raw mut (*this).stats);
        (*this).shared_read_only_space = unique_ptr::<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>::new();
        (*this).read_only_heap = unique_ptr::<ReadOnlyHeap, default_delete<ReadOnlyHeap>>::new();
        (*this).initial_next_unique_sfi_id = 0;
        (*this).external_pointer_registry =
            vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::new();
        (*this).trusted_pointer_registry =
            vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::new();
        (*this).page_allocator = std::ptr::null_mut::<PageAllocator>();
    }

    #[inline]
    pub unsafe fn pages(this: *mut Self) -> *mut vector<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>> {
        &raw mut (*this).pages
    }

    #[inline]
    pub unsafe fn accounting_stats(this: *const Self) -> *const AllocationStats { &raw const (*this).stats }

    #[inline]
    pub unsafe fn shared_read_only_space(this: *mut Self) -> *mut SharedReadOnlySpace {
        (*this).shared_read_only_space.get()
    }

    #[inline]
    pub unsafe fn read_only_heap(this: *const Self) -> *mut ReadOnlyHeap { (*this).read_only_heap.get() }

    #[inline]
    pub unsafe fn set_initial_next_unique_sfi_id(this: *mut Self, id: u32) { (*this).initial_next_unique_sfi_id = id; }

    #[inline]
    pub unsafe fn initial_next_unique_sfi_id(this: *const Self) -> u32 { (*this).initial_next_unique_sfi_id }

    #[inline]
    pub unsafe fn set_external_pointer_registry(
        this: *mut Self,
        registry: *mut vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>,
    ) {
        vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::assign_move(
            &raw mut (*this).external_pointer_registry,
            registry,
        );
    }

    #[inline]
    pub unsafe fn external_pointer_registry(
        this: *const Self,
    ) -> *const vector<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>> {
        &raw const (*this).external_pointer_registry
    }

    #[inline]
    pub unsafe fn set_trusted_pointer_registry(
        this: *mut Self,
        registry: *mut vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>,
    ) {
        vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::assign_move(
            &raw mut (*this).trusted_pointer_registry,
            registry,
        );
    }

    #[inline]
    pub unsafe fn trusted_pointer_registry(
        this: *const Self,
    ) -> *const vector<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>> {
        &raw const (*this).trusted_pointer_registry
    }
}

rt::forward!(ReadOnlyArtifacts as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(ExternalPointerRegistryEntry as NewWith3T<u32, usize, ExternalPointerTag, (), ()>: new(handle: u32, value: usize, tag: ExternalPointerTag) -> Self = Self::new);
rt::forward!(TrustedPointerRegistryEntry as NewWith3T<u32, usize, TrustedPointerTag, (), ()>: new(handle: u32, value: usize, tag: TrustedPointerTag) -> Self = Self::new);

/// -----------------------------------------------------------------------------
/// Read Only space for all Immortal Immovable and Immutable objects
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlySpace {
    pub base: BaseSpace,
    pub is_marked_read_only: bool,
    /// Accounting information for this space.
    pub accounting_stats: AllocationStats,
    pub pages: vector<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>,
    pub top: usize,
    pub limit: usize,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SealMode {
    DetachFromHeap,
    DetachFromHeapAndUnregisterMemory,
    DoNotDetachFromHeap,
}

impl ReadOnlySpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ReadOnlySpaceVtable)).delete)(this) }

    #[inline(always)]
    pub unsafe fn dyn_tear_down(this: *mut Self, memory_allocator: *mut MemoryAllocator) {
        ((**(this as *const *const ReadOnlySpaceVtable)).tear_down)(this, memory_allocator)
    }

    #[inline]
    pub unsafe fn writable(this: *const Self) -> bool { !(*this).is_marked_read_only }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { AllocationStats::size(&raw const (*this).accounting_stats) }

    #[inline]
    pub unsafe fn pages(this: *const Self) -> *const vector<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>> {
        &raw const (*this).pages
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        AllocationStats::capacity(&raw const (*this).accounting_stats)
    }

    #[inline]
    pub unsafe fn first_page_address(this: *const Self) -> usize {
        BasePage::chunk_address(*vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::front(
            &raw const (*this).pages,
        ) as *const BasePage)
    }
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
    type_info: std::ptr::null(),
    slots: ReadOnlySpaceVtable {
        committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
        committed_physical_memory: ReadOnlySpace::committed_physical_memory,
        size: ReadOnlySpace::size,
        destroy: ReadOnlySpace::destroy,
        delete: |p0| unsafe {
            ReadOnlySpace::destroy(p0);
            Malloced::operator_delete(p0 as *mut rt::c_void);
        },
        tear_down: ReadOnlySpace::tear_down,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedReadOnlySpace {
    pub base: ReadOnlySpace,
}

impl SharedReadOnlySpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SharedReadOnlySpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReadOnlySpace::destroy(this as *mut ReadOnlySpace); }
}

rt::forward!(SharedReadOnlySpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SharedReadOnlySpace {
    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        ReadOnlySpace::construct(this as *mut ReadOnlySpace, heap);
        (*this).base.base.vptr = rt::table!(SHARED_READ_ONLY_SPACE_VTABLE);
        (*this).base.is_marked_read_only = true;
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
        type_info: std::ptr::null(),
        slots: SharedReadOnlySpaceVtable {
            committed_memory: |p0| unsafe { BaseSpace::committed_memory(p0 as *const BaseSpace) },
            committed_physical_memory: |p0| unsafe {
                ReadOnlySpace::committed_physical_memory(p0 as *const ReadOnlySpace)
            },
            size: |p0| unsafe { ReadOnlySpace::size(p0 as *const ReadOnlySpace) },
            destroy: SharedReadOnlySpace::destroy,
            delete: |p0| unsafe {
                SharedReadOnlySpace::destroy(p0);
                Malloced::operator_delete(p0 as *mut rt::c_void);
            },
            tear_down: SharedReadOnlySpace::tear_down,
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl ReadOnlyArtifacts {
    pub unsafe fn destroy(this: *mut Self) {
        // SharedReadOnlySpace is aware that it doesn't actually own the pages.
        SharedReadOnlySpace::tear_down((*this).shared_read_only_space.arrow(), std::ptr::null_mut::<MemoryAllocator>());
        for metadata in rt::values(
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin_mut(&raw mut (*this).pages).__i,
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end_mut(&raw mut (*this).pages).__i,
        ) {
            let chunk_address = BasePage::chunk_address(metadata as *const BasePage) as *mut rt::c_void;
            let size = round_up_usize(
                BasePage::size(metadata as *const BasePage),
                PageAllocator::allocate_page_size((*this).page_allocator) as isize,
            );
            check!(
                PageAllocator::free_pages((*this).page_allocator, chunk_address, size),
                c"page_allocator_->FreePages(chunk_address, size)"
            );
            if !metadata.is_null() {
                ReadOnlyPage::destroy(metadata);
                rt::operator_delete(metadata as *mut rt::c_void);
            }
        }
        vector::<TrustedPointerRegistryEntry, allocator<TrustedPointerRegistryEntry>>::destroy(
            &raw mut (*this).trusted_pointer_registry,
        );
        vector::<ExternalPointerRegistryEntry, allocator<ExternalPointerRegistryEntry>>::destroy(
            &raw mut (*this).external_pointer_registry,
        );
        unique_ptr::<ReadOnlyHeap, default_delete<ReadOnlyHeap>>::destroy_2::<()>(&raw mut (*this).read_only_heap);
        unique_ptr::<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>::destroy::<(), (), ()>(
            &raw mut (*this).shared_read_only_space,
        );
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::destroy(&raw mut (*this).pages);
    }
}

rt::forward!(ReadOnlyArtifacts as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ReadOnlyArtifacts {
    /// Initialize the ReadOnlyArtifacts from an Isolate that has just been created
    /// either by serialization or by creating the objects directly.
    pub unsafe fn initialize(
        this: *mut Self,
        isolate: *mut Isolate,
        pages: *mut vector<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>,
        stats: *const AllocationStats,
    ) {
        (*this).page_allocator = IsolateGroup::read_only_page_allocator(Isolate::isolate_group(isolate));
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::assign_move(&raw mut (*this).pages, pages);
        AllocationStats::assign(&raw mut (*this).stats, stats);
        unique_ptr::<SharedReadOnlySpace, default_delete<SharedReadOnlySpace>>::assign_move::<(), (), ()>(
            &raw mut (*this).shared_read_only_space,
            &mut rt::scoped(make_unique_shared_read_only_space(Isolate::heap_mut(isolate), this)).0,
        );
    }

    /// This replaces the ReadOnlySpace in the given Heap with a newly constructed
    /// SharedReadOnlySpace that has pages created from the ReadOnlyArtifacts. This
    /// is only called for the first Isolate, where the ReadOnlySpace is created
    /// during the bootstrap process.
    pub unsafe fn reinstall_read_only_space(this: *mut Self, isolate: *mut Isolate) {
        Heap::replace_read_only_space(Isolate::heap_mut(isolate), Self::shared_read_only_space(this));
    }

    pub unsafe fn verify_heap_and_space_relationships(this: *mut Self, isolate: *mut Isolate) {
        // Confirm the Isolate is using the shared ReadOnlyHeap and ReadOnlySpace.
    }

    pub unsafe fn set_read_only_heap(
        this: *mut Self,
        mut read_only_heap: unique_ptr<ReadOnlyHeap, default_delete<ReadOnlyHeap>>,
    ) {
        let _read_only_heap = rt::guard(&raw mut read_only_heap);
        unique_ptr::<ReadOnlyHeap, default_delete<ReadOnlyHeap>>::assign_move_unique_ptr(
            &raw mut (*this).read_only_heap,
            &raw mut read_only_heap,
        );
    }

    pub unsafe fn initialize_checksum(this: *mut Self, read_only_snapshot_data: *mut SnapshotData) {}

    pub unsafe fn verify_checksum(
        this: *mut Self,
        read_only_snapshot_data: *mut SnapshotData,
        read_only_heap_created: bool,
    ) {
    }
}

impl ReadOnlySpace {
    // -----------------------------------------------------------------------------
    // ReadOnlySpace implementation

    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        *(this as *mut BaseSpace) = BaseSpace::new(heap, AllocationSpace::RO_SPACE);
        (*this).base.vptr = rt::table!(READ_ONLY_SPACE_VTABLE);
        (*this).is_marked_read_only = false;
        AllocationStats::construct(&raw mut (*this).accounting_stats);
        (*this).pages = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::new();
        (*this).top = NULL_ADDRESS;
        (*this).limit = NULL_ADDRESS;
    }

    /// Needs to be defined in the cc file to force the vtable to be emitted in
    /// component builds.
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(READ_ONLY_SPACE_VTABLE);
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::destroy(&raw mut (*this).pages);
        BaseSpace::destroy(this as *mut BaseSpace);
    }
}

impl SharedReadOnlySpace {
    pub unsafe fn tear_down(this: *mut Self, memory_allocator: *mut MemoryAllocator) {
        // SharedReadOnlySpaces do not tear down their own pages since they are either
        // freed down by the ReadOnlyArtifacts that contains them.
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::clear(&raw mut (*this).base.pages);
        AllocationStats::clear(&raw mut (*this).base.accounting_stats);
    }
}

impl ReadOnlySpace {
    pub unsafe fn tear_down(this: *mut Self, memory_allocator: *mut MemoryAllocator) {
        for chunk in rt::values(
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin_mut(&raw mut (*this).pages).__i,
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end_mut(&raw mut (*this).pages).__i,
        ) {
            MemoryAllocator::free_read_only_page(memory_allocator, chunk);
        }
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::clear(&raw mut (*this).pages);
        AllocationStats::clear(&raw mut (*this).accounting_stats);
    }

    /// Detach the pages and add them to artifacts for using in creating a
    /// SharedReadOnlySpace. Since the current space no longer has any pages, it
    /// should be replaced straight after this in its Heap.
    pub unsafe fn detach_pages_and_add_to_artifacts(this: *mut Self, artifacts: *mut ReadOnlyArtifacts) {
        let heap = BaseSpace::heap(this as *const BaseSpace);
        // ReadOnlySpace pages are directly shared between all heaps in
        // the isolate group and so must be unregistered from
        // their originating allocator.
        Self::seal(this, SealMode::DetachFromHeapAndUnregisterMemory);
        ReadOnlyArtifacts::initialize(
            artifacts,
            Heap::isolate(heap),
            &raw mut (*this).pages,
            &raw const (*this).accounting_stats,
        );
    }
}

impl ReadOnlyPage {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
    ) {
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_move(t.p(), reservation);
            BasePage::construct(
                this as *mut BasePage,
                heap,
                space,
                chunk_size,
                area_start,
                area_end,
                t.live(),
                Executability::NOT_EXECUTABLE,
            );
        }
        (*this).base.allocated_bytes = 0;
        BasePage::set_never_evacuate(this as *mut BasePage);
        BasePage::set_is_read_only_page(this as *mut BasePage);
    }

    pub unsafe fn initial_flags(this: *const Self) -> Flags<MemoryChunkFlag, usize> {
        let flags = <Flags<MemoryChunkFlag, usize>>::from_flag_memory_chunk_flag(MemoryChunkFlag::NO_FLAGS);
        flags
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Clears any pointers in the header that point out of the page that would
    /// otherwise make the header non-relocatable.
    pub unsafe fn make_header_relocatable_and_mark_as_sealed(this: *mut Self) {
        (*this).base.heap = std::ptr::null_mut::<Heap>();
        AtomicPtr::<*mut BaseSpace>::assign(&raw mut (*this).base.owner, std::ptr::null_mut::<BaseSpace>());
        VirtualMemory::reset(&raw mut (*this).base.reservation);
        BasePage::set_is_sealed_ro_space(this as *mut BasePage);
    }
}

impl ReadOnlySpace {
    pub unsafe fn set_permissions_for_pages(
        this: *mut Self,
        memory_allocator: *mut MemoryAllocator,
        access: PageAllocatorPermission,
    ) {
        let mut begin = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin_mut(&raw mut (*this).pages);
        let end = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end_mut(&raw mut (*this).pages);
        while !eq_wrap_iter::<*mut ReadOnlyPage>(begin, end) {
            let chunk = *begin.deref() as *mut BasePage;
            // Read only pages don't have valid reservation object so we get proper
            // page allocator manually.
            let page_allocator = MemoryAllocator::page_allocator(memory_allocator, AllocationSpace::RO_SPACE);
            check!(
                set_permissions(page_allocator, BasePage::chunk_address(chunk), BasePage::size(chunk), access),
                c"SetPermissions(page_allocator, chunk->ChunkAddress(), chunk->size(), access)"
            );
            __wrap_iter::<*mut *mut ReadOnlyPage>::inc(&raw mut begin);
        }
    }

    /// During boot the free_space_map is created, and afterwards we may need
    /// to write it into the free space nodes that were already created.
    /// After we have booted, we have created a map which represents free space
    /// on the heap.  If there was already a free list then the elements on it
    /// were created with the wrong FreeSpaceMap (normally nullptr), so we need to
    /// fix them.
    pub unsafe fn repair_free_spaces_before_serialization(this: *mut Self) {
        BasePage::update_high_water_mark((*this).top);
        // Each page may have a small free space that is not tracked by a free list.
        // Those free spaces still contain null as their map pointer.
        // Overwrite them with new fillers.
        let mut begin = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin_mut(&raw mut (*this).pages);
        let end_2 = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end_mut(&raw mut (*this).pages);
        while !eq_wrap_iter::<*mut ReadOnlyPage>(begin, end_2) {
            let chunk = *begin.deref() as *mut BasePage;
            let start = BasePage::high_water_mark(chunk);
            let end = BasePage::area_end(chunk);
            // Put a filler object in the gap between the end of the allocated objects
            // and the end of the allocatable area.
            if start < end {
                Heap::create_filler_object_at(
                    BaseSpace::heap(this as *const BaseSpace),
                    start,
                    end.wrapping_sub(start) as i32,
                    ClearFreedMemoryMode::new(false),
                    optional::<AllocationType>::new_allocation_type(),
                );
            }
            __wrap_iter::<*mut *mut ReadOnlyPage>::inc(&raw mut begin);
        }
    }

    pub unsafe fn seal(this: *mut Self, ro_mode: SealMode) {
        Self::free_linear_allocation_area(this);
        (*this).is_marked_read_only = true;
        let memory_allocator = Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace));
        if !matches!(ro_mode, SealMode::DoNotDetachFromHeap) {
            (*this).base.heap = std::ptr::null_mut::<Heap>();
            for ro_page in rt::values(
                vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin_mut(&raw mut (*this).pages).__i,
                vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end_mut(&raw mut (*this).pages).__i,
            ) {
                if matches!(ro_mode, SealMode::DetachFromHeapAndUnregisterMemory) {
                    MemoryAllocator::unregister_read_only_page(memory_allocator, ro_page);
                }
                ReadOnlyPage::make_header_relocatable_and_mark_as_sealed(ro_page);
            }
        }
        Self::set_permissions_for_pages(this, memory_allocator, PageAllocatorPermission::Read);
    }

    pub unsafe fn contains_slow(this: *const Self, addr: usize) -> bool {
        let chunk = MemoryChunk::from_address(addr);
        let mut begin = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin(&raw const (*this).pages);
        let end = vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end(&raw const (*this).pages);
        while !eq_wrap_iter_wrap_iter::<*mut ReadOnlyPage>(begin, end) {
            let metadata = *begin.deref() as *mut BasePage;
            if BasePage::chunk_mut(metadata) == chunk {
                return BasePage::contains(metadata, addr);
            }
            __wrap_iter::<*const *mut ReadOnlyPage>::inc(&raw mut begin);
        }
        false
    }

    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        if !OS::has_lazy_commits() {
            return BaseSpace::committed_memory(this as *const BaseSpace);
        }
        BasePage::update_high_water_mark((*this).top);
        let mut size: usize = 0;
        for chunk in rt::values(
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin(&raw const (*this).pages).__i,
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end(&raw const (*this).pages).__i,
        ) {
            size = size.wrapping_add(BasePage::size(chunk as *const BasePage));
        }
        size
    }

    pub unsafe fn free_linear_allocation_area(this: *mut Self) {
        // Mark the old linear allocation area with a free space map so it can be
        // skipped when scanning the heap.
        if (*this).top == NULL_ADDRESS {
            return;
        }
        Heap::create_filler_object_at(
            BaseSpace::heap(this as *const BaseSpace),
            (*this).top,
            (*this).limit.wrapping_sub((*this).top) as i32,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        BasePage::update_high_water_mark((*this).top);
        (*this).top = NULL_ADDRESS;
        (*this).limit = NULL_ADDRESS;
    }

    /// Ensure the read only space has at least one allocated page
    pub unsafe fn ensure_page(this: *mut Self) {
        if vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::empty(&raw const (*this).pages) {
            Self::ensure_space_for_allocation(this, 1);
        }
        check!(
            !vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::empty(&raw const (*this).pages),
            c"!pages_.empty()"
        );
        // For all configurations where static roots are supported the read only roots
        // are currently allocated in the first page of the cage.
        check_implies!(
            true,
            Isolate::cage_base(Heap::isolate((*this).base.heap))
                == BasePage::chunk_address(*vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::back_mut(
                    &raw mut (*this).pages
                ) as *const BasePage),
            c"V8_STATIC_ROOTS_BOOL implies heap_->isolate()->cage_base() == pages_.back()->ChunkAddress()"
        );
    }

    pub unsafe fn ensure_space_for_allocation(this: *mut Self, size_in_bytes: i32) {
        if (*this).top.wrapping_add(size_in_bytes as usize) <= (*this).limit {
            return;
        }
        Self::free_linear_allocation_area(this);
        let metadata = MemoryAllocator::allocate_read_only_page(
            Heap::memory_allocator_mut(BaseSpace::heap(this as *const BaseSpace)),
            this,
            NULL_ADDRESS,
        );
        check_not_null!(metadata, c"(metadata) != nullptr");
        AllocationStats::increase_capacity(
            &raw mut (*this).accounting_stats,
            BasePage::area_size(metadata as *const BasePage),
        );
        BaseSpace::account_committed(this as *mut BaseSpace, BasePage::size(metadata as *const BasePage));
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::push_back_copy(&raw mut (*this).pages, metadata);
        Heap::create_filler_object_at(
            BaseSpace::heap(this as *const BaseSpace),
            BasePage::area_start(metadata as *const BasePage),
            BasePage::area_size(metadata as *const BasePage) as i32,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        (*this).top = BasePage::area_start(metadata as *const BasePage);
        (*this).limit = BasePage::area_end(metadata as *const BasePage);
    }

    pub unsafe fn allocate_raw_unmappable_allocation(
        this: *mut Self,
        mapped_prefix_in_bytes: i32,
        unmapped_payload_in_bytes: i32,
    ) -> AllocationResult {
        let largest_possible_os_page_size = (64 * KB) as usize;
        const { assert!((64 * KB) as usize >= MINIMUM_OS_PAGE_SIZE as usize) };
        // The unmapped payload should be a multiple of the largest possible OS page
        // size, so that it can always be unmapped.
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(unmapped_payload_in_bytes as usize % largest_possible_os_page_size, 0);
        rt::check!(_cmp, v8_fatal, c"unmapped_payload_in_bytes % kLargestPossibleOSPageSize == 0");
        // The prefix + aligned unmapped payload (i.e. one OS page for the prefix and
        // N pages for the payload) should fit in a single V8 page.
        let _cmp = cmp_le_impl_i32_lhs::<usize>(
            largest_possible_os_page_size.wrapping_add(unmapped_payload_in_bytes as usize),
            REGULAR_PAGE_SIZE,
        );
        rt::check!(_cmp, v8_fatal, c"kLargestPossibleOSPageSize + unmapped_payload_in_bytes <= kRegularPageSize");
        // Check if we can align the unmapped payload to kLargestPossibleOSPageSize
        // without falling off the end of the page.
        let mut rounded_top = round_up_usize(
            (*this).top.wrapping_add(mapped_prefix_in_bytes as usize),
            largest_possible_os_page_size as isize,
        );
        // If we cannot, then ensure space on a new page for the allocation.
        if rounded_top.wrapping_add(unmapped_payload_in_bytes as usize) > (*this).limit {
            Self::ensure_space_for_allocation(
                this,
                (largest_possible_os_page_size as i32).wrapping_add(unmapped_payload_in_bytes),
            );
            rounded_top = round_up_usize(
                (*this).top.wrapping_add(mapped_prefix_in_bytes as usize),
                largest_possible_os_page_size as isize,
            );
        }
        // Now add padding up to the mapped prefix.
        let allocation_start = rounded_top.wrapping_sub(mapped_prefix_in_bytes as usize);
        let filler_size = checked_cast_i32_usize(allocation_start.wrapping_sub((*this).top));
        let filler_address = Self::allocate_raw_unaligned(this, filler_size).to_address();
        Heap::create_filler_object_at(
            BaseSpace::heap(this as *const BaseSpace),
            filler_address,
            filler_size,
            ClearFreedMemoryMode::new(true),
            optional::<AllocationType>::new_allocation_type(),
        );
        check_eq_3!(allocation_start, (*this).top, c"allocation_start == top_");
        check_le!(
            allocation_start
                .wrapping_add(mapped_prefix_in_bytes as usize)
                .wrapping_add(unmapped_payload_in_bytes as usize),
            (*this).limit,
            c"allocation_start + mapped_prefix_in_bytes + unmapped_payload_in_bytes <= limit_"
        );
        // Finally allocate and return the requested size.
        let result = Self::allocate_raw_unaligned(this, mapped_prefix_in_bytes.wrapping_add(unmapped_payload_in_bytes));
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            result.to_address().wrapping_add(mapped_prefix_in_bytes as usize) % largest_possible_os_page_size,
            0,
        );
        rt::check!(_cmp, v8_fatal, c"(result.ToAddress() + mapped_prefix_in_bytes) % kLargestPossibleOSPageSize == 0");
        result
    }

    pub unsafe fn try_allocate_linearly_aligned(
        this: *mut Self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> TaggedHeapObject {
        size_in_bytes = size_in_bytes;
        let current_top = (*this).top;
        let filler_size = MainAllocator::get_fill_to_align(current_top, alignment);
        let new_top = current_top.wrapping_add(filler_size as usize).wrapping_add(size_in_bytes as usize);
        if new_top > (*this).limit {
            return TaggedHeapObject::new();
        }
        // Allocation always occurs in the last chunk for RO_SPACE.
        let chunk = *vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::back_mut(&raw mut (*this).pages)
            as *mut BasePage;
        let allocated_size = filler_size.wrapping_add(size_in_bytes);
        AllocationStats::increase_allocated_bytes(&raw mut (*this).accounting_stats, allocated_size as usize, chunk);
        BasePage::increase_allocated_bytes(chunk, allocated_size as usize);
        (*this).top = new_top;
        if filler_size > 0 {
            return Heap::precede_with_filler(
                BaseSpace::heap(this as *const BaseSpace),
                HeapObject::from_address(current_top),
                filler_size,
            );
        }
        HeapObject::from_address(current_top)
    }

    pub unsafe fn allocate_raw_aligned(
        this: *mut Self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        let mut allocation_size = size_in_bytes;
        let mut object = Self::try_allocate_linearly_aligned(this, allocation_size, alignment);
        if object.is_null() {
            // We don't know exactly how much filler we need to align until space is
            // allocated, so assume the worst case.
            Self::ensure_space_for_allocation(
                this,
                allocation_size.wrapping_add(MainAllocator::get_maximum_fill_to_align(alignment)),
            );
            allocation_size = size_in_bytes;
            object = Self::try_allocate_linearly_aligned(this, size_in_bytes, alignment);
            check!(!object.is_null(), c"!object.is_null()");
        }
        AllocationResult::from_object(object)
    }

    pub unsafe fn allocate_raw_unaligned(this: *mut Self, mut size_in_bytes: i32) -> AllocationResult {
        size_in_bytes = size_in_bytes;
        Self::ensure_space_for_allocation(this, size_in_bytes);
        let current_top = (*this).top;
        let new_top = current_top.wrapping_add(size_in_bytes as usize);
        (*this).top = new_top;
        let object = HeapObject::from_address(current_top);
        // Allocation always occurs in the last chunk for RO_SPACE.
        let chunk = *vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::back_mut(&raw mut (*this).pages)
            as *mut BasePage;
        AllocationStats::increase_allocated_bytes(&raw mut (*this).accounting_stats, size_in_bytes as usize, chunk);
        BasePage::increase_allocated_bytes(chunk, size_in_bytes as usize);
        AllocationResult::from_object(object)
    }

    pub unsafe fn allocate_raw(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> AllocationResult {
        if !matches!(alignment, AllocationAlignment::TaggedAligned) {
            Self::allocate_raw_aligned(this, size_in_bytes, alignment)
        } else {
            Self::allocate_raw_unaligned(this, size_in_bytes)
        }
    }
}

impl ReadOnlyPage {
    pub unsafe fn shrink_to_high_water_mark(this: *mut Self) -> usize {
        // Shrink pages to high water mark. The water mark points either to a filler
        // or the area_end.
        let filler = HeapObject::from_address(BasePage::high_water_mark(this as *const BasePage));
        if filler.address() == BasePage::area_end(this as *const BasePage) {
            return 0;
        }
        check!(is_free_space_or_filler(filler), c"IsFreeSpaceOrFiller(filler)");
        let unused = round_down_usize(
            BasePage::area_end(this as *const BasePage).wrapping_sub(filler.address()),
            MemoryAllocator::get_commit_page_size(),
        );
        if unused > 0 {
            if V8_FLAGS.trace_gc_verbose.to_bool() {
                print_isolate(
                    Heap::isolate(BasePage::heap(this as *const BasePage)) as *mut rt::c_void,
                    c"Shrinking page %p: end %p -> %p\n".as_ptr(),
                    rt::va!(
                        this as *mut rt::c_void,
                        BasePage::area_end(this as *const BasePage) as *mut rt::c_void,
                        BasePage::area_end(this as *const BasePage).wrapping_sub(unused) as *mut rt::c_void
                    ),
                );
            }
            Heap::create_filler_object_at(
                BasePage::heap(this as *const BasePage),
                filler.address(),
                BasePage::area_end(this as *const BasePage).wrapping_sub(filler.address()).wrapping_sub(unused) as i32,
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            MemoryAllocator::partial_free_memory(
                Heap::memory_allocator_mut(BasePage::heap(this as *const BasePage)),
                this as *mut BasePage,
                BasePage::chunk_address(this as *const BasePage)
                    .wrapping_add(BasePage::size(this as *const BasePage))
                    .wrapping_sub(unused),
                unused,
                BasePage::area_end(this as *const BasePage).wrapping_sub(unused),
            );
            if filler.address() != BasePage::area_end(this as *const BasePage) {
                check!(is_free_space_or_filler(filler), c"IsFreeSpaceOrFiller(filler)");
                check_eq_3!(
                    filler.address().wrapping_add(HeapObject::size(filler.arrow()) as usize),
                    BasePage::area_end(this as *const BasePage),
                    c"filler.address() + filler->Size() == area_end()"
                );
            }
        }
        unused
    }
}

impl ReadOnlySpace {
    pub unsafe fn shrink_pages(this: *mut Self) {
        BasePage::update_high_water_mark((*this).top);
        Heap::create_filler_object_at(
            BaseSpace::heap(this as *const BaseSpace),
            (*this).top,
            (*this).limit.wrapping_sub((*this).top) as i32,
            ClearFreedMemoryMode::new(false),
            optional::<AllocationType>::new_allocation_type(),
        );
        for page in rt::values(
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin_mut(&raw mut (*this).pages).__i,
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end_mut(&raw mut (*this).pages).__i,
        ) {
            let unused = ReadOnlyPage::shrink_to_high_water_mark(page);
            AllocationStats::decrease_capacity(&raw mut (*this).accounting_stats, unused);
            BaseSpace::account_uncommitted(this as *mut BaseSpace, unused);
        }
        (*this).limit = BasePage::area_end(*vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::back_mut(
            &raw mut (*this).pages,
        ) as *const BasePage);
    }
}

impl SharedReadOnlySpace {
    pub unsafe fn construct_with_artifacts(this: *mut Self, heap: *mut Heap, artifacts: *mut ReadOnlyArtifacts) {
        Self::construct(this, heap);
        AllocationStats::assign(&raw mut (*this).base.accounting_stats, ReadOnlyArtifacts::accounting_stats(artifacts));
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::assign_x(
            &raw mut (*this).base.pages,
            ReadOnlyArtifacts::pages(artifacts),
        );
    }
}

impl ReadOnlySpace {
    /// Returns the index within pages. The chunk must be part of this space.
    pub unsafe fn index_of(this: *const Self, chunk: *const BasePage) -> usize {
        for i in 0..vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::size(&raw const (*this).pages) {
            if chunk
                == *vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::index(&raw const (*this).pages, i)
                    as *const BasePage
            {
                return i;
            }
        }
        unreachable!()
    }

    /// Return the index within pages of the newly allocated page.
    pub unsafe fn allocate_next_page(this: *mut Self) -> usize {
        let page =
            MemoryAllocator::allocate_read_only_page(Heap::memory_allocator_mut((*this).base.heap), this, NULL_ADDRESS);
        BaseSpace::account_committed(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::push_back_copy(&raw mut (*this).pages, page);
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::size(&raw const (*this).pages).wrapping_sub(1)
    }

    pub unsafe fn allocate_next_page_at(this: *mut Self, pos: usize) -> usize {
        check!(is_aligned_usize_i32(pos, REGULAR_PAGE_SIZE), c"IsAligned(pos, kRegularPageSize)");
        let page = MemoryAllocator::allocate_read_only_page(Heap::memory_allocator_mut((*this).base.heap), this, pos);
        if page.is_null() {
            Heap::fatal_process_out_of_memory((*this).base.heap, c"ReadOnly allocation failure".as_ptr());
        }
        // If this fails we got a wrong page. This means something allocated a page in
        // the shared cage before us, stealing our required page (i.e.,
        // ReadOnlyHeap::SetUp was called too late).
        check_eq_3!(pos, BasePage::chunk_address(page as *const BasePage), c"pos == page->ChunkAddress()");
        BaseSpace::account_committed(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::push_back_copy(&raw mut (*this).pages, page);
        vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::size(&raw const (*this).pages).wrapping_sub(1)
    }

    pub unsafe fn initialize_page_for_deserialization(
        this: *mut Self,
        page: *mut ReadOnlyPage,
        area_size_in_bytes: usize,
    ) {
        BasePage::increase_allocated_bytes(page as *mut BasePage, area_size_in_bytes);
        (*this).top = BasePage::area_start(page as *const BasePage).wrapping_add(area_size_in_bytes);
        (*this).limit = (*this).top;
        atomic::<isize, AtomicBaseTrue<isize>>::assign(
            &raw mut (*page).base.high_water_mark,
            BasePage::offset(page as *const BasePage, (*this).top) as isize,
        );
    }

    pub unsafe fn finalize_space_for_deserialization(this: *mut Self, sfi_id: i32) {
        // The ReadOnlyRoots table is now initialized. Create fillers, shrink pages,
        // and update accounting stats.
        for page in rt::values(
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::begin_mut(&raw mut (*this).pages).__i,
            vector::<*mut ReadOnlyPage, allocator<*mut ReadOnlyPage>>::end_mut(&raw mut (*this).pages).__i,
        ) {
            let top = BasePage::chunk_address(page as *const BasePage).wrapping_add(__atomic_base::<
                isize,
                __cxx_atomic_base_impl<isize>,
            >::to_isize(
                &raw const (*page).base.high_water_mark.base.base,
            ) as usize);
            Heap::create_filler_object_at(
                BaseSpace::heap(this as *const BaseSpace),
                top,
                BasePage::area_end(page as *const BasePage).wrapping_sub(top) as i32,
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            ReadOnlyPage::shrink_to_high_water_mark(page);
            AllocationStats::increase_capacity(
                &raw mut (*this).accounting_stats,
                BasePage::area_size(page as *const BasePage),
            );
            AllocationStats::increase_allocated_bytes(
                &raw mut (*this).accounting_stats,
                BasePage::allocated_bytes(page as *const BasePage),
                page as *const BasePage,
            );
        }
        Isolate::initialize_next_unique_sfi_id(Heap::isolate(BaseSpace::heap(this as *const BaseSpace)), sfi_id as u32);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/read_only_spaces.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
