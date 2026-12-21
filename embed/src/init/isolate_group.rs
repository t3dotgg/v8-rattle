// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/isolate-group.cc, src/init/isolate-group.h
// What libv8.so has in another form than src/init/isolate_group.rs, or alone.

use super::*;
use crate::include::v8_platform::{PageAllocatorVtable, VirtualAddressSpaceVtable};
use crate::lib::atomic::__cxx_atomic_base_impl;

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
    pub reference_count: atomic<i32, __atomic_base<i32>>,
    pub page_allocator: Ptr<PageAllocator>,
    pub read_only_page_allocator: unique_ptr<PageAllocator, default_delete<PageAllocator>>,
    pub trusted_pointer_compression_cage: Ptr<VirtualMemoryCage>,
    pub pointer_compression_cage: Ptr<VirtualMemoryCage>,
    pub reservation: VirtualMemoryCage,
    pub memory_pool: unique_ptr<MemoryPool, default_delete<MemoryPool>>,
    pub init_code_range: atomic<u8, __atomic_base<u8>>,
    pub code_range: unique_ptr<CodeRange, default_delete<CodeRange>>,
    pub external_ref_table: [usize; ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as usize],
    pub process_wide: bool,
    /// Mutex used to synchronize adding and removing of isolates to this group. It
    /// is also used to ensure that ReadOnlyArtifacts creation is only done once.
    pub mutex: Mutex,
    pub read_only_artifacts: unique_ptr<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>,
    pub shared_read_only_heap: Ptr<ReadOnlyHeap>,
    pub shared_space_isolate: Ptr<Isolate>,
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
    pub main_isolate: AtomicPtr<Ptr<Isolate>, __cxx_atomic_base_impl<Ptr<Isolate>>>,
    pub sandbox: Ptr<Sandbox>,
    /// This table is large (512 KB), but few pages of it are ever used. The
    /// constructor doesn't write to it, so that the others take up no memory. All
    /// entries are empty because operator new returns zero-filled memory.
    pub metadata_pointer_table: [BasePageTableEntry; MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE],
    pub trusted_range: TrustedRange,
}

impl IsolateGroup {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().reference_count = atomic::<i32, __atomic_base<i32>>::from_value(1);
        self.m().page_allocator = Ptr::null();
        self.m().read_only_page_allocator = unique_ptr::<PageAllocator, default_delete<PageAllocator>>::new();
        self.m().trusted_pointer_compression_cage = Ptr::null();
        self.m().pointer_compression_cage = Ptr::null();
        self.reservation.construct();
        self.m().memory_pool = unique_ptr::<MemoryPool, default_delete<MemoryPool>>::new();
        self.m().init_code_range = atomic::<u8, __atomic_base<u8>>::from_value(0);
        self.m().code_range = unique_ptr::<CodeRange, default_delete<CodeRange>>::new();
        self.m().external_ref_table = [0; ExternalReferenceTable::SIZE_ISOLATE_INDEPENDENT as usize];
        self.mutex.construct();
        self.m().read_only_artifacts = unique_ptr::<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>::new();
        self.m().shared_read_only_heap = Ptr::null();
        self.m().shared_space_isolate = Ptr::null();
        self.m().global_safepoint = unique_ptr::<GlobalSafepoint, default_delete<GlobalSafepoint>>::new();
        self.m().optimizing_compile_task_executor =
            unique_ptr::<OptimizingCompileTaskExecutor, default_delete<OptimizingCompileTaskExecutor>>::new();
        self.m().isolates = FlatHashSetIsolate::new();
        self.m().main_isolate =
            AtomicPtr::<Ptr<Isolate>, __cxx_atomic_base_impl<Ptr<Isolate>>>::from_value(Ptr::null());
        self.m().sandbox = Ptr::null();
        self.trusted_range.construct();
    }
}

impl PtrComprCageReservationParams {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(ReservationParams) };
        this.page_allocator = get_platform_page_allocator();
        this.reservation_size = PTR_COMPR_CAGE_RESERVATION_SIZE;
        this.base_alignment = PTR_COMPR_CAGE_BASE_ALIGNMENT;
        // Simplify BoundedPageAllocator's life by configuring it to use same page
        // size as the Heap will use (MemoryChunk::kPageSize).
        this.page_size = round_up_usize(
            1 << PAGE_SIZE_BITS,
            ((*this.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).allocate_page_size)(this.page_allocator.raw())
                as isize,
        );
        this.requested_start_hint = round_down_usize(
            Ptr::new(((*this.page_allocator.cast::<Ptr<PageAllocatorVtable>>()).get_random_mmap_addr)(
                this.page_allocator.raw(),
            ))
            .raw() as usize,
            this.base_alignment as isize,
        );
        this.permissions = PageAllocatorPermission::NoAccess;
        this.page_initialization_mode = PageInitializationMode::AllocatedPagesCanBeUninitialized;
        this.page_freeing_mode = PageFreeingMode::MakeInaccessible;
        this
    }
}

impl IsolateGroup {
    pub unsafe fn initialize(&self, process_wide: bool, sandbox: Ptr<Sandbox>) {
        // metadata_pointer_table is a large array (~512K), which is initially
        // zero-filled and is only partly used at runtime.
        // If the allocator had to clear memory for it that was used before, tell
        // the OS to reclaim this memory for now and zero-fill on demand if we
        // actually need more of the table.
        let as_ = get_platform_virtual_address_space();
        let page_size = as_.page_size();
        let start = self.metadata_pointer_table.p().raw() as usize;
        let start_aligned = round_up_usize(start, page_size as isize);
        let discard_len = round_down_usize(
            size_of::<[BasePageTableEntry; MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE]>()
                .wrapping_sub(start_aligned.wrapping_sub(start)),
            page_size as isize,
        );
        ((*as_.cast::<Ptr<VirtualAddressSpaceVtable>>()).discard_system_pages)(as_.raw(), start_aligned, discard_len);
        check!(sandbox.is_initialized(), c"sandbox->is_initialized()");
        self.m().process_wide = process_wide;
        let mut params = PtrComprCageReservationParams::new();
        let object = sandbox.address_space();
        let base: usize = ((*object.cast::<Ptr<VirtualAddressSpaceVtable>>()).allocate_pages)(
            object.raw(),
            sandbox.base(),
            params.reservation_size,
            params.base_alignment,
            PagePermissions::NoAccess as i32,
        );
        check_eq!(sandbox.base(), base, c"sandbox->base() == base");
        let existing_reservation = AddressRegion::with_address(base, params.reservation_size);
        params.page_allocator = sandbox.page_allocator();
        if !self.reservation.init_reservation(params.base.p(), existing_reservation) {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"Failed to reserve virtual memory for process-wide V8 pointer compression cage".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        self.m().page_allocator = self.reservation.page_allocator().cast();
        self.m().pointer_compression_cage = self.reservation.p();
        let cage_base = Ptr::new(self.reservation.base() as *mut rt::c_void);
        let read_only_reservation_start = Ptr::new(((*self.page_allocator.cast::<Ptr<PageAllocatorVtable>>())
            .allocate_pages)(
            self.page_allocator.raw(),
            cage_base.raw(),
            CONTIGUOUS_READ_ONLY_RESERVATION_SIZE,
            MemoryChunk::get_alignment_for_allocation() as usize,
            PageAllocatorPermission::NoAccess as u32,
        ));
        check_eq!(read_only_reservation_start, cage_base, c"read_only_reservation_start == cage_base");
        self.read_only_page_allocator.assign(Ptr::to(
            &mut rt::scoped(make_unique_bounded_page_allocator(
                self.page_allocator,
                read_only_reservation_start.raw() as usize,
                CONTIGUOUS_READ_ONLY_RESERVATION_SIZE,
                REGULAR_PAGE_SIZE as usize,
                PageInitializationMode::AllocatedPagesCanBeUninitialized,
                PageFreeingMode::MakeInaccessible,
            ))
            .0,
        ));
        if !self.trusted_range.init_reservation(MAXIMAL_TRUSTED_RANGE_SIZE) {
            V8::fatal_process_out_of_memory(
                Ptr::null(),
                c"Failed to reserve virtual memory for TrustedRange".p(),
                NO_OOM_DETAILS.p(),
            );
        }
        self.m().trusted_pointer_compression_cage = self.trusted_range.p().cast();
        self.m().sandbox = sandbox;
        self.optimizing_compile_task_executor
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_optimizing_compile_task_executor()).0));
        if V8_FLAGS.memory_pool.to_value() {
            self.memory_pool.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique_memory_pool(
                    self.p(),
                    MemoryPoolConfig {
                        single_threaded: V8_FLAGS.single_threaded.to_value(),
                        share_memory_on_teardown: V8_FLAGS.memory_pool_share_memory_on_teardown.to_value(),
                        trace_gc_nvp: V8_FLAGS.trace_gc_nvp.to_value(),
                        max_large_page_pool_size: V8_FLAGS.max_large_page_pool_size.to_value(),
                        max_zone_pool_size: V8_FLAGS.max_zone_pool_size.to_value(),
                        timeout_in_sec: V8_FLAGS.memory_pool_timeout.to_value(),
                    },
                ))
                .0,
            ));
        }
    }
}
