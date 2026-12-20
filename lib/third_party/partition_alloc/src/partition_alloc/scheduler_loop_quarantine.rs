// Copyright 2023 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/scheduler_loop_quarantine.h

use crate::lib::__atomic::atomic::atomic_usize;
use crate::lib::third_party::partition_alloc::src::partition_alloc::bucket_lookup::BucketIndexLookup;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc_base::rand_util::InsecureRandomGenerator;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_lock::Lock;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_root::PartitionRoot;
use crate::lib::third_party::partition_alloc::src::partition_alloc::slot_start::SlotStart;
use crate::opaque::ThreadCache;
use crate::src::d8::copies::lib::__vector::vector::{vector_QuarantineSlot_629a, vector_QuarantineSlot_c04c};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerLoopQuarantineConfig {
    // Capacity for a branch in bytes.
    pub branch_capacity_in_bytes: usize,
    // Leak quarantined allocations at exit.
    pub leak_on_destruction: bool,
    pub enable_quarantine: bool,
    pub enable_task_controlled_purge: bool,
    pub pause_in_between_tasks: bool,
    pub exclude_non_ipc_tasks: bool,
    pub capacity_unlimited: bool,
    // Accepts allocations up to this bucket size. If the given number does not
    // match bucket size, it is rounded up to next bucket size.
    pub max_quarantine_size: usize,
    // Upper bound for the zapped region in bytes. If an object's usable size
    // exceeds this value, only the first `zap_max` bytes are zapped.
    pub zap_max: usize,
    // When the branch is full, dequarantine enough entries to free up this
    // percentage of the capacity (in addition to the space needed by the
    // incoming entry), instead of just enough to fit the incoming entry. This
    // amortizes the cost of purging over multiple quarantined entries, at the
    // cost of a lower average quarantine occupancy. Clamped to
    // `kMaxPurgeHeadroomPercent`.
    pub purge_headroom_percent: usize,
    // For informational purposes only.
    pub branch_name: [i8; 32],
}

impl SchedulerLoopQuarantineConfig {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            branch_capacity_in_bytes: 0,
            leak_on_destruction: false,
            enable_quarantine: false,
            enable_task_controlled_purge: false,
            pause_in_between_tasks: false,
            exclude_non_ipc_tasks: false,
            capacity_unlimited: false,
            max_quarantine_size: BucketIndexLookup::kMaxBucketSize,
            zap_max: BucketIndexLookup::kMaxBucketSize,
            purge_headroom_percent: 0,
            branch_name: [0; 32],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerLoopQuarantineRoot {
    pub allocator_root_: *mut PartitionRoot,
    // Stats.
    pub size_in_bytes_: atomic_usize,
    pub count_: atomic_usize,
    pub cumulative_count_: atomic_usize,
    pub cumulative_size_in_bytes_: atomic_usize,
    pub quarantine_miss_count_: atomic_usize,
}

// When set to `thread_bound = true`, the branch is for single-thread use
// (faster).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSchedulerLoopQuarantineBranch {
    pub allocator_root_: *mut PartitionRoot,
    pub tcache_: *mut ThreadCache,
    pub thread_id_: i32,
    pub root_: *mut SchedulerLoopQuarantineRoot,
    pub lock_: Lock,
    // Non-cryptographic random number generator.
    // Thread-unsafe so guarded by `lock_`.
    pub random_: InsecureRandomGenerator,
    pub enable_quarantine_: bool,
    pub leak_on_destruction_: bool,
    pub enable_task_controlled_purge_: bool,
    pub pause_in_between_tasks_: bool,
    pub exclude_non_ipc_tasks_: bool,
    pub capacity_unlimited_: bool,
    pub task_nesting_depth_: i32,
    pub is_outermost_task_mojo_ipc_: bool,
    // See `SchedulerLoopQuarantineConfig::purge_headroom_percent`.
    pub purge_headroom_percent_: u8,
    pub largest_bucket_index_: u16,
    pub zap_max_: usize,
    // When non-zero, this branch temporarily stops accepting incoming quarantine
    // requests.
    pub pause_quarantine_: i32,
    pub slots_: vector_QuarantineSlot_629a,
    pub branch_size_in_bytes_: usize,
    // Using `std::atomic` here so that other threads can update this value.
    pub branch_capacity_in_bytes_: atomic_usize,
    // TODO(http://crbug.com/329027914): Implement stack scanning, to be performed
    // when this value is non-zero.
    //
    // Currently, a scanless purge is always performed. However, this value is
    // still used as a hint to determine safer purge timings for memory
    // optimization.
    pub disallow_scanless_purge_: u32,
    pub unpublished_stats_: GlobalSchedulerLoopQuarantineBranch_UnpublishedStats,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizedObjectSchedulerLoopQuarantineBranch {
    pub allocator_root_: *mut PartitionRoot,
    pub tcache_: *mut ThreadCache,
    pub thread_id_: i32,
    pub root_: *mut SchedulerLoopQuarantineRoot,
    pub lock_: Lock,
    // Non-cryptographic random number generator.
    // Thread-unsafe so guarded by `lock_`.
    pub random_: InsecureRandomGenerator,
    pub enable_quarantine_: bool,
    pub leak_on_destruction_: bool,
    pub enable_task_controlled_purge_: bool,
    pub pause_in_between_tasks_: bool,
    pub exclude_non_ipc_tasks_: bool,
    pub capacity_unlimited_: bool,
    pub task_nesting_depth_: i32,
    pub is_outermost_task_mojo_ipc_: bool,
    // See `SchedulerLoopQuarantineConfig::purge_headroom_percent`.
    pub purge_headroom_percent_: u8,
    pub largest_bucket_index_: u16,
    pub zap_max_: usize,
    // When non-zero, this branch temporarily stops accepting incoming quarantine
    // requests.
    pub pause_quarantine_: i32,
    pub slots_: vector_QuarantineSlot_c04c,
    pub branch_size_in_bytes_: usize,
    // Using `std::atomic` here so that other threads can update this value.
    pub branch_capacity_in_bytes_: atomic_usize,
    // TODO(http://crbug.com/329027914): Implement stack scanning, to be performed
    // when this value is non-zero.
    //
    // Currently, a scanless purge is always performed. However, this value is
    // still used as a hint to determine safer purge timings for memory
    // optimization.
    pub disallow_scanless_purge_: u32,
    pub unpublished_stats_: SanitizedObjectSchedulerLoopQuarantineBranch_UnpublishedStats,
}

// `slots_` hold quarantined entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSchedulerLoopQuarantineBranch_QuarantineSlot {
    pub slot_start: SlotStart,
    // Record bucket index instead of slot size because look-up from bucket
    // index to slot size is more lightweight compared to its reverse look-up.
    pub bucket_index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizedObjectSchedulerLoopQuarantineBranch_QuarantineSlot {
    pub slot_start: SlotStart,
    // Record bucket index instead of slot size because look-up from bucket
    // index to slot size is more lightweight compared to its reverse look-up.
    pub bucket_index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalSchedulerLoopQuarantineBranch_UnpublishedStats {
    pub quarantined_count: usize,
    pub quarantined_size_in_bytes: usize,
    pub dequarantined_count: usize,
    pub dequarantined_size_in_bytes: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SanitizedObjectSchedulerLoopQuarantineBranch_UnpublishedStats {
    pub quarantined_count: usize,
    pub quarantined_size_in_bytes: usize,
    pub dequarantined_count: usize,
    pub dequarantined_size_in_bytes: usize,
}
