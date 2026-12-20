// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/isolate-group.cc, src/init/isolate-group.h

use crate::include::v8_internal::{PTR_COMPR_CAGE_BASE_ALIGNMENT, PTR_COMPR_CAGE_RESERVATION_SIZE};
use crate::include::v8_platform::{Allocator, PageAllocator, PageAllocatorPermission, PagePermissions, VirtualAddressSpace};
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicPtr, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl,
    atomic,
};
use crate::lib::memory::{default_delete, make_unique_2, make_unique_3, make_unique_7, unique_ptr, weak_ptr};
use crate::lib::span::span;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::bounded_page_allocator::{PageFreeingMode, PageInitializationMode};
use crate::src::base::build_config::{PAGE_SIZE_BITS, REGULAR_PAGE_SIZE};
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_not_null, check_null, cmp_eq_impl_i32_lhs, cmp_eq_impl_ptr_5, cmp_eq_impl_ptr_6,
    fatal, v8_fatal,
};
use crate::src::base::macros::{round_down_usize, round_up_usize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::common::globals::{CONTIGUOUS_READ_ONLY_RESERVATION_SIZE, MAXIMAL_TRUSTED_RANGE_SIZE, SYSTEM_POINTER_SIZE};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileTaskExecutor;
use crate::src::copies::base::logging::cmp_eq_impl_void;
use crate::src::copies::base::once::call_once_code_range;
use crate::src::copies::lib::memory::{make_unique_bounded_page_allocator, make_unique_global_safepoint};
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
    ReservationParams, VirtualMemoryCage, get_platform_page_allocator, get_platform_virtual_address_space,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetIsolate, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne, raw_hash_set_2, raw_hash_set_iterator};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::bounded_page_allocator::BoundedPageAllocator;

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
    pub main_isolate: AtomicPtr<*mut Isolate>,
    pub sandbox: *mut Sandbox,
    pub metadata_pointer_table: [BasePageTableEntry; MemoryChunkConstants::METADATA_POINTER_TABLE_SIZE],
    pub trusted_range: TrustedRange,
}
const _: () = assert!(size_of::<BasePageTableEntry>() == (2 * SYSTEM_POINTER_SIZE) as usize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePageTableEntry {
    pub metadata: *mut BasePage,
    pub isolate: *mut Isolate,
}

impl BasePageTableEntry {
    /// This indicates that the metadata entry can be read from any isolates
    /// (in essence, for the read-only or shared pages).
    pub const READ_ONLY_OR_SHARED_ENTRY_ISOLATE_SENTINEL: usize = usize::MAX;

    #[inline]
    pub unsafe fn check_if_metadata_accessible_from_isolate(self, isolate: *const Isolate) {
        if self.isolate == Self::READ_ONLY_OR_SHARED_ENTRY_ISOLATE_SENTINEL as *mut Isolate {
            return;
        }
        // This should be a `SBXCHECK_EQ()` which doesn't currently work as we
        // don't allow nesting of DisallowSandboxAccess in AllowSandboxAccess
        // scopes. There's no sandbox access in the condition so this replacement
        // is fine.
        let _cmp = cmp_eq_impl_ptr_6::<Isolate>(self.isolate, isolate);
        rt::check!(_cmp, v8_fatal, c"isolate_ == isolate");
    }

    #[inline]
    pub unsafe fn metadata(self) -> *mut BasePage { self.metadata }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { metadata: std::ptr::null_mut::<BasePage>(), isolate: std::ptr::null_mut::<Isolate>() }
    }
}

impl IsolateGroup {
    /// initialize_once_per_process should be called early on to initialize the
    /// process-wide group.
    #[inline]
    pub unsafe fn acquire_default() -> *mut Self { Self::acquire(Self::get_default()) }

    /// Return true if we can create additional isolate groups: only the case if
    /// multiple pointer cages were configured in at build-time.
    #[inline]
    pub unsafe fn can_create_new_groups() -> bool { false }

    /// Obtain a fresh reference on the isolate group.
    #[inline]
    pub unsafe fn acquire(this: *mut Self) -> *mut Self {
        AtomicBaseTrue::<i32>::post_inc(&raw mut (*this).reference_count.base, 0);
        this
    }

    #[inline]
    pub unsafe fn page_allocator(this: *const Self) -> *mut PageAllocator { (*this).page_allocator }

    #[inline]
    pub unsafe fn read_only_page_allocator(this: *const Self) -> *mut PageAllocator {
        if (*this).read_only_page_allocator.to_bool() {
            return (*this).read_only_page_allocator.get();
        }
        (*this).page_allocator
    }

    #[inline]
    pub unsafe fn get_ptr_compr_cage(this: *const Self) -> *mut VirtualMemoryCage { (*this).pointer_compression_cage }

    #[inline]
    pub unsafe fn get_trusted_ptr_compr_cage(this: *const Self) -> *mut VirtualMemoryCage {
        (*this).trusted_pointer_compression_cage
    }

    #[inline]
    pub unsafe fn get_ptr_compr_cage_base(this: *const Self) -> usize {
        VirtualMemoryCage::base(Self::get_ptr_compr_cage(this))
    }

    #[inline]
    pub unsafe fn get_trusted_ptr_compr_cage_base(this: *const Self) -> usize {
        VirtualMemoryCage::base(Self::get_trusted_ptr_compr_cage(this))
    }

    #[inline]
    pub unsafe fn get_code_range(this: *const Self) -> *mut CodeRange { (*this).code_range.get() }

    #[inline]
    pub unsafe fn current() -> *mut Self { Self::get_default() }

    #[inline]
    pub unsafe fn external_ref_table(this: *mut Self) -> span<usize> {
        <span<usize>>::from_arr::<1578>(&raw mut (*this).external_ref_table)
    }

    #[inline]
    pub unsafe fn has_shared_space_isolate(this: *const Self) -> bool { !(*this).shared_space_isolate.is_null() }

    #[inline]
    pub unsafe fn shared_space_isolate(this: *const Self) -> *mut Isolate { (*this).shared_space_isolate }

    #[inline]
    pub unsafe fn init_shared_space_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).shared_space_isolate = isolate;
    }

    #[inline]
    pub unsafe fn global_safepoint(this: *const Self) -> *mut GlobalSafepoint { (*this).global_safepoint.get() }

    #[inline]
    pub unsafe fn shared_read_only_heap(this: *const Self) -> *mut ReadOnlyHeap { (*this).shared_read_only_heap }

    #[inline]
    pub unsafe fn set_shared_read_only_heap(this: *mut Self, heap: *mut ReadOnlyHeap) {
        (*this).shared_read_only_heap = heap;
    }

    #[inline]
    pub unsafe fn read_only_artifacts(this: *mut Self) -> *mut ReadOnlyArtifacts { (*this).read_only_artifacts.get() }

    #[inline]
    pub unsafe fn sandbox(this: *mut Self) -> *mut Sandbox { (*this).sandbox }

    #[inline]
    pub unsafe fn metadata_pointer_table(this: *mut Self) -> *mut BasePageTableEntry {
        &raw mut (*this).metadata_pointer_table as *mut BasePageTableEntry
    }

    #[inline]
    pub unsafe fn main_isolate(this: *const Self) -> *mut Isolate {
        __atomic_base::<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>::load(
            &raw const (*this).main_isolate.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn memory_pool(this: *const Self) -> *mut MemoryPool { (*this).memory_pool.get() }

    #[inline]
    pub unsafe fn find_another_isolate_locked(
        this: *mut Self,
        isolate: *mut Isolate,
        callback: impl Fn(*mut Isolate) + Copy,
    ) -> bool {
        // Holding this mutex while invoking the callback avoids the isolate tearing
        // down in the mean time.
        let _group_guard = rt::scoped(MutexGuard::from_mutex(&raw mut (*this).mutex));
        let mut target_isolate: *mut Isolate = std::ptr::null_mut::<Isolate>();
        // main_isolate can be set nullptr when the IsolateGroup is being
        // destructed.
        let main_ = __atomic_base::<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>::load(
            &raw const (*this).main_isolate.base,
            MEMORY_ORDER_RELAXED,
        );
        if main_.is_null() {
            return false;
        }
        if main_ != isolate {
            target_isolate = main_;
        } else {
            let mut begin = raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::begin_mut::<*mut Isolate>(
                &raw mut (*this).isolates.base,
            );
            let end = raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::end_mut::<*mut Isolate>(
                &raw mut (*this).isolates.base,
            );
            while ne::<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>(&raw const begin, &raw const end) {
                let entry =
                    *raw_hash_set_iterator::<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>::deref(&raw const begin);
                if entry != isolate {
                    target_isolate = entry;
                    break;
                }
                raw_hash_set_iterator::<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>::inc(&raw mut begin);
            }
        }
        if !target_isolate.is_null() {
            callback(target_isolate);
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn get_default() -> *mut Self { *DEFAULT_ISOLATE_GROUP.p() }

    #[cfg(not(feature = "libv8.so"))]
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
        (*this).main_isolate = AtomicPtr::<*mut Isolate>::from_d(std::ptr::null_mut::<Isolate>());
        (*this).sandbox = std::ptr::null_mut::<Sandbox>();
        rt::construct_array(
            &raw mut (*this).metadata_pointer_table as *mut BasePageTableEntry,
            rt::len(&raw const (*this).metadata_pointer_table),
            |e_1| *e_1 = BasePageTableEntry::new(),
        );
        TrustedRange::construct(&raw mut (*this).trusted_range);
    }
}

impl BasePageTableEntry {
    pub unsafe fn set_metadata(this: *mut Self, metadata: *mut BasePage, isolate: *mut Isolate) {
        (*this).metadata = metadata;
        // Read-only and shared pages can be accessed from any isolate, mark the entry
        // with the sentinel.
        if !metadata.is_null() && (BasePage::is_read_only_page(metadata) || BasePage::is_writable_shared(metadata)) {
            (*this).isolate = Self::READ_ONLY_OR_SHARED_ENTRY_ISOLATE_SENTINEL as *mut Isolate;
            return;
        }
        (*this).isolate = isolate;
    }
}

pub static DEFAULT_ISOLATE_GROUP: rt::Global<*mut IsolateGroup> = rt::Global::new(std::ptr::null_mut::<IsolateGroup>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageReservationParams {
    pub base: ReservationParams,
}

#[cfg(not(feature = "libv8.so"))]
impl PtrComprCageReservationParams {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: rt::room!(ReservationParams) };
        this.base.page_allocator = get_platform_page_allocator();
        this.base.reservation_size = PTR_COMPR_CAGE_RESERVATION_SIZE;
        this.base.base_alignment = PTR_COMPR_CAGE_BASE_ALIGNMENT;
        // Simplify BoundedPageAllocator's life by configuring it to use same page
        // size as the Heap will use (MemoryChunk::kPageSize).
        this.base.page_size =
            round_up_usize(1 << PAGE_SIZE_BITS, PageAllocator::allocate_page_size(this.base.page_allocator) as isize);
        this.base.requested_start_hint = round_down_usize(
            PageAllocator::get_random_mmap_addr(this.base.page_allocator) as usize,
            this.base.base_alignment as isize,
        );
        this.base.permissions = PageAllocatorPermission::NoAccess;
        this.base.page_initialization_mode = PageInitializationMode::AllocatedPagesCanBeUninitialized;
        this.base.page_freeing_mode = PageFreeingMode::MakeInaccessible;
        this
    }
}

impl IsolateGroup {
    #[cfg(not(feature = "libv8.so"))]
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
        unique_ptr::<PageAllocator, default_delete<PageAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).read_only_page_allocator,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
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
        VirtualAddressSpace::dyn_discard_system_pages(as_, start_aligned, discard_len);
        check!(Sandbox::is_initialized(sandbox), c"sandbox->is_initialized()");
        (*this).process_wide = process_wide;
        let mut params = PtrComprCageReservationParams::new();
        let base = VirtualAddressSpace::allocate_pages(
            Sandbox::address_space(sandbox),
            Sandbox::base(sandbox),
            params.base.reservation_size,
            params.base.base_alignment,
            PagePermissions::NoAccess,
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
        let read_only_reservation_start = PageAllocator::allocate_pages(
            (*this).page_allocator,
            cage_base,
            CONTIGUOUS_READ_ONLY_RESERVATION_SIZE,
            MemoryChunk::get_alignment_for_allocation() as usize,
            PageAllocatorPermission::NoAccess,
        ) as *const rt::c_void;
        let _cmp = cmp_eq_impl_void(read_only_reservation_start, cage_base);
        rt::check!(_cmp, v8_fatal, c"read_only_reservation_start == cage_base");
        unique_ptr::<PageAllocator, default_delete<PageAllocator>>::assign::<
            BoundedPageAllocator,
            default_delete<BoundedPageAllocator>,
        >(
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

    pub unsafe fn initialize_once_per_process() {
        check_null!(*DEFAULT_ISOLATE_GROUP.p(), c"(default_isolate_group_) == nullptr");
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        *DEFAULT_ISOLATE_GROUP.p() = p;
        let group = Self::get_default();
        Self::initialize(group, true, Sandbox::get_default());
        check_not_null!((*group).page_allocator, c"(group->page_allocator_) != nullptr");
        V8HeapCompressionScheme::init_base(Self::get_ptr_compr_cage_base(group));
        TrustedSpaceCompressionScheme::init_base(Self::get_trusted_ptr_compr_cage_base(group));
        // Speculatively set the code cage base to the same value in case jitless
        // mode will be used. Once the process-wide CodeRange instance is created
        // the code cage base will be set accordingly.
        ExternalCodeCompressionScheme::init_base(V8HeapCompressionScheme::base());
    }

    pub unsafe fn tear_down_once_per_process() { Self::release_default(); }

    /// Release a reference on an isolate group, possibly freeing any shared memory
    /// resources.
    pub unsafe fn release(this: *mut Self) {
        if AtomicBaseTrue::<i32>::dec(&raw mut (*this).reference_count.base) == 0 {
            if !this.is_null() {
                Self::destroy(this);
                rt::operator_delete(this as *mut rt::c_void);
            }
        }
    }
}

pub unsafe fn init_code_range_once(
    code_range_member: *mut unique_ptr<CodeRange, default_delete<CodeRange>>,
    page_allocator: *mut PageAllocator,
    requested_size: usize,
    immutable: bool,
) {
    let code_range = rt::operator_new(size_of::<CodeRange>()) as *mut CodeRange;
    *code_range = rt::zeroed!(CodeRange);
    CodeRange::construct(code_range);
    if !CodeRange::init_reservation(code_range, page_allocator, requested_size, immutable) {
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
            c"Failed to reserve virtual memory for CodeRange".as_ptr(),
            NO_OOM_DETAILS.p(),
        );
    }
    unique_ptr::<CodeRange, default_delete<CodeRange>>::reset_ptr::<(), (), ()>(code_range_member, code_range);
    ExternalCodeCompressionScheme::init_base(ExternalCodeCompressionScheme::prepare_cage_base_address(
        VirtualMemoryCage::base(code_range as *const VirtualMemoryCage),
    ));
}

impl IsolateGroup {
    pub unsafe fn ensure_code_range(this: *mut Self, requested_size: usize) -> *mut CodeRange {
        call_once_code_range(
            &raw mut (*this).init_code_range,
            Some(init_code_range_once),
            &raw mut (*this).code_range,
            (*this).page_allocator,
            requested_size,
            (*this).process_wide,
        );
        (*this).code_range.get()
    }

    pub unsafe fn initialize_read_only_artifacts(this: *mut Self) -> *mut ReadOnlyArtifacts {
        unique_ptr::<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>::assign_move_unique_ptr(
            &raw mut (*this).read_only_artifacts,
            &mut rt::scoped(make_unique_3::<ReadOnlyArtifacts>()).0,
        );
        (*this).read_only_artifacts.get()
    }

    /// Unlike page_allocator() this one is supposed to be used for allocation
    /// of memory for array backing stores or Wasm memory. When pointer compression
    /// is enabled it allocates memory outside of the pointer compression
    /// cage. When sandbox is enabled, it allocates memory within the sandbox.
    pub unsafe fn get_backing_store_page_allocator(this: *mut Self) -> weak_ptr<PageAllocator> {
        Sandbox::page_allocator_weak(Self::sandbox(this))
    }

    pub unsafe fn setup_read_only_heap(
        this: *mut Self,
        isolate: *mut Isolate,
        read_only_snapshot_data: *mut SnapshotData,
        can_rehash: bool,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        ReadOnlyHeap::set_up(isolate, read_only_snapshot_data, can_rehash);
    }

    pub unsafe fn add_isolate(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let inserted =
            raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::insert(&raw mut (*this).isolates.base, isolate).second;
        check!(inserted, c"inserted");
        if __atomic_base::<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>::load(
            &raw const (*this).main_isolate.base,
            MEMORY_ORDER_RELAXED,
        )
        .is_null()
        {
            __atomic_base::<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>::store(
                &raw mut (*this).main_isolate.base,
                isolate,
                MEMORY_ORDER_RELAXED,
            );
        }
        OptimizingCompileTaskExecutor::ensure_started((*this).optimizing_compile_task_executor.arrow());
        if V8_FLAGS.shared_heap.to_bool() {
            if !(*this).global_safepoint.to_bool() {
                unique_ptr::<GlobalSafepoint, default_delete<GlobalSafepoint>>::assign_move_unique_ptr(
                    &raw mut (*this).global_safepoint,
                    &mut rt::scoped(make_unique_global_safepoint(this)).0,
                );
            }
            if Self::has_shared_space_isolate(this) {
                (*isolate).owns_shareable_data = false;
            } else {
                Self::init_shared_space_isolate(this, isolate);
                (*isolate).is_shared_space_isolate = true;
            }
        }
    }

    pub unsafe fn remove_isolate(this: *mut Self, isolate: *mut Isolate) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::size(&raw const (*this).isolates.base) == 1 {
            unique_ptr::<ReadOnlyArtifacts, default_delete<ReadOnlyArtifacts>>::reset::<()>(
                &raw mut (*this).read_only_artifacts,
                std::ptr::null_mut::<ReadOnlyArtifacts>(),
            );
            OptimizingCompileTaskExecutor::stop((*this).optimizing_compile_task_executor.arrow());
            // We are removing the last isolate from the group. If this group has a
            // shared heap, the last isolate has to be the shared space isolate.
            if Isolate::is_shared_space_isolate(isolate) {
                let _cmp = cmp_eq_impl_ptr_5::<Isolate>(isolate, (*this).shared_space_isolate);
                rt::check!(_cmp, v8_fatal, c"isolate == shared_space_isolate_");
                (*this).shared_space_isolate = std::ptr::null_mut::<Isolate>();
            }
        } else {
            // The shared space isolate needs to be removed last.
        }
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::erase::<
                *mut Isolate,
                *mut Isolate,
                (),
                (),
                HashEqHash<*mut Isolate>,
            >(&raw mut (*this).isolates.base, &raw const isolate),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"isolates_.erase(isolate) == 1");
        if __atomic_base::<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>::load(
            &raw const (*this).main_isolate.base,
            MEMORY_ORDER_RELAXED,
        ) == isolate
        {
            {
                let mut t = rt::room!(raw_hash_set_iterator<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>);
                __atomic_base::<*mut Isolate, __cxx_atomic_base_impl<*mut Isolate>>::store(
                    &raw mut (*this).main_isolate.base,
                    if raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::empty(&raw const (*this).isolates.base) {
                        std::ptr::null_mut::<Isolate>()
                    } else {
                        t = raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::begin_mut::<*mut Isolate>(
                            &raw mut (*this).isolates.base,
                        );
                        *raw_hash_set_iterator::<FlatHashSetPolicy<*mut Isolate>, *mut Isolate>::deref(&raw const t)
                    },
                    MEMORY_ORDER_RELAXED,
                );
            }
        }
    }

    pub unsafe fn get_isolate_count(this: *mut Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        raw_hash_set_2::<FlatHashSetPolicy<*mut Isolate>>::size(&raw const (*this).isolates.base)
    }

    /// Create a new isolate group, allocating a fresh pointer cage if pointer
    /// compression is enabled.  If new groups cannot be created in this build
    /// configuration, abort.
    ///
    /// The pointer cage for isolates in this group will be released when the
    /// group's refcount drops to zero.  The group's initial refcount is 1.
    pub unsafe fn make() -> *mut Self {
        if !Self::can_create_new_groups() {
            fatal!(
                c"Creation of new isolate groups requires enabling multiple pointer compression cages at build-time"
            );
        }
        let group = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(group);
        let sandbox = Sandbox::make(V8::get_current_platform(), get_platform_virtual_address_space());
        Self::initialize(group, false, sandbox);
        check_not_null!((*group).page_allocator, c"(group->page_allocator_) != nullptr");
        // We need to set this early, because it is needed while initializing the
        // external reference table, eg. in the js_dispatch_table_address and
        // code_pointer_table_address functions.  This is also done in
        // IsolateGroup::initialize_once_per_process for the single-IsolateGroup
        // configurations.
        ExternalReferenceTable::initialize_once_per_isolate_group(Self::external_ref_table(group));
        group
    }

    /// Only used for testing.
    pub unsafe fn release_default() {
        let group = Self::get_default();
        check_eq!(
            __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
                &raw const (*group).reference_count.base.base,
                MEMORY_ORDER_SEQ_CST
            ),
            1,
            c"group->reference_count_.load() == 1"
        );
        check!(!Self::has_shared_space_isolate(group), c"!group->has_shared_space_isolate()");
        Self::release(group);
        *DEFAULT_ISOLATE_GROUP.p() = std::ptr::null_mut::<Self>();
    }

    pub unsafe fn get_in_sandbox_allocator(this: *mut Self) -> *mut Allocator {
        Sandbox::in_sandbox_allocator((*this).sandbox)
    }

    pub unsafe fn optimizing_compile_task_executor(this: *mut Self) -> *mut OptimizingCompileTaskExecutor {
        (*this).optimizing_compile_task_executor.get()
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/init/isolate_group.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
