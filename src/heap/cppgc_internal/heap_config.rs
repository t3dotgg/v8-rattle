// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-config.h

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::{Heap_MarkingType, Heap_SweepingType, heap_marking_type, heap_sweeping_type};

pub type CollectionType = u8;
pub mod collection_type {
    pub const kMinor: u8 = 0;
    pub const kMajor: u8 = 1;
}

/// Specifies how free memory should be returned to the system.
pub type FreeMemoryHandling = u8;
pub mod free_memory_handling {
    /// Do not discard or decommit free memory.
    pub const kRetainMemory: u8 = 0;
    /// Return memory to the system as much as possible:
    /// - Discard free address ranges as they are found, if supported by the
    ///   current build configuration (see CanDiscardMemory()).
    /// - Decommit pooled pages at the end of a sweep cycle.
    pub const kReleaseMemory: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingConfig {
    pub collection_type: CollectionType,
    pub stack_state: EmbedderStackState,
    pub marking_type: Heap_MarkingType,
    pub is_forced_gc: MarkingConfig_IsForcedGC,
}

pub type MarkingConfig_IsForcedGC = u8;
pub mod marking_config_is_forced_gc {
    pub const kNotForced: u8 = 0;
    pub const kForced: u8 = 1;
}

impl MarkingConfig {
    #[inline]
    pub unsafe fn Default_() -> Self {
        Self {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kMayContainHeapPointers,
            marking_type: heap_marking_type::kIncremental,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingConfig {
    pub sweeping_type: Heap_SweepingType,
    pub compactable_space_handling: SweepingConfig_CompactableSpaceHandling,
    pub free_memory_handling: FreeMemoryHandling,
}

impl SweepingConfig {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
            compactable_space_handling: sweeping_config_compactable_space_handling::kSweep,
            free_memory_handling: free_memory_handling::kRetainMemory,
        }
    }
}

pub type SweepingConfig_CompactableSpaceHandling = i32;
pub mod sweeping_config_compactable_space_handling {
    pub const kSweep: i32 = 0;
    pub const kIgnore: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCConfig {
    pub collection_type: CollectionType,
    pub stack_state: EmbedderStackState,
    pub marking_type: Heap_MarkingType,
    pub sweeping_type: Heap_SweepingType,
    pub free_memory_handling: FreeMemoryHandling,
    pub is_forced_gc: MarkingConfig_IsForcedGC,
}

impl GCConfig {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kMayContainHeapPointers,
            marking_type: heap_marking_type::kAtomic,
            sweeping_type: heap_sweeping_type::kAtomic,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }

    #[inline]
    pub unsafe fn ConservativeAtomicConfig() -> Self {
        Self {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kMayContainHeapPointers,
            marking_type: heap_marking_type::kAtomic,
            sweeping_type: heap_sweeping_type::kAtomic,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }

    #[inline]
    pub unsafe fn PreciseAtomicConfig() -> Self {
        Self {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kNoHeapPointers,
            marking_type: heap_marking_type::kAtomic,
            sweeping_type: heap_sweeping_type::kAtomic,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }

    #[inline]
    pub unsafe fn ConservativeIncrementalConfig() -> Self {
        Self {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kMayContainHeapPointers,
            marking_type: heap_marking_type::kIncremental,
            sweeping_type: heap_sweeping_type::kAtomic,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }

    #[inline]
    pub unsafe fn PreciseIncrementalConfig() -> Self {
        Self {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kNoHeapPointers,
            marking_type: heap_marking_type::kIncremental,
            sweeping_type: heap_sweeping_type::kAtomic,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }

    #[inline]
    pub unsafe fn PreciseIncrementalMarkingConcurrentSweepingConfig() -> Self {
        Self {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kNoHeapPointers,
            marking_type: heap_marking_type::kIncremental,
            sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }

    #[inline]
    pub unsafe fn PreciseConcurrentConfig() -> Self {
        Self {
            collection_type: collection_type::kMajor,
            stack_state: embedder_stack_state::kNoHeapPointers,
            marking_type: heap_marking_type::kIncrementalAndConcurrent,
            sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }

    #[inline]
    pub unsafe fn MinorPreciseAtomicConfig() -> Self {
        Self {
            collection_type: collection_type::kMinor,
            stack_state: embedder_stack_state::kNoHeapPointers,
            marking_type: heap_marking_type::kAtomic,
            sweeping_type: heap_sweeping_type::kAtomic,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }

    #[inline]
    pub unsafe fn MinorConservativeAtomicConfig() -> Self {
        Self {
            collection_type: collection_type::kMinor,
            stack_state: embedder_stack_state::kMayContainHeapPointers,
            marking_type: heap_marking_type::kAtomic,
            sweeping_type: heap_sweeping_type::kAtomic,
            free_memory_handling: free_memory_handling::kRetainMemory,
            is_forced_gc: marking_config_is_forced_gc::kNotForced,
        }
    }
}
