// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/partition_root.h

use crate::imports::FreeInline_1;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::third_party::partition_alloc::src::partition_alloc::bucket_lookup::BucketDistribution;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_address_space::PoolOffsetLookup;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc_public_constants::pool_handle;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_bucket::PartitionBucket;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_lock::Lock;
use crate::lib::third_party::partition_alloc::src::partition_alloc::reservation_offset_table::ReservationOffsetTable;
use crate::lib::third_party::partition_alloc::src::partition_alloc::scheduler_loop_quarantine::{
    SchedulerLoopQuarantineBranch, SchedulerLoopQuarantineConfig, SchedulerLoopQuarantineRoot,
};
use crate::lib::third_party::partition_alloc::src::partition_alloc::tagging::{
    TagViolationReportingMode, tag_violation_reporting_mode,
};
use crate::lib::third_party::partition_alloc::src::partition_alloc::thread_cache::kInvalidThreadCacheIndex;
use crate::lib::third_party::partition_alloc::src::partition_alloc::thread_isolation::thread_isolation::ThreadIsolationOption;
use crate::opaque::{PartitionDirectMapExtent, PartitionSuperPageExtentEntry, SlotSpanMetadata};

/// Options struct used to configure PartitionRoot and PartitionAllocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionOptions {
    /// Partitions with a thread cache cannot be destroyed.
    pub thread_cache: PartitionOptions_EnableToggle,
    pub thread_cache_index: usize,
    pub use_cookie_if_supported: PartitionOptions_EnableToggle,
    pub backup_ref_ptr: PartitionOptions_EnableToggle,
    pub use_configurable_pool: PartitionOptions_AllowToggle,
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
    pub eventually_zero_freed_memory: PartitionOptions_EnableToggle,
    pub memory_tagging: PartitionOptions_Struct,
    pub thread_isolation: ThreadIsolationOption,
    pub tighter_aligned_alloc_bound: PartitionOptions_EnableToggle,
    /// When enabled, any allocation freed through this partition root is
    /// sanitized (overwritten with a quarantine pattern) and permanently leaked
    /// without returning its slot to the freelist. Cannot be used with
    /// thread_cache or backup_ref_ptr.
    pub intended_leak: PartitionOptions_EnableToggle,
    pub allow_giga_allocations: PartitionOptions_AllowToggle,
}

pub type PartitionOptions_AllowToggle = u8;
pub mod partition_options_allow_toggle {
    pub const kDisallowed: u8 = 0;
    pub const kAllowed: u8 = 1;
}

pub type PartitionOptions_EnableToggle = u8;
pub mod partition_options_enable_toggle {
    pub const kDisabled: u8 = 0;
    pub const kEnabled: u8 = 1;
}

impl PartitionOptions {
    /// Expose the enum arms directly at the level of `PartitionOptions`,
    /// since the variant names are already sufficiently descriptive.
    pub const kAllowed: PartitionOptions_AllowToggle = partition_options_allow_toggle::kAllowed;

    pub const kDisallowed: PartitionOptions_AllowToggle = partition_options_allow_toggle::kDisallowed;

    pub const kDisabled: PartitionOptions_EnableToggle = partition_options_enable_toggle::kDisabled;

    pub const kEnabled: PartitionOptions_EnableToggle = partition_options_enable_toggle::kEnabled;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionOptions_Struct {
    pub enabled: PartitionOptions_EnableToggle,
    pub reporting_mode: TagViolationReportingMode,
}

impl PartitionOptions_Struct {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { enabled: PartitionOptions::kDisabled, reporting_mode: tag_violation_reporting_mode::kUndefined }
    }
}

impl PartitionOptions {
    /// Marked inline so that the chromium style plugin doesn't complain that a
    /// "complex constructor" has an inline body. This warning is disabled when
    /// the constructor is explicitly marked "inline". Note that this is a false
    /// positive of the plugin, since constexpr implies inline.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).thread_cache = Self::kDisabled;
        (*this).thread_cache_index = kInvalidThreadCacheIndex;
        (*this).use_cookie_if_supported = Self::kEnabled;
        (*this).backup_ref_ptr = Self::kDisabled;
        (*this).use_configurable_pool = Self::kDisallowed;
        (*this).backup_ref_ptr_extra_extras_size = 0;
        (*this).scheduler_loop_quarantine_global_config = SchedulerLoopQuarantineConfig::new();
        (*this).scheduler_loop_quarantine_thread_local_config = SchedulerLoopQuarantineConfig::new();
        (*this).scheduler_loop_quarantine_for_sanitized_object_config = SchedulerLoopQuarantineConfig::new();
        (*this).eventually_zero_freed_memory = Self::kDisabled;
        (*this).memory_tagging = PartitionOptions_Struct::new();
        (*this).thread_isolation = ThreadIsolationOption::new();
        (*this).tighter_aligned_alloc_bound = Self::kDisabled;
        (*this).intended_leak = Self::kDisabled;
        (*this).allow_giga_allocations = Self::kDisallowed;
    }

    #[inline]
    pub unsafe fn ctor_PartitionOptions_ref(this: *mut Self, other: *const Self) {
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
    pub settings_: PartitionRoot_Settings,
    /// Not used on the fastest path (thread cache allocations), but on the fast
    /// path of the central allocator.
    pub lock_: Lock,
    /// Add last bucket as sentinel.
    pub buckets_: __Cr_array_b7f31<PartitionBucket, 112>,
    /// All fields below this comment are not accessed on the fast path.
    pub initialized_: bool,
    /// Bookkeeping.
    /// - total_size_of_super_pages_ - total virtual address space for normal
    /// bucket
    ///     super pages
    /// - total_size_of_direct_mapped_pages_ - total virtual address space for
    ///     direct-map regions
    /// - total_size_of_committed_pages_ - total committed pages for slots (doesn't
    ///     include metadata, bitmaps (if any), or any data outside or regions
    ///     described in #1 and #2)
    /// Invariant: total_size_of_allocated_bytes_ <=
    ///            total_size_of_committed_pages_ <
    ///                total_size_of_super_pages_ +
    ///                total_size_of_direct_mapped_pages_.
    /// Invariant: total_size_of_committed_pages_ <= max_size_of_committed_pages_.
    /// Invariant: total_size_of_allocated_bytes_ <= max_size_of_allocated_bytes_.
    /// Invariant: max_size_of_allocated_bytes_ <= max_size_of_committed_pages_.
    /// Since all operations on the atomic variables have relaxed semantics, we
    /// don't check these invariants with DCHECKs.
    pub total_size_of_committed_pages_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub max_size_of_committed_pages_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub total_size_of_super_pages_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub total_size_of_direct_mapped_pages_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub total_size_of_allocated_bytes_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub max_size_of_allocated_bytes_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Atomic, because system calls can be made without the lock held.
    pub syscall_count_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub syscall_total_time_ns_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// TODO(https://crbug.com/475729821): Remove PDFium reference to this variable
    /// and rename this to `total_size_of_brp_quarantined_bytes_`.
    pub total_size_of_brp_quarantined_bytes: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub total_count_of_brp_quarantined_slots_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub cumulative_size_of_brp_quarantined_bytes_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub cumulative_count_of_brp_quarantined_slots_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Slot span memory which has been provisioned, and is currently unused as
    /// it's part of an empty SlotSpan. This is not clean memory, since it has
    /// either been used for a memory allocation, and/or contains freelist
    /// entries. But it might have been moved to swap. Note that all this memory
    /// can be decommitted at any time.
    pub empty_slot_spans_dirty_bytes_: usize,
    /// Only tolerate up to |total_size_of_committed_pages_ >>
    /// max_empty_slot_spans_dirty_bytes_shift_| dirty bytes in empty slot
    /// spans. That is, the default value of 3 tolerates up to 1/8. Since
    /// |empty_slot_spans_dirty_bytes_| is never strictly larger than
    /// total_size_of_committed_pages_, setting this to 0 removes the cap. This is
    /// useful to make tests deterministic and easier to reason about.
    pub max_empty_slot_spans_dirty_bytes_shift_: i32,
    pub next_super_page_: usize,
    pub next_partition_page_: usize,
    pub next_partition_page_end_: usize,
    pub current_extent_: *mut PartitionSuperPageExtentEntry,
    pub first_extent_: *mut PartitionSuperPageExtentEntry,
    pub direct_map_list_: *mut PartitionDirectMapExtent,
    pub global_empty_slot_span_ring_: __Cr_array_b7f31<*mut SlotSpanMetadata, 1024>,
    pub global_empty_slot_span_ring_index_: i16,
    pub global_empty_slot_span_ring_size_: i16,
    /// Integrity check = ~reinterpret_cast<uintptr_t>(this).
    pub inverted_self_: usize,
    /// A lock which is hold during thread cache construction.
    /// Any (de)allocation code path should not try to `Acquire()` this lock to
    /// prevent deadlocks. Instead, `TryAcquire()`.
    pub thread_cache_construction_lock_: Lock,
    pub scheduler_loop_quarantine_branch_capacity_in_bytes_: usize,
    pub scheduler_loop_quarantine_root_: SchedulerLoopQuarantineRoot,
    pub scheduler_loop_quarantine_: SchedulerLoopQuarantineBranch<0>,
    pub scheduler_loop_quarantine_for_sanitized_object_: SchedulerLoopQuarantineBranch<1>,
    /// Not overriding the global one to only change it for this partition.
    pub now_maybe_overridden_for_testing_: Option<unsafe extern "C" fn() -> usize>,
    pub next_root: *mut PartitionRoot,
    pub prev_root: *mut PartitionRoot,
    pub intended_leak_size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub total_aligned_alloc_wasted_bytes_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

/// Root settings_ accessed on fast paths.
///
/// Careful! PartitionAlloc's performance is sensitive to its layout.  Please
/// put the fast-path objects in the struct below.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct PartitionRoot_Settings {
    /// It's important to default to the 'neutral' distribution, otherwise a
    /// switch from 'dense' -> 'neutral' would leave some buckets_ with dirty
    /// memory forever, since no memory would be allocated from these, their
    /// freelist would typically not be empty, making these unreclaimable.
    pub bucket_distribution: BucketDistribution,
    pub with_thread_cache: bool,
    pub intended_leak: bool,
    pub thread_cache_index: usize,
    pub brp_enabled_: bool,
    pub pool_handle: pool_handle,
    pub offset_lookup: PoolOffsetLookup,
    pub reservation_offset_table: ReservationOffsetTable,
    pub eventually_zero_freed_memory: bool,
    pub scheduler_loop_quarantine_thread_local_config: SchedulerLoopQuarantineConfig,
    pub thread_isolation: ThreadIsolationOption,
    pub extras_size: u32,
    pub metadata_offset_: isize,
    pub use_tighter_aligned_alloc_bound: bool,
    pub allow_giga_allocations: bool,
}

impl PartitionRoot {
    /// Because clients directly invoke FreeInline(), temporary keep Free()
    /// PA_ALWAYS_INLINE. Instead, FreeInline() is PA_NOINLINE.
    #[inline(always)]
    pub unsafe fn Free_1(this: *mut Self, object: *mut rt::c_void) { FreeInline_1(this, object); }
}
