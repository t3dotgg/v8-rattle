// Copyright 2023 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/scheduler_loop_quarantine.h

use crate::lib::atomic::{__atomic_base, atomic};
use crate::lib::third_party::partition_alloc::src::partition_alloc::bucket_lookup::BucketIndexLookup;
use crate::lib::third_party::partition_alloc::src::partition_alloc::internal_allocator_forward::InternalAllocator;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc_base::rand_util::InsecureRandomGenerator;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_lock::Lock;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_root::PartitionRoot;
use crate::lib::third_party::partition_alloc::src::partition_alloc::slot_start::SlotStart;
use crate::lib::vector::vector;
use crate::opaque::ThreadCache;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerLoopQuarantineConfig {
    /// Capacity for a branch in bytes.
    pub branch_capacity_in_bytes: usize,
    /// Leak quarantined allocations at exit.
    pub leak_on_destruction: bool,
    pub enable_quarantine: bool,
    pub enable_task_controlled_purge: bool,
    pub pause_in_between_tasks: bool,
    pub exclude_non_ipc_tasks: bool,
    pub capacity_unlimited: bool,
    /// Accepts allocations up to this bucket size. If the given number does not
    /// match bucket size, it is rounded up to next bucket size.
    pub max_quarantine_size: usize,
    /// Upper bound for the zapped region in bytes. If an object's usable size
    /// exceeds this value, only the first `zap_max` bytes are zapped.
    pub zap_max: usize,
    /// When the branch is full, dequarantine enough entries to free up this
    /// percentage of the capacity (in addition to the space needed by the
    /// incoming entry), instead of just enough to fit the incoming entry. This
    /// amortizes the cost of purging over multiple quarantined entries, at the
    /// cost of a lower average quarantine occupancy. Clamped to
    /// `kMaxPurgeHeadroomPercent`.
    pub purge_headroom_percent: usize,
    /// For informational purposes only.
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
            max_quarantine_size: BucketIndexLookup::MAX_BUCKET_SIZE,
            zap_max: BucketIndexLookup::MAX_BUCKET_SIZE,
            purge_headroom_percent: 0,
            branch_name: [0; 32],
        }
    }
}

pub type QuarantineTarget = i32;
pub mod quarantine_target {
    pub const MIRACLE_OBJECTS: i32 = 0;
    pub const SANITIZED_OBJECTS: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerLoopQuarantineRoot {
    pub allocator_root: Ptr<PartitionRoot>,
    /// Stats.
    pub size_in_bytes: atomic<usize, __atomic_base<usize>>,
    /// Number of quarantined entries
    pub count: atomic<usize, __atomic_base<usize>>,
    pub cumulative_count: atomic<usize, __atomic_base<usize>>,
    pub cumulative_size_in_bytes: atomic<usize, __atomic_base<usize>>,
    pub quarantine_miss_count: atomic<usize, __atomic_base<usize>>,
}

/// When set to `thread_bound = true`, the branch is for single-thread use
/// (faster).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerLoopQuarantineBranch<const QUARANTINE_TARGET: i32> {
    pub allocator_root: Ptr<PartitionRoot>,
    pub tcache: Ptr<ThreadCache>,
    pub thread_id: i32,
    pub root: Ptr<SchedulerLoopQuarantineRoot>,
    pub lock: Lock,
    /// Non-cryptographic random number generator.
    /// Thread-unsafe so guarded by `lock`.
    pub random: InsecureRandomGenerator,
    pub enable_quarantine: bool,
    pub leak_on_destruction: bool,
    pub enable_task_controlled_purge: bool,
    pub pause_in_between_tasks: bool,
    pub exclude_non_ipc_tasks: bool,
    pub capacity_unlimited: bool,
    pub task_nesting_depth: i32,
    pub is_outermost_task_mojo_ipc: bool,
    /// See `SchedulerLoopQuarantineConfig::purge_headroom_percent`.
    pub purge_headroom_percent: u8,
    pub largest_bucket_index: u16,
    pub zap_max: usize,
    /// When non-zero, this branch temporarily stops accepting incoming quarantine
    /// requests.
    pub pause_quarantine: i32,
    pub slots: vector<QuarantineSlot<QUARANTINE_TARGET>, InternalAllocator<QuarantineSlot<QUARANTINE_TARGET>>>,
    pub branch_size_in_bytes: usize,
    /// Using `std::atomic` here so that other threads can update this value.
    pub branch_capacity_in_bytes: atomic<usize, __atomic_base<usize>>,
    /// TODO(http://crbug.com/329027914): Implement stack scanning, to be performed
    /// when this value is non-zero.
    ///
    /// Currently, a scanless purge is always performed. However, this value is
    /// still used as a hint to determine safer purge timings for memory
    /// optimization.
    pub disallow_scanless_purge: u32,
    pub unpublished_stats: UnpublishedStats<QUARANTINE_TARGET>,
}

pub type GlobalSchedulerLoopQuarantineBranch = SchedulerLoopQuarantineBranch<{ quarantine_target::MIRACLE_OBJECTS }>;

pub type SanitizedObjectSchedulerLoopQuarantineBranch =
    SchedulerLoopQuarantineBranch<{ quarantine_target::SANITIZED_OBJECTS }>;

/// `slots` hold quarantined entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuarantineSlot<const QUARANTINE_TARGET: i32> {
    pub slot_start: SlotStart,
    /// Record bucket index instead of slot size because look-up from bucket
    /// index to slot size is more lightweight compared to its reverse look-up.
    pub bucket_index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnpublishedStats<const QUARANTINE_TARGET: i32> {
    pub quarantined_count: usize,
    pub quarantined_size_in_bytes: usize,
    pub dequarantined_count: usize,
    pub dequarantined_size_in_bytes: usize,
}
