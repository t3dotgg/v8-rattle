// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/shim/allocator_shim_default_dispatch_to_partition_alloc.h

use crate::imports::configure_partitions;
use crate::lib::third_party::partition_alloc::src::partition_alloc::partition_alloc_base::types::strong_alias::StrongAlias;
use crate::lib::third_party::partition_alloc::src::partition_alloc::scheduler_loop_quarantine::SchedulerLoopQuarantineConfig;
use crate::lib::third_party::partition_alloc::src::partition_alloc::shim::allocator_shim::bucket_distribution;
use crate::lib::third_party::partition_alloc::src::partition_alloc::tagging::{
    TagViolationReportingMode, tag_violation_reporting_mode,
};
use crate::opaque::{EnableBrpTag, EnableMemoryTaggingTag, EnableTighterAlignedAllocBoundTag, EventuallyZeroFreedMemoryTag};

pub const DEFAULT_PARTITION_INDEX: usize = 0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartitionAllocMalloc {
    pub _empty: u8,
}

/// Provide a configure_partitions() helper, to mimic what Chromium uses. This way
/// we're making it more resilient to configure_partitions() interface changes, so
/// that we don't have to modify multiple callers. This is particularly important
/// when callers are in a different repo, like PDFium or Dawn.
/// -----------------------------------------------------------------------------
/// DO NOT MODIFY this signature. This is meant for partition_alloc's embedders
/// only, so that partition_alloc can evolve without breaking them.
/// Chromium/PartitionAlloc are part of the same repo, they must not depend on
/// this function. They should call configure_partitions() directly.
#[inline(always)]
pub unsafe fn configure_partitions_for_testing() {
    let enable_brp = StrongAlias::<EnableBrpTag>::new(true);
    let brp_extra_extras_size: usize = 0;
    // Embedders's tests might benefit from MTE checks. However, this is costly
    // and shouldn't be used in benchmarks.
    let enable_memory_tagging = StrongAlias::<EnableMemoryTaggingTag>::new(false);
    // Since the only user of this function is a test function, we use
    // synchronous reporting mode, if MTE is enabled.
    let memory_tagging_reporting_mode: TagViolationReportingMode =
        if *StrongAlias::<EnableMemoryTaggingTag>::to_bool(&raw const enable_memory_tagging) {
            tag_violation_reporting_mode::SYNCHRONOUS
        } else {
            tag_violation_reporting_mode::DISABLED
        };
    let distribution = bucket_distribution::NEUTRAL;
    let scheduler_loop_quarantine_global_config = SchedulerLoopQuarantineConfig::new();
    let scheduler_loop_quarantine_thread_local_config = SchedulerLoopQuarantineConfig::new();
    let scheduler_loop_quarantine_for_sanitized_object_config = SchedulerLoopQuarantineConfig::new();
    let eventually_zero_freed_memory = StrongAlias::<EventuallyZeroFreedMemoryTag>::new(false);
    let enable_tighter_aligned_alloc_bound = StrongAlias::<EnableTighterAlignedAllocBoundTag>::new(false);
    configure_partitions(
        rt::same_bytes(enable_brp),
        brp_extra_extras_size,
        rt::same_bytes(enable_memory_tagging),
        memory_tagging_reporting_mode,
        distribution,
        scheduler_loop_quarantine_global_config,
        scheduler_loop_quarantine_thread_local_config,
        scheduler_loop_quarantine_for_sanitized_object_config,
        rt::same_bytes(eventually_zero_freed_memory),
        rt::same_bytes(enable_tighter_aligned_alloc_bound),
    );
}
