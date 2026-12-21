// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-config.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CollectionType {
    Minor,
    Major,
}

/// Specifies how free memory should be returned to the system.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FreeMemoryHandling {
    /// Do not discard or decommit free memory.
    RetainMemory,
    /// Return memory to the system as much as possible:
    /// - Discard free address ranges as they are found, if supported by the
    ///   current build configuration (see can_discard_memory()).
    /// - Decommit pooled pages at the end of a sweep cycle.
    ReleaseMemory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingConfig {
    pub collection_type: CollectionType,
    pub stack_state: EmbedderStackState,
    pub marking_type: HeapMarkingType,
    pub is_forced_gc: IsForcedGC,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsForcedGC {
    NotForced,
    Forced,
}

impl MarkingConfig {
    #[inline]
    pub unsafe fn default() -> Self {
        Self {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::MayContainHeapPointers,
            marking_type: HeapMarkingType::Incremental,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepingConfig {
    pub sweeping_type: HeapSweepingType,
    pub compactable_space_handling: CompactableSpaceHandling,
    pub free_memory_handling: FreeMemoryHandling,
}

impl SweepingConfig {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
            compactable_space_handling: CompactableSpaceHandling::Sweep,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
        }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompactableSpaceHandling {
    Sweep,
    Ignore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCConfig {
    pub collection_type: CollectionType,
    pub stack_state: EmbedderStackState,
    pub marking_type: HeapMarkingType,
    pub sweeping_type: HeapSweepingType,
    pub free_memory_handling: FreeMemoryHandling,
    pub is_forced_gc: IsForcedGC,
}

impl GCConfig {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::MayContainHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }

    #[inline]
    pub unsafe fn conservative_atomic_config() -> Self {
        Self {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::MayContainHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }

    #[inline]
    pub unsafe fn precise_atomic_config() -> Self {
        Self {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }

    #[inline]
    pub unsafe fn conservative_incremental_config() -> Self {
        Self {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::MayContainHeapPointers,
            marking_type: HeapMarkingType::Incremental,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }

    #[inline]
    pub unsafe fn precise_incremental_config() -> Self {
        Self {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Incremental,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }

    #[inline]
    pub unsafe fn precise_incremental_marking_concurrent_sweeping_config() -> Self {
        Self {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Incremental,
            sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }

    #[inline]
    pub unsafe fn precise_concurrent_config() -> Self {
        Self {
            collection_type: CollectionType::Major,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::IncrementalAndConcurrent,
            sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }

    #[inline]
    pub unsafe fn minor_precise_atomic_config() -> Self {
        Self {
            collection_type: CollectionType::Minor,
            stack_state: EmbedderStackState::NoHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }

    #[inline]
    pub unsafe fn minor_conservative_atomic_config() -> Self {
        Self {
            collection_type: CollectionType::Minor,
            stack_state: EmbedderStackState::MayContainHeapPointers,
            marking_type: HeapMarkingType::Atomic,
            sweeping_type: HeapSweepingType::Atomic,
            free_memory_handling: FreeMemoryHandling::RetainMemory,
            is_forced_gc: IsForcedGC::NotForced,
        }
    }
}
