// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-statistics.h

use crate::include::v8_maybe::{Destroy, New, NewWithZone};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::Construct;
use crate::src::heap::memory_pool::ConstructMove;

/// `HeapStatistics` contains memory consumption and utilization statistics for a
/// cppgc heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatistics {
    /// Overall committed amount of memory for the heap.
    pub committed_size_bytes: usize,
    /// Resident amount of memory held by the heap.
    pub resident_size_bytes: usize,
    /// Amount of memory actually used on the heap.
    pub used_size_bytes: usize,
    /// Memory retained in the page pool, not used directly by the heap.
    pub pooled_memory_size_bytes: usize,
    /// Detail level of this HeapStatistics.
    pub detail_level: DetailLevel,
    /// Statistics for each of the spaces in the heap. Filled only when
    /// `detail_level` is `DetailLevel::Detailed`.
    pub space_stats: vector<SpaceStatistics, allocator<SpaceStatistics>>,
    /// Vector of `cppgc::GarbageCollected` type names.
    pub type_names: vector<string, allocator<string>>,
}

impl HeapStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            committed_size_bytes: 0,
            resident_size_bytes: 0,
            used_size_bytes: 0,
            pooled_memory_size_bytes: 0,
            detail_level: DetailLevel::Brief,
            space_stats: vector::<SpaceStatistics, allocator<SpaceStatistics>>::new(),
            type_names: vector::<string, allocator<string>>::new(),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).committed_size_bytes = (*other).committed_size_bytes;
        (*this).resident_size_bytes = (*other).resident_size_bytes;
        (*this).used_size_bytes = (*other).used_size_bytes;
        (*this).pooled_memory_size_bytes = (*other).pooled_memory_size_bytes;
        (*this).detail_level = (*other).detail_level;
        vector::<SpaceStatistics, allocator<SpaceStatistics>>::assign_move_move(
            &raw mut (*this).space_stats,
            &raw mut (*other).space_stats,
        );
        vector::<string, allocator<string>>::assign_move_move(
            &raw mut (*this).type_names,
            &raw mut (*other).type_names,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).type_names);
        vector::<SpaceStatistics, allocator<SpaceStatistics>>::destroy_2(&raw mut (*this).space_stats);
    }
}

/// Specifies the detail level of the heap statistics. Brief statistics contain
/// only the top-level allocated and used memory statistics for the entire
/// heap. Detailed statistics also contain a break down per space and page, as
/// well as freelist statistics and object type histograms. Note that used
/// memory reported by brief statistics and detailed statistics might differ
/// slightly.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DetailLevel {
    Brief,
    Detailed,
}

/// Object statistics for a single type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsEntry {
    /// Number of allocated bytes.
    pub allocated_bytes: usize,
    /// Number of allocated objects.
    pub object_count: usize,
}

/// Page granularity statistics. For each page the statistics record the
/// allocated memory size and overall used memory size for the page.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageStatistics {
    /// Overall committed amount of memory for the page.
    pub committed_size_bytes: usize,
    /// Resident amount of memory held by the page.
    pub resident_size_bytes: usize,
    /// Amount of memory actually used on the page.
    pub used_size_bytes: usize,
    /// Statistics for object allocated on the page. If an object provides a
    /// name by inheriting from NameProvider, its name will be recorded in the
    /// statistics. Other objects, without an explicit name, are merged under a
    /// single type unless the CPPGC_SUPPORTS_OBJECT_NAME build flag is enabled.
    pub object_statistics: vector<ObjectStatsEntry, allocator<ObjectStatsEntry>>,
}

/// Statistics of the freelist (used only in non-large object spaces). For
/// each bucket in the freelist the statistics record the bucket size, the
/// number of freelist entries in the bucket, and the overall allocated memory
/// consumed by these freelist entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListStatistics {
    /// bucket sizes in the freelist.
    pub bucket_size: vector<usize, allocator<usize>>,
    /// number of freelist entries per bucket.
    pub free_count: vector<usize, allocator<usize>>,
    /// memory size consumed by freelist entries per size.
    pub free_size: vector<usize, allocator<usize>>,
}

/// Space granularity statistics. For each space the statistics record the
/// space name, the amount of allocated memory and overall used memory for the
/// space. The statistics also contain statistics for each of the space's
/// pages, its freelist and the objects allocated on the space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceStatistics {
    /// The space name
    pub name: string,
    /// Overall committed amount of memory for the heap.
    pub committed_size_bytes: usize,
    /// Resident amount of memory held by the heap.
    pub resident_size_bytes: usize,
    /// Amount of memory actually used on the space.
    pub used_size_bytes: usize,
    /// Statistics for each of the pages in the space.
    pub page_stats: vector<PageStatistics, allocator<PageStatistics>>,
    /// Statistics for the freelist of the space.
    pub free_list_stats: FreeListStatistics,
}

impl PageStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            committed_size_bytes: 0,
            resident_size_bytes: 0,
            used_size_bytes: 0,
            object_statistics: vector::<ObjectStatsEntry, allocator<ObjectStatsEntry>>::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            committed_size_bytes: (*other).committed_size_bytes,
            resident_size_bytes: (*other).resident_size_bytes,
            used_size_bytes: (*other).used_size_bytes,
            object_statistics: vector::<ObjectStatsEntry, allocator<ObjectStatsEntry>>::new_move(
                &raw mut (*other).object_statistics,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ObjectStatsEntry, allocator<ObjectStatsEntry>>::destroy(&raw mut (*this).object_statistics);
    }
}

impl FreeListStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bucket_size: vector::<usize, allocator<usize>>::new(),
            free_count: vector::<usize, allocator<usize>>::new(),
            free_size: vector::<usize, allocator<usize>>::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            bucket_size: vector::<usize, allocator<usize>>::new_move(&raw mut (*other).bucket_size),
            free_count: vector::<usize, allocator<usize>>::new_move(&raw mut (*other).free_count),
            free_size: vector::<usize, allocator<usize>>::new_move(&raw mut (*other).free_size),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).free_size);
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).free_count);
        vector::<usize, allocator<usize>>::destroy(&raw mut (*this).bucket_size);
    }
}

impl SpaceStatistics {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).name = string::new();
        (*this).committed_size_bytes = 0;
        (*this).resident_size_bytes = 0;
        (*this).used_size_bytes = 0;
        (*this).page_stats = vector::<PageStatistics, allocator<PageStatistics>>::new();
        (*this).free_list_stats = FreeListStatistics::new();
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).name = string::new_move(&raw mut (*other).name);
        (*this).committed_size_bytes = (*other).committed_size_bytes;
        (*this).resident_size_bytes = (*other).resident_size_bytes;
        (*this).used_size_bytes = (*other).used_size_bytes;
        (*this).page_stats =
            vector::<PageStatistics, allocator<PageStatistics>>::new_move(&raw mut (*other).page_stats);
        (*this).free_list_stats = FreeListStatistics::new_move(&raw mut (*other).free_list_stats);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FreeListStatistics::destroy(&raw mut (*this).free_list_stats);
        vector::<PageStatistics, allocator<PageStatistics>>::destroy_2(&raw mut (*this).page_stats);
        string::destroy(&raw mut (*this).name);
    }
}

impl rt::Destroy for HeapStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStatistics) { HeapStatistics::destroy(this) }
}

rt::forward!(PageStatistics as New: new() -> Self = Self::new);
rt::forward!(PageStatistics as NewWithZone<*mut PageStatistics, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(PageStatistics as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(SpaceStatistics as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(SpaceStatistics as ConstructMove<*mut SpaceStatistics, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(SpaceStatistics as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/heap_statistics.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
