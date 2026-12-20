// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_root.h

use crate::imports::free_inline;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseTrue, atomic};
use crate::lib::third_party::partition_alloc::src::partition_alloc::bucket_lookup::BucketDistribution;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PoolOffsetLookup;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc_public_constants::pool_handle;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_bucket::PartitionBucket;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_lock::Lock;
use crate::lib::third_party::partition_alloc::src::partition_alloc::reservation_offset_table::ReservationOffsetTable;
use crate::lib::third_party::partition_alloc::src::partition_alloc::scheduler_loop_quarantine::{
    GlobalSchedulerLoopQuarantineBranch, SanitizedObjectSchedulerLoopQuarantineBranch, SchedulerLoopQuarantineConfig,
    SchedulerLoopQuarantineRoot,
};
use crate::lib::third_party::partition_alloc::src::partition_alloc::tagging::{
    TagViolationReportingMode, tag_violation_reporting_mode,
};
use crate::lib::third_party::partition_alloc::src::partition_alloc::thread_cache::INVALID_THREAD_CACHE_INDEX;
use crate::lib::third_party::partition_alloc::src::partition_alloc::thread_isolation::thread_isolation::ThreadIsolationOption;
use crate::opaque::{PartitionDirectMapExtent, PartitionSuperPageExtentEntry, SlotSpanMetadata};

/// Options struct used to configure PartitionRoot and PartitionAllocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionOptions {
    /// Partitions with a thread cache cannot be destroyed.
    pub thread_cache: EnableToggle,
    pub thread_cache_index: usize,
    pub use_cookie_if_supported: EnableToggle,
    pub backup_ref_ptr: EnableToggle,
    pub use_configurable_pool: AllowToggle,
    /// TODO(https://crbug.com/371135823): Remove after the investigation.
    pub backup_ref_ptr_extra_extras_size: usize,
    /// Configuration for the global quarantine branch. Used when a thread local
    /// instance is not available.
    pub scheduler_loop_quarantine_global_config: SchedulerLoopQuarantineConfig,
    /// Configuration for the thread-local quarantine branch. Associated with
    /// each `ThreadCache` instance.
    pub scheduler_loop_quarantine_thread_local_config: SchedulerLoopQuarantineConfig,
    /// Configuration for the AMSC quarantine branch. Used when
    /// `FreeFlags::kSchedulerLoopQuarantineForSanitizedObject` is
    /// specified.
    pub scheduler_loop_quarantine_for_sanitized_object_config: SchedulerLoopQuarantineConfig,
    /// As the name implies, this is not a security measure, as there is no
    /// guarantee that memorys has been zeroed out when handed back to the
    /// application, or when free() returns. This is intended to improve the
    /// compression ratio of freed memory inside partially allocated pages (due to
    /// fragmentation).
    pub eventually_zero_freed_memory: EnableToggle,
    pub memory_tagging: PartitionOptionsStruct,
    pub thread_isolation: ThreadIsolationOption,
    pub tighter_aligned_alloc_bound: EnableToggle,
    /// When enabled, any allocation freed through this partition root is
    /// sanitized (overwritten with a quarantine pattern) and permanently leaked
    /// without returning its slot to the freelist. Cannot be used with
    /// thread_cache or backup_ref_ptr.
    pub intended_leak: EnableToggle,
    pub allow_giga_allocations: AllowToggle,
}

pub type AllowToggle = u8;
pub mod allow_toggle {
    pub const DISALLOWED: u8 = 0;
    pub const ALLOWED: u8 = 1;
}

pub type EnableToggle = u8;
pub mod enable_toggle {
    pub const DISABLED: u8 = 0;
    pub const ENABLED: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionOptionsStruct {
    pub enabled: EnableToggle,
    pub reporting_mode: TagViolationReportingMode,
}

impl PartitionOptions {
    /// Expose the enum arms directly at the level of `PartitionOptions`,
    /// since the variant names are already sufficiently descriptive.
    pub const ALLOWED: AllowToggle = allow_toggle::ALLOWED;

    pub const DISALLOWED: AllowToggle = allow_toggle::DISALLOWED;

    pub const DISABLED: EnableToggle = enable_toggle::DISABLED;

    pub const ENABLED: EnableToggle = enable_toggle::ENABLED;
}

impl PartitionOptionsStruct {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { enabled: PartitionOptions::DISABLED, reporting_mode: tag_violation_reporting_mode::UNDEFINED }
    }
}

impl PartitionOptions {
    /// Marked inline so that the chromium style plugin doesn't complain that a
    /// "complex constructor" has an inline body. This warning is disabled when
    /// the constructor is explicitly marked "inline". Note that this is a false
    /// positive of the plugin, since constexpr implies inline.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).thread_cache = Self::DISABLED;
        (*this).thread_cache_index = INVALID_THREAD_CACHE_INDEX;
        (*this).use_cookie_if_supported = Self::ENABLED;
        (*this).backup_ref_ptr = Self::DISABLED;
        (*this).use_configurable_pool = Self::DISALLOWED;
        (*this).backup_ref_ptr_extra_extras_size = 0;
        (*this).scheduler_loop_quarantine_global_config = SchedulerLoopQuarantineConfig::new();
        (*this).scheduler_loop_quarantine_thread_local_config = SchedulerLoopQuarantineConfig::new();
        (*this).scheduler_loop_quarantine_for_sanitized_object_config = SchedulerLoopQuarantineConfig::new();
        (*this).eventually_zero_freed_memory = Self::DISABLED;
        (*this).memory_tagging = PartitionOptionsStruct::new();
        (*this).thread_isolation = ThreadIsolationOption::new();
        (*this).tighter_aligned_alloc_bound = Self::DISABLED;
        (*this).intended_leak = Self::DISABLED;
        (*this).allow_giga_allocations = Self::DISALLOWED;
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).thread_cache = (*other).thread_cache;
        (*this).thread_cache_index = (*other).thread_cache_index;
        (*this).use_cookie_if_supported = (*other).use_cookie_if_supported;
        (*this).backup_ref_ptr = (*other).backup_ref_ptr;
        (*this).use_configurable_pool = (*other).use_configurable_pool;
        (*this).backup_ref_ptr_extra_extras_size = (*other).backup_ref_ptr_extra_extras_size;
        (*this).scheduler_loop_quarantine_global_config = (*other).scheduler_loop_quarantine_global_config;
        (*this).scheduler_loop_quarantine_thread_local_config = (*other).scheduler_loop_quarantine_thread_local_config;
        (*this).scheduler_loop_quarantine_for_sanitized_object_config =
            (*other).scheduler_loop_quarantine_for_sanitized_object_config;
        (*this).eventually_zero_freed_memory = (*other).eventually_zero_freed_memory;
        (*this).memory_tagging = (*other).memory_tagging;
        (*this).thread_isolation = (*other).thread_isolation;
        (*this).tighter_aligned_alloc_bound = (*other).tighter_aligned_alloc_bound;
        (*this).intended_leak = (*other).intended_leak;
        (*this).allow_giga_allocations = (*other).allow_giga_allocations;
    }
}

/// Never instantiate a PartitionRoot directly, instead use
/// PartitionAllocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionRoot {
    pub settings: PartitionRootSettings,
    /// Not used on the fastest path (thread cache allocations), but on the fast
    /// path of the central allocator.
    pub lock: Lock,
    /// Add last bucket as sentinel.
    pub buckets: array<PartitionBucket, 112>,
    /// All fields below this comment are not accessed on the fast path.
    pub initialized: bool,
    /// Bookkeeping.
    /// - total_size_of_super_pages - total virtual address space for normal
    /// bucket
    ///     super pages
    /// - total_size_of_direct_mapped_pages - total virtual address space for
    ///     direct-map regions
    /// - total_size_of_committed_pages - total committed pages for slots (doesn't
    ///     include metadata, bitmaps (if any), or any data outside or regions
    ///     described in #1 and #2)
    /// Invariant: total_size_of_allocated_bytes <=
    ///            total_size_of_committed_pages <
    ///                total_size_of_super_pages +
    ///                total_size_of_direct_mapped_pages.
    /// Invariant: total_size_of_committed_pages <= max_size_of_committed_pages.
    /// Invariant: total_size_of_allocated_bytes <= max_size_of_allocated_bytes.
    /// Invariant: max_size_of_allocated_bytes <= max_size_of_committed_pages.
    /// Since all operations on the atomic variables have relaxed semantics, we
    /// don't check these invariants with DCHECKs.
    pub total_size_of_committed_pages: atomic<usize, AtomicBaseTrue<usize>>,
    pub max_size_of_committed_pages: atomic<usize, AtomicBaseTrue<usize>>,
    pub total_size_of_super_pages: atomic<usize, AtomicBaseTrue<usize>>,
    pub total_size_of_direct_mapped_pages: atomic<usize, AtomicBaseTrue<usize>>,
    pub total_size_of_allocated_bytes: atomic<usize, AtomicBaseTrue<usize>>,
    pub max_size_of_allocated_bytes: atomic<usize, AtomicBaseTrue<usize>>,
    /// Atomic, because system calls can be made without the lock held.
    pub syscall_count: atomic<usize, AtomicBaseTrue<usize>>,
    pub syscall_total_time_ns: atomic<usize, AtomicBaseTrue<usize>>,
    /// TODO(https://crbug.com/475729821): Remove PDFium reference to this variable
    /// and rename this to `total_size_of_brp_quarantined_bytes`.
    pub total_size_of_brp_quarantined_bytes: atomic<usize, AtomicBaseTrue<usize>>,
    pub total_count_of_brp_quarantined_slots: atomic<usize, AtomicBaseTrue<usize>>,
    pub cumulative_size_of_brp_quarantined_bytes: atomic<usize, AtomicBaseTrue<usize>>,
    pub cumulative_count_of_brp_quarantined_slots: atomic<usize, AtomicBaseTrue<usize>>,
    /// Slot span memory which has been provisioned, and is currently unused as
    /// it's part of an empty SlotSpan. This is not clean memory, since it has
    /// either been used for a memory allocation, and/or contains freelist
    /// entries. But it might have been moved to swap. Note that all this memory
    /// can be decommitted at any time.
    pub empty_slot_spans_dirty_bytes: usize,
    /// Only tolerate up to |total_size_of_committed_pages >>
    /// max_empty_slot_spans_dirty_bytes_shift| dirty bytes in empty slot
    /// spans. That is, the default value of 3 tolerates up to 1/8. Since
    /// |empty_slot_spans_dirty_bytes| is never strictly larger than
    /// total_size_of_committed_pages, setting this to 0 removes the cap. This is
    /// useful to make tests deterministic and easier to reason about.
    pub max_empty_slot_spans_dirty_bytes_shift: i32,
    pub next_super_page: usize,
    pub next_partition_page: usize,
    pub next_partition_page_end: usize,
    pub current_extent: *mut PartitionSuperPageExtentEntry,
    pub first_extent: *mut PartitionSuperPageExtentEntry,
    pub direct_map_list: *mut PartitionDirectMapExtent,
    pub global_empty_slot_span_ring: array<*mut SlotSpanMetadata, 1024>,
    pub global_empty_slot_span_ring_index: i16,
    pub global_empty_slot_span_ring_size: i16,
    /// Integrity check = ~reinterpret_cast<uintptr_t>(this).
    pub inverted_self: usize,
    /// A lock which is hold during thread cache construction.
    /// Any (de)allocation code path should not try to `acquire()` this lock to
    /// prevent deadlocks. Instead, `try_acquire()`.
    pub thread_cache_construction_lock: Lock,
    pub scheduler_loop_quarantine_branch_capacity_in_bytes: usize,
    pub scheduler_loop_quarantine_root: SchedulerLoopQuarantineRoot,
    pub scheduler_loop_quarantine: GlobalSchedulerLoopQuarantineBranch,
    pub scheduler_loop_quarantine_for_sanitized_object: SanitizedObjectSchedulerLoopQuarantineBranch,
    /// Not overriding the global one to only change it for this partition.
    pub now_maybe_overridden_for_testing: Option<unsafe extern "C" fn() -> usize>,
    pub next_root: *mut PartitionRoot,
    pub prev_root: *mut PartitionRoot,
    pub intended_leak_size: atomic<usize, AtomicBaseTrue<usize>>,
    pub total_aligned_alloc_wasted_bytes: atomic<usize, AtomicBaseTrue<usize>>,
}

/// Root settings accessed on fast paths.
///
/// Careful! PartitionAlloc's performance is sensitive to its layout.  Please
/// put the fast-path objects in the struct below.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct PartitionRootSettings {
    /// It's important to default to the 'neutral' distribution, otherwise a
    /// switch from 'dense' -> 'neutral' would leave some buckets with dirty
    /// memory forever, since no memory would be allocated from these, their
    /// freelist would typically not be empty, making these unreclaimable.
    pub bucket_distribution: BucketDistribution,
    pub with_thread_cache: bool,
    pub intended_leak: bool,
    pub thread_cache_index: usize,
    pub brp_enabled: bool,
    pub pool_handle: pool_handle,
    pub offset_lookup: PoolOffsetLookup,
    pub reservation_offset_table: ReservationOffsetTable,
    pub eventually_zero_freed_memory: bool,
    pub scheduler_loop_quarantine_thread_local_config: SchedulerLoopQuarantineConfig,
    pub thread_isolation: ThreadIsolationOption,
    pub extras_size: u32,
    pub metadata_offset: isize,
    pub use_tighter_aligned_alloc_bound: bool,
    pub allow_giga_allocations: bool,
}

impl PartitionRoot {
    /// Because clients directly invoke free_inline(), temporary keep Free()
    /// PA_ALWAYS_INLINE. Instead, free_inline() is PA_NOINLINE.
    #[inline(always)]
    pub unsafe fn free(this: *mut Self, object: *mut rt::c_void) { free_inline(this, object); }
}
