// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/isolate-group.cc, src/init/isolate-group.h

use crate::include::v8_internal::{PTR_COMPR_CAGE_BASE_ALIGNMENT, PTR_COMPR_CAGE_RESERVATION_SIZE};
use crate::include::v8_platform::{Allocator, PageAllocator, PageAllocatorPermission, PagePermissions};
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::{default_delete, unique_ptr, weak_ptr};
use crate::lib::span::span;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{PageFreeingMode, PageInitializationMode};
use crate::src::base::build_config::{PAGE_SIZE_BITS, REGULAR_PAGE_SIZE};
use crate::src::base::logging::{check, check_eq, check_eq_3, check_not_null, check_null, fatal};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::memory::free;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::globals::{CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, MAXIMAL_TRUSTED_RANGE_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskExecutor;
use crate::src::copies::base::once::call_once_code_range;
use crate::src::copies::lib::memory::{
    make_unique_bounded_page_allocator, make_unique_global_safepoint, make_unique_memory_pool,
    make_unique_optimizing_compile_task_executor, make_unique_read_only_artifacts,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::code_range::CodeRange;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_constants::MemoryChunkConstants;
use crate::src::heap::memory_pool::{MemoryPool, MemoryPoolConfig};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::heap::safepoint::GlobalSafepoint;
use crate::src::heap::trusted_range::TrustedRange;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::sandbox::Sandbox;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::utils::allocation::{
    ReservationParams, VirtualMemoryCage, alloc_zero_filled, get_platform_page_allocator,
    get_platform_virtual_address_space,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetIsolate, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_2, raw_hash_set_2};
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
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
    pub main_isolate: AtomicPtr<Ptr<Isolate>>,
    pub sandbox: Ptr<Sandbox>,
    /// This table is large (512 KB), but few pages of it are ever used. The
    /// constructor doesn't write to it, so that the others take up no memory. All
    /// entries are empty because operator new returns zero-filled memory.
    pub metadata_pointer_table: [BasePageTableEntry; MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE],
    pub trusted_range: TrustedRange,
}
const _: () = assert!(size_of::<BasePageTableEntry>() == (2 * SYSTEM_POINTER_SIZE) as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePageTableEntry {
    /// Not initialized here, see metadata_pointer_table.
    pub metadata: Ptr<BasePage>,
    pub isolate: Ptr<Isolate>,
}

impl BasePageTableEntry {
    /// This indicates that the metadata entry can be read from any isolates
    /// (in essence, for the read-only or shared pages).
    pub const READ_ONLY_OR_SHARED_ENTRY_ISOLATE_SENTINEL: usize = usize::MAX;

    #[inline]
    pub unsafe fn check_if_metadata_accessible_from_isolate(self, isolate: Ptr<Isolate>) {
        if self.isolate == Ptr::new(Self::READ_ONLY_OR_SHARED_ENTRY_ISOLATE_SENTINEL as *mut Isolate) {
            return;
        }
        // This should be a `SBXCHECK_EQ()` which doesn't currently work as we
        // don't allow nesting of DisallowSandboxAccess in AllowSandboxAccess
        // scopes. There's no sandbox access in the condition so this replacement
        // is fine.
        check_eq!(self.isolate, isolate, c"isolate_ == isolate");
    }

    #[inline]
    pub unsafe fn metadata(self) -> Ptr<BasePage> { self.metadata }
}

impl IsolateGroup {
    /// initialize_once_per_process should be called early on to initialize the
    /// process-wide group.
    #[inline]
    pub unsafe fn acquire_default() -> Ptr<Self> { Self::get_default().acquire() }

    /// Return true if we can create additional isolate groups: only the case if
    /// multiple pointer cages were configured in at build-time.
    #[inline]
    pub unsafe fn can_create_new_groups() -> bool { false }

    /// Obtain a fresh reference on the isolate group.
    #[inline]
    pub unsafe fn acquire(&self) -> Ptr<Self> {
        // DCHECK_LT(0, reference_count.load());
        self.reference_count.post_inc(0);
        self.p()
    }

    #[inline]
    pub unsafe fn page_allocator(&self) -> Ptr<PageAllocator> { self.page_allocator }

    #[inline]
    pub unsafe fn read_only_page_allocator(&self) -> Ptr<PageAllocator> {
        if self.read_only_page_allocator.to_bool() {
            return self.read_only_page_allocator.get();
        }
        self.page_allocator
    }

    #[inline]
    pub unsafe fn get_ptr_compr_cage(&self) -> Ptr<VirtualMemoryCage> { self.pointer_compression_cage }

    #[inline]
    pub unsafe fn get_trusted_ptr_compr_cage(&self) -> Ptr<VirtualMemoryCage> { self.trusted_pointer_compression_cage }

    #[inline]
    pub unsafe fn get_ptr_compr_cage_base(&self) -> usize { self.get_ptr_compr_cage().base() }

    #[inline]
    pub unsafe fn get_trusted_ptr_compr_cage_base(&self) -> usize { self.get_trusted_ptr_compr_cage().base() }

    #[inline]
    pub unsafe fn get_code_range(&self) -> Ptr<CodeRange> { self.code_range.get() }

    #[inline]
    pub unsafe fn current() -> Ptr<Self> { Self::get_default() }

    #[inline]
    pub unsafe fn external_ref_table(&self) -> span<usize> { span::from_arr(self.external_ref_table.p()) }

    #[inline]
    pub unsafe fn has_shared_space_isolate(&self) -> bool { !self.shared_space_isolate.is_null() }

    #[inline]
    pub unsafe fn shared_space_isolate(&self) -> Ptr<Isolate> { self.shared_space_isolate }

    #[inline]
    pub unsafe fn init_shared_space_isolate(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(!self.has_shared_space_isolate());
        self.m().shared_space_isolate = isolate;
    }

    #[inline]
    pub unsafe fn global_safepoint(&self) -> Ptr<GlobalSafepoint> { self.global_safepoint.get() }

    #[inline]
    pub unsafe fn shared_read_only_heap(&self) -> Ptr<ReadOnlyHeap> { self.shared_read_only_heap }

    #[inline]
    pub unsafe fn set_shared_read_only_heap(&self, heap: Ptr<ReadOnlyHeap>) { self.m().shared_read_only_heap = heap; }

    #[inline]
    pub unsafe fn read_only_artifacts(&self) -> Ptr<ReadOnlyArtifacts> { self.read_only_artifacts.get() }

    #[inline]
    pub unsafe fn sandbox(&self) -> Ptr<Sandbox> { self.sandbox }

    #[inline]
    pub unsafe fn metadata_pointer_table(&self) -> Ptr<BasePageTableEntry> { self.metadata_pointer_table.p().cast() }

    #[inline]
    pub unsafe fn main_isolate(&self) -> Ptr<Isolate> { self.main_isolate.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn memory_pool(&self) -> Ptr<MemoryPool> { self.memory_pool.get() }

    #[inline]
    pub unsafe fn find_another_isolate_locked(
        &self,
        isolate: Ptr<Isolate>,
        callback: impl Fn(Ptr<Isolate>) + Copy,
    ) -> bool {
        // Holding this mutex while invoking the callback avoids the isolate tearing
        // down in the mean time.
        let _group_guard = rt::scoped(MutexGuard::from_mutex(self.mutex.p()));
        let mut target_isolate: Ptr<Isolate> = Ptr::null();
        // main_isolate can be set nullptr when the IsolateGroup is being
        // destructed.
        let main_ = self.main_isolate.load(MEMORY_ORDER_RELAXED);
        if main_.is_null() {
            return false;
        }
        if main_ != isolate {
            target_isolate = main_;
        } else {
            let begin = raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::begin_mut::<Ptr<Isolate>>(&self.isolates);
            let end = raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::end_mut::<Ptr<Isolate>>(&self.isolates);
            while ne_2(begin.p(), end.p()) {
                let entry = *begin.deref::<Ptr<Isolate>>();
                if entry != isolate {
                    target_isolate = entry;
                    break;
                }
                begin.inc();
            }
        }
        if !target_isolate.is_null() {
            callback(target_isolate);
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn get_default() -> Ptr<Self> { *DEFAULT_ISOLATE_GROUP.p() }

    /// The memory of a group is zero-filled for metadata_pointer_table.
    #[inline]
    pub unsafe fn operator_new(size: usize) -> Ptr<rt::c_void> { alloc_zero_filled(size) }

    #[inline]
    pub unsafe fn operator_delete(memory: Ptr<rt::c_void>) { free(memory); }

    #[cfg(not(feature = "libv8.so"))]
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
        self.m().main_isolate = AtomicPtr::<Ptr<Isolate>>::from_value(Ptr::null());
        self.m().sandbox = Ptr::null();
        self.trusted_range.construct();
    }
}

impl BasePageTableEntry {
    pub unsafe fn set_metadata(&self, metadata: Ptr<BasePage>, isolate: Ptr<Isolate>) {
        self.m().metadata = metadata;
        // Read-only and shared pages can be accessed from any isolate, mark the entry
        // with the sentinel.
        if !metadata.is_null() && (metadata.is_read_only_page() || metadata.is_writable_shared()) {
            self.m().isolate = Ptr::new(Self::READ_ONLY_OR_SHARED_ENTRY_ISOLATE_SENTINEL as *mut Isolate);
            return;
        }
        self.m().isolate = isolate;
    }
}

pub static DEFAULT_ISOLATE_GROUP: rt::Global<Ptr<IsolateGroup>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageReservationParams {
    pub base: ReservationParams,
}

rt::derives!(PtrComprCageReservationParams, base: ReservationParams);

#[cfg(not(feature = "libv8.so"))]
impl PtrComprCageReservationParams {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(ReservationParams) };
        this.page_allocator = get_platform_page_allocator();
        this.reservation_size = PTR_COMPR_CAGE_RESERVATION_SIZE;
        this.base_alignment = PTR_COMPR_CAGE_BASE_ALIGNMENT;
        // Simplify BoundedPageAllocator's life by configuring it to use same page
        // size as the Heap will use (MemoryChunk::kPageSize).
        this.page_size = round_up_usize(1 << PAGE_SIZE_BITS, this.page_allocator.allocate_page_size() as isize);
        this.requested_start_hint =
            round_down_usize(this.page_allocator.get_random_mmap_addr().raw() as usize, this.base_alignment as isize);
        this.permissions = PageAllocatorPermission::NoAccess;
        this.page_initialization_mode = PageInitializationMode::AllocatedPagesCanBeUninitialized;
        this.page_freeing_mode = PageFreeingMode::MakeInaccessible;
        this
    }
}

impl IsolateGroup {
    pub unsafe fn destroy(&self) {
        // DCHECK_EQ(reference_count.load(), 0);
        // DCHECK(isolates.empty());
        // DCHECK_NULL(main_isolate.load(std::memory_order_relaxed));
        if self.memory_pool.to_bool() {
            self.memory_pool.tear_down();
        }
        self.trusted_range.free();
        // Reset before `reservation` for pointer compression but disabled external
        // code space.
        self.code_range.reset::<(), (), (), ()>(Ptr::null());
        rt::dcheck!(self.reservation.is_reserved());
        self.reservation.free();
        self.sandbox.tear_down();
        if !self.process_wide {
            if !self.sandbox.is_null() {
                self.sandbox.destroy();
                rt::operator_delete(self.sandbox.cast::<rt::c_void>());
            }
        }
        self.trusted_range.destroy();
        self.isolates.destroy();
        self.optimizing_compile_task_executor.destroy::<(), (), (), ()>();
        self.global_safepoint.destroy::<(), (), (), ()>();
        self.read_only_artifacts.destroy::<(), (), (), ()>();
        self.mutex.destroy();
        self.code_range.destroy::<(), (), (), ()>();
        self.memory_pool.destroy::<(), (), (), ()>();
        self.reservation.destroy();
        self.read_only_page_allocator.destroy::<(), (), (), ()>();
    }

    #[cfg(not(feature = "libv8.so"))]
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
        as_.dyn_discard_system_pages(start_aligned, discard_len);
        rt::dcheck!(!self.reservation.is_reserved());
        check!(sandbox.is_initialized(), c"sandbox->is_initialized()");
        self.m().process_wide = process_wide;
        let mut params = PtrComprCageReservationParams::new();
        let base = sandbox.address_space().allocate_pages(
            sandbox.base(),
            params.reservation_size,
            params.base_alignment,
            PagePermissions::NoAccess,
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
        let read_only_reservation_start = self.page_allocator.allocate_pages(
            cage_base,
            CONTIGUOUS_READ_ONLY_RESERVATION_SIZE,
            MemoryChunk::get_alignment_for_allocation() as usize,
            PageAllocatorPermission::NoAccess,
        );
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

    pub unsafe fn initialize_once_per_process() {
        check_null!(*DEFAULT_ISOLATE_GROUP.p(), c"(default_isolate_group_) == nullptr");
        let p = Self::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct();
        *DEFAULT_ISOLATE_GROUP.p().m() = p;
        let group = Self::get_default();
        rt::dcheck!(group.page_allocator.is_null());
        group.initialize(true, Sandbox::get_default());
        check_not_null!(group.page_allocator, c"(group->page_allocator_) != nullptr");
        V8HeapCompressionScheme::init_base(group.get_ptr_compr_cage_base());
        TrustedSpaceCompressionScheme::init_base(group.get_trusted_ptr_compr_cage_base());
        // Speculatively set the code cage base to the same value in case jitless
        // mode will be used. Once the process-wide CodeRange instance is created
        // the code cage base will be set accordingly.
        ExternalCodeCompressionScheme::init_base(V8HeapCompressionScheme::base());
    }

    pub unsafe fn tear_down_once_per_process() { Self::release_default(); }

    /// Release a reference on an isolate group, possibly freeing any shared memory
    /// resources.
    pub unsafe fn release(&self) {
        // DCHECK_LT(0, reference_count.load());
        if self.reference_count.dec() == 0 {
            if !self.p().is_null() {
                self.destroy();
                Self::operator_delete(self.p().cast());
            }
        }
    }
}

pub unsafe fn init_code_range_once(
    code_range_member: Ptr<unique_ptr<CodeRange, default_delete<CodeRange>>>,
    page_allocator: Ptr<PageAllocator>,
    requested_size: usize,
    immutable: bool,
) {
    let code_range = rt::operator_new(size_of::<CodeRange>()).cast::<CodeRange>();
    *code_range.m() = rt::zeroed!(CodeRange);
    code_range.construct();
    if !code_range.init_reservation(page_allocator, requested_size, immutable) {
        V8::fatal_process_out_of_memory(
            Ptr::null(),
            c"Failed to reserve virtual memory for CodeRange".p(),
            NO_OOM_DETAILS.p(),
        );
    }
    code_range_member.reset::<(), (), (), ()>(code_range);
    ExternalCodeCompressionScheme::init_base(ExternalCodeCompressionScheme::prepare_cage_base_address(
        code_range.base(),
    ));
}

pub unsafe fn init_code_range_once_plain(
    p0: *mut unique_ptr<CodeRange, default_delete<CodeRange>>,
    p1: *mut PageAllocator,
    p2: usize,
    p3: bool,
) {
    init_code_range_once(Ptr::new(p0), Ptr::new(p1), p2, p3)
}

impl IsolateGroup {
    pub unsafe fn ensure_code_range(&self, requested_size: usize) -> Ptr<CodeRange> {
        call_once_code_range(
            self.init_code_range.p(),
            Some(init_code_range_once_plain),
            self.code_range.p(),
            self.page_allocator,
            requested_size,
            self.process_wide,
        );
        self.code_range.get()
    }

    pub unsafe fn initialize_read_only_artifacts(&self) -> Ptr<ReadOnlyArtifacts> {
        // DCHECK(!read_only_artifacts);
        self.read_only_artifacts
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_read_only_artifacts()).0));
        self.read_only_artifacts.get()
    }

    /// Unlike page_allocator() this one is supposed to be used for allocation
    /// of memory for array backing stores or Wasm memory. When pointer compression
    /// is enabled it allocates memory outside of the pointer compression
    /// cage. When sandbox is enabled, it allocates memory within the sandbox.
    pub unsafe fn get_backing_store_page_allocator(&self) -> weak_ptr<PageAllocator> {
        self.sandbox().page_allocator_weak()
    }

    pub unsafe fn setup_read_only_heap(
        &self,
        isolate: Ptr<Isolate>,
        read_only_snapshot_data: Ptr<SnapshotData>,
        can_rehash: bool,
    ) {
        rt::dcheck!(isolate.isolate_group() == self.p());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        ReadOnlyHeap::set_up(isolate, read_only_snapshot_data, can_rehash);
    }

    pub unsafe fn add_isolate(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(isolate.isolate_group() == self.p());
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let inserted = raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::insert::<Ptr<Isolate>, Ptr<Isolate>, ()>(
            &self.isolates,
            isolate,
        )
        .second;
        check!(inserted, c"inserted");
        if self.main_isolate.load(MEMORY_ORDER_RELAXED).is_null() {
            self.main_isolate.store(isolate, MEMORY_ORDER_RELAXED);
        }
        self.optimizing_compile_task_executor.ensure_started();
        if V8_FLAGS.shared_heap.to_value() {
            if !self.global_safepoint.to_bool() {
                self.global_safepoint
                    .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_global_safepoint(self.p())).0));
            }
            if self.has_shared_space_isolate() {
                isolate.m().owns_shareable_data = false;
            } else {
                self.init_shared_space_isolate(isolate);
                isolate.m().is_shared_space_isolate = true;
                rt::dcheck!(isolate.owns_shareable_data);
            }
        }
    }

    pub unsafe fn remove_isolate(&self, isolate: Ptr<Isolate>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        if raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::size(&self.isolates) == 1 {
            self.read_only_artifacts.reset::<(), (), (), ()>(Ptr::null());
            self.optimizing_compile_task_executor.stop();
            // We are removing the last isolate from the group. If this group has a
            // shared heap, the last isolate has to be the shared space isolate.
            rt::dcheck!(self.has_shared_space_isolate() == isolate.is_shared_space_isolate());
            if isolate.is_shared_space_isolate() {
                check_eq!(isolate, self.shared_space_isolate, c"isolate == shared_space_isolate_");
                self.m().shared_space_isolate = Ptr::null();
            }
        } else {
            // The shared space isolate needs to be removed last.
            rt::dcheck!(!isolate.is_shared_space_isolate());
        }
        check_eq_3!(
            raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::erase::<
                Ptr<Isolate>,
                Ptr<Isolate>,
                HashEqHash<Ptr<Isolate>>,
            >(&self.isolates, isolate.p()),
            1,
            c"isolates_.erase(isolate) == 1"
        );
        if self.main_isolate.load(MEMORY_ORDER_RELAXED) == isolate {
            self.main_isolate.store(
                if raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::empty(&self.isolates) {
                    Ptr::null()
                } else {
                    *raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::begin_mut::<Ptr<Isolate>>(&self.isolates)
                        .deref::<Ptr<Isolate>>()
                },
                MEMORY_ORDER_RELAXED,
            );
        }
    }

    pub unsafe fn get_isolate_count(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<Isolate>>>::size(&self.isolates)
    }

    /// Create a new isolate group, allocating a fresh pointer cage if pointer
    /// compression is enabled.  If new groups cannot be created in this build
    /// configuration, abort.
    ///
    /// The pointer cage for isolates in this group will be released when the
    /// group's refcount drops to zero.  The group's initial refcount is 1.
    pub unsafe fn make() -> Ptr<Self> {
        if !Self::can_create_new_groups() {
            fatal!(
                c"Creation of new isolate groups requires enabling multiple pointer compression cages at build-time"
            );
        }
        let group = Self::operator_new(size_of::<Self>()).cast::<Self>();
        group.construct();
        let sandbox = Sandbox::make(V8::get_current_platform(), get_platform_virtual_address_space());
        group.initialize(false, sandbox);
        check_not_null!(group.page_allocator, c"(group->page_allocator_) != nullptr");
        // We need to set this early, because it is needed while initializing the
        // external reference table, eg. in the js_dispatch_table_address and
        // code_pointer_table_address functions.  This is also done in
        // IsolateGroup::initialize_once_per_process for the single-IsolateGroup
        // configurations.
        ExternalReferenceTable::initialize_once_per_isolate_group(group.external_ref_table());
        group
    }

    /// Only used for testing.
    pub unsafe fn release_default() {
        let group = Self::get_default();
        check_eq!(group.reference_count.load(MEMORY_ORDER_SEQ_CST), 1, c"group->reference_count_.load() == 1");
        check!(!group.has_shared_space_isolate(), c"!group->has_shared_space_isolate()");
        group.release();
        *DEFAULT_ISOLATE_GROUP.p().m() = Ptr::null();
    }

    pub unsafe fn get_in_sandbox_allocator(&self) -> Ptr<Allocator> { self.sandbox.in_sandbox_allocator() }

    pub unsafe fn optimizing_compile_task_executor(&self) -> Ptr<OptimizingCompileTaskExecutor> {
        self.optimizing_compile_task_executor.get()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/init/isolate_group.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
