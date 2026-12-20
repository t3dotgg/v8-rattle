// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/isolate-group.cc, src/init/isolate-group.h
// What libv8.so has in another form than src/init/isolate_group.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, VirtualAddressSpaceVtable};

/// An IsolateGroup allows an API user to control which isolates get allocated
/// together in a shared pointer cage.
///
/// The standard configuration of V8 is to enable pointer compression and to
/// allocate all isolates in a single shared pointer cage
/// (V8_COMPRESS_POINTERS_IN_SHARED_CAGE).  This also enables the sandbox
/// (V8_ENABLE_SANDBOX), of which there can currently be only one per process, as
/// it requires a large part of the virtual address space.
///
/// The standard configuration comes with a limitation, in that the total size of
/// the compressed pointer cage is limited to 4 GB.  Some API users would like
/// pointer compression but also want to avoid the 4 GB limit of the shared
/// pointer cage.  Isolate groups allow users to declare which isolates should be
/// co-located in a single pointer cage.
///
/// Isolate groups are useful only if pointer compression is enabled.  Otherwise,
/// the isolate could just allocate pages from the global system allocator;
/// there's no need to stay within any particular address range.  If pointer
/// compression is disabled, there is just one global isolate group.
///
/// Note that JavaScript objects can only be passed between isolates of the same
/// group.  Ensuring this invariant is the responsibility of the API user.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGroup {
    pub reference_count: atomic<i32, AtomicBaseTrue<i32>>,
    pub page_allocator: *mut PageAllocator,
    pub read_only_page_allocator: unique_ptr<PageAllocator, default_delete<PageAllocator>>,
    pub trusted_pointer_compression_cage: *mut VirtualMemoryCage,
    pub pointer_compression_cage: *mut VirtualMemoryCage,
    pub reservation: VirtualMemoryCage,
    pub memory_pool: unique_ptr<MemoryPool, default_delete<MemoryPool>>,
    pub init_code_range: atomic<u8, AtomicBaseTrue<u8>>,
    pub code_range: unique_ptr<CodeRange, default_delete<CodeRange>>,
    pub external_ref_table: [usize; ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as usize],
    pub process_wide: bool,
    /// Mutex used to synchronize adding and removing of isolates to this group. It
    /// is also used to ensure that ReadOnlyArtifacts creation is only done once.
    pub mutex: Mutex,
    pub read_only_artifacts: unique_ptr<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>,
    pub shared_read_only_heap: *mut ReadOnlyHeap,
    pub shared_space_isolate: *mut Isolate,
    /// Used to track and safepoint all isolates in this isolate group.
    pub global_safepoint: unique_ptr<GlobalSafepoint, default_delete<GlobalSafepoint>>,
    pub optimizing_compile_task_executor:
        unique_ptr<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>,
    /// Set of isolates currently in the IsolateGroup. Guarded by mutex.
    pub isolates: FlatHashSetIsolate,
    /// The first isolate to join the group. However, it will be replaced by
    /// another isolate if that isolate tears down before all other isolates have
    /// left (which can happen when --shared-heap is disabled). Atomic because
    /// main_isolate() is read without holding mutex while remove_isolate() may
    /// reassign it under mutex.
    pub main_isolate: AtomicPtr<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>,
    pub sandbox: *mut Sandbox,
    pub metadata_pointer_table: [BasePageTableEntry; MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE],
    pub trusted_range: TrustedRange,
}

impl IsolateGroup {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).reference_count = atomic::<i32, AtomicBaseTrue<i32>>::from_d(1);
        (*this).page_allocator = std::ptr::null_mut::<PageAllocator>();
        (*this).read_only_page_allocator = unique_ptr::<PageAllocator, default_delete<PageAllocator>>::new();
        (*this).trusted_pointer_compression_cage = std::ptr::null_mut::<VirtualMemoryCage>();
        (*this).pointer_compression_cage = std::ptr::null_mut::<VirtualMemoryCage>();
        VirtualMemoryCage::construct(&raw mut (*this).reservation);
        (*this).memory_pool = unique_ptr::<MemoryPool, default_delete<MemoryPool>>::new();
        (*this).init_code_range = atomic::<u8, AtomicBaseTrue<u8>>::from_d(0);
        (*this).code_range = unique_ptr::<CodeRange, default_delete<CodeRange>>::new();
        (*this).external_ref_table = [0; ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as usize];
        Mutex::construct(&raw mut (*this).mutex);
        (*this).read_only_artifacts = unique_ptr::<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>::new();
        (*this).shared_read_only_heap = std::ptr::null_mut::<ReadOnlyHeap>();
        (*this).shared_space_isolate = std::ptr::null_mut::<Isolate>();
        (*this).global_safepoint = unique_ptr::<GlobalSafepoint, default_delete<GlobalSafepoint>>::new();
        (*this).optimizing_compile_task_executor =
            unique_ptr::<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>::new();
        (*this).isolates = FlatHashSetIsolate::new();
        (*this).main_isolate =
            AtomicPtr::<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>::from_d(std::ptr::null_mut::<Isolate>());
        (*this).sandbox = std::ptr::null_mut::<Sandbox>();
        rt::construct_array(
            &raw mut (*this).metadata_pointer_table as *mut BasePageTableEntry,
            rt::len(&raw const (*this).metadata_pointer_table),
            |e_1| *e_1 = BasePageTableEntry::new(),
        );
        TrustedRange::construct(&raw mut (*this).trusted_range);
    }
}

impl PtrComprCageReservationParams {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(ReservationParams) };
        this.base.page_allocator = get_platform_page_allocator();
        this.base.reservation_size = PTR_COMPR_CAGE_RESERVATION_SIZE;
        this.base.base_alignment = PTR_COMPR_CAGE_BASE_ALIGNMENT;
        // Simplify BoundedPageAllocator's life by configuring it to use same page
        // size as the Heap will use (MemoryChunk::kPageSize).
        this.base.page_size = round_up_usize(
            1 << PAGE_SIZE_BITS,
            ((**(this.base.page_allocator as *const *const PageAllocatorVtable)).allocate_page_size)(
                this.base.page_allocator,
            ) as isize,
        );
        this.base.requested_start_hint = round_down_usize(
            ((**(this.base.page_allocator as *const *const PageAllocatorVtable)).get_random_mmap_addr)(
                this.base.page_allocator,
            ) as usize,
            this.base.base_alignment as isize,
        );
        this.base.permissions = PageAllocatorPermission::NoAccess;
        this.base.page_initialization_mode = PageInitializationMode::AllocatedPagesCanBeUninitialized;
        this.base.page_freeing_mode = PageFreeingMode::MakeInaccessible;
        this
    }
}

impl IsolateGroup {
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).memory_pool.to_bool() {
            MemoryPool::tear_down((*this).memory_pool.arrow());
        }
        VirtualMemoryCage::free(&raw mut (*this).trusted_range.base);
        // Reset before `reservation` for pointer compression but disabled external
        // code space.
        unique_ptr::<CodeRange, default_delete<CodeRange>>::reset_ptr::<(), (), ()>(
            &raw mut (*this).code_range,
            std::ptr::null_mut::<CodeRange>(),
        );
        VirtualMemoryCage::free(&raw mut (*this).reservation);
        Sandbox::tear_down((*this).sandbox);
        if !(*this).process_wide {
            if !(*this).sandbox.is_null() {
                Sandbox::destroy((*this).sandbox);
                rt::operator_delete((*this).sandbox as *mut rt::c_void);
            }
        }
        TrustedRange::destroy(&raw mut (*this).trusted_range);
        FlatHashSetIsolate::destroy(&raw mut (*this).isolates);
        unique_ptr::<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>::destroy_2::<()>(
            &raw mut (*this).optimizing_compile_task_executor,
        );
        unique_ptr::<GlobalSafepoint, default_delete<GlobalSafepoint>>::destroy_2::<()>(
            &raw mut (*this).global_safepoint,
        );
        unique_ptr::<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>::destroy_2::<()>(
            &raw mut (*this).read_only_artifacts,
        );
        Mutex::destroy(&raw mut (*this).mutex);
        unique_ptr::<CodeRange, default_delete<CodeRange>>::destroy::<(), (), ()>(&raw mut (*this).code_range);
        unique_ptr::<MemoryPool, default_delete<MemoryPool>>::destroy_2::<()>(&raw mut (*this).memory_pool);
        VirtualMemoryCage::destroy(&raw mut (*this).reservation);
        unique_ptr::<PageAllocator, default_delete<PageAllocator>>::destroy_page_allocator(
            &raw mut (*this).read_only_page_allocator,
        );
    }

    pub unsafe fn initialize(this: *mut Self, process_wide: bool, sandbox: *mut Sandbox) {
        // metadata_pointer_table is a large array (~512K), which is initially
        // zero-filled and is only partly used at runtime.
        // Tell the OS to reclaim this memory for now and zero-fill on demand if we
        // actually need more of the table.
        let as_ = get_platform_virtual_address_space();
        let page_size = VirtualAddressSpace::page_size(as_);
        let start = &raw mut (*this).metadata_pointer_table as usize;
        let start_aligned = round_up_usize(start, page_size as isize);
        let discard_len = round_down_usize(
            size_of::<[BasePageTableEntry; MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE]>()
                .wrapping_sub(start_aligned.wrapping_sub(start)),
            page_size as isize,
        );
        ((**(as_ as *const *const VirtualAddressSpaceVtable)).discard_system_pages)(as_, start_aligned, discard_len);
        check!(Sandbox::is_initialized(sandbox), c"sandbox->is_initialized()");
        (*this).process_wide = process_wide;
        let mut params = PtrComprCageReservationParams::new();
        let object = Sandbox::address_space(sandbox);
        let base: usize = ((**(object as *const *const VirtualAddressSpaceVtable)).allocate_pages)(
            object,
            Sandbox::base(sandbox),
            params.base.reservation_size,
            params.base.base_alignment,
            PagePermissions::NoAccess as i32,
        );
        check_eq_3!(Sandbox::base(sandbox), base, c"sandbox->base() == base");
        let existing_reservation = AddressRegion::with_address(base, params.base.reservation_size);
        params.base.page_allocator = Sandbox::page_allocator(sandbox);
        if !VirtualMemoryCage::init_reservation(
            &raw mut (*this).reservation,
            &raw const params.base,
            existing_reservation,
        ) {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Failed to reserve virtual memory for process-wide V8 pointer compression cage".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        (*this).page_allocator =
            VirtualMemoryCage::page_allocator(&raw const (*this).reservation) as *mut PageAllocator;
        (*this).pointer_compression_cage = &raw mut (*this).reservation;
        let cage_base = VirtualMemoryCage::base(&raw const (*this).reservation) as *mut rt::c_void;
        let read_only_reservation_start = ((**((*this).page_allocator as *const *const PageAllocatorVtable))
            .allocate_pages)(
            (*this).page_allocator,
            cage_base,
            CONTIGUOUS_READ_ONLY_RESERVATION_SIZE,
            MemoryChunk::get_alignment_for_allocation() as usize,
            PageAllocatorPermission::NoAccess as u32,
        ) as *const rt::c_void;
        let _cmp = cmp_eq_impl_void(read_only_reservation_start, cage_base);
        rt::check!(_cmp, v8_fatal, c"read_only_reservation_start == cage_base");
        unique_ptr::<PageAllocator, default_delete<PageAllocator>>::assign_bounded_page_allocator(
            &raw mut (*this).read_only_page_allocator,
            &mut rt::scoped(make_unique_bounded_page_allocator(
                (*this).page_allocator,
                read_only_reservation_start as usize,
                CONTIGUOUS_READ_ONLY_RESERVATION_SIZE,
                REGULAR_PAGE_SIZE as usize,
                PageInitializationMode::AllocatedPagesCanBeUninitialized,
                PageFreeingMode::MakeInaccessible,
            ))
            .0,
        );
        if !TrustedRange::init_reservation(&raw mut (*this).trusted_range, MAXIMAL_TRUSTED_RANGE_SIZE) {
            V8::fatal_process_out_of_memory(
                std::ptr::null_mut::<Isolate>(),
                c"Failed to reserve virtual memory for TrustedRange".as_ptr(),
                NO_OOM_DETAILS.p(),
            );
        }
        (*this).trusted_pointer_compression_cage = &raw mut (*this).trusted_range as *mut VirtualMemoryCage;
        (*this).sandbox = sandbox;
        unique_ptr::<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>::assign_move_unique_ptr(&raw mut (*this).optimizing_compile_task_executor, &mut rt::scoped(make_unique_2::<OptimizingCompileTaskExecutor>()).0);
        if V8_FLAGS.memory_pool.to_bool() {
            unique_ptr::<MemoryPool, default_delete<MemoryPool>>::assign_move_unique_ptr(
                &raw mut (*this).memory_pool,
                &mut rt::scoped(make_unique_7::<Self, MemoryPoolConfig, MemoryPool>(
                    this,
                    MemoryPoolConfig {
                        single_threaded: V8_FLAGS.single_threaded.to_bool(),
                        share_memory_on_teardown: V8_FLAGS.memory_pool_share_memory_on_teardown.to_bool(),
                        trace_gc_nvp: V8_FLAGS.trace_gc_nvp.to_bool(),
                        max_large_page_pool_size: V8_FLAGS.max_large_page_pool_size.to_usize(),
                        timeout_in_sec: V8_FLAGS.memory_pool_timeout.to_usize(),
                    },
                ))
                .0,
            );
        }
    }
}
