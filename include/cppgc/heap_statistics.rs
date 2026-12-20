// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-statistics.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::experimental::redline::fast::scope::New;
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorObjectStatsEntry, VectorPageStatistics, VectorSpaceStatistics,
    VectorStringAllocator,
};

/// *
/// `HeapStatistics` contains memory consumption and utilization statistics for a
/// cppgc heap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatistics {
    /// * Overall committed amount of memory for the heap.
    pub committed_size_bytes: usize,
    /// * Resident amount of memory held by the heap.
    pub resident_size_bytes: usize,
    /// * Amount of memory actually used on the heap.
    pub used_size_bytes: usize,
    /// * Memory retained in the page pool, not used directly by the heap.
    pub pooled_memory_size_bytes: usize,
    /// * Detail level of this HeapStatistics.
    pub detail_level: DetailLevel,
    /// * Statistics for each of the spaces in the heap. Filled only when
    /// `detail_level` is `DetailLevel::Detailed`.
    pub space_stats: VectorSpaceStatistics,
    /// *
    /// Vector of `cppgc::GarbageCollected` type names.
    pub type_names: VectorStringAllocator,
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
            space_stats: VectorSpaceStatistics::new(),
            type_names: VectorStringAllocator::new(),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).committed_size_bytes = (*p1).committed_size_bytes;
        (*this).resident_size_bytes = (*p1).resident_size_bytes;
        (*this).used_size_bytes = (*p1).used_size_bytes;
        (*this).pooled_memory_size_bytes = (*p1).pooled_memory_size_bytes;
        (*this).detail_level = (*p1).detail_level;
        VectorSpaceStatistics::assign_move_move(&raw mut (*this).space_stats, &raw mut (*p1).space_stats);
        VectorStringAllocator::assign_move_move(&raw mut (*this).type_names, &raw mut (*p1).type_names);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringAllocator::destroy_2(&raw mut (*this).type_names);
        VectorSpaceStatistics::destroy_2(&raw mut (*this).space_stats);
    }
}

/// *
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

/// *
/// Object statistics for a single type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsEntry {
    /// *
    /// Number of allocated bytes.
    pub allocated_bytes: usize,
    /// *
    /// Number of allocated objects.
    pub object_count: usize,
}

/// *
/// Page granularity statistics. For each page the statistics record the
/// allocated memory size and overall used memory size for the page.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageStatistics {
    /// * Overall committed amount of memory for the page.
    pub committed_size_bytes: usize,
    /// * Resident amount of memory held by the page.
    pub resident_size_bytes: usize,
    /// * Amount of memory actually used on the page.
    pub used_size_bytes: usize,
    /// *
    /// Statistics for object allocated on the page. If an object provides a
    /// name by inheriting from NameProvider, its name will be recorded in the
    /// statistics. Other objects, without an explicit name, are merged under a
    /// single type unless the CPPGC_SUPPORTS_OBJECT_NAME build flag is enabled.
    pub object_statistics: VectorObjectStatsEntry,
}

/// *
/// Statistics of the freelist (used only in non-large object spaces). For
/// each bucket in the freelist the statistics record the bucket size, the
/// number of freelist entries in the bucket, and the overall allocated memory
/// consumed by these freelist entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListStatistics {
    /// * bucket sizes in the freelist.
    pub bucket_size: VectorElementOfImplCorpusTypeAllocator,
    /// * number of freelist entries per bucket.
    pub free_count: VectorElementOfImplCorpusTypeAllocator,
    /// * memory size consumed by freelist entries per size.
    pub free_size: VectorElementOfImplCorpusTypeAllocator,
}

/// *
/// Space granularity statistics. For each space the statistics record the
/// space name, the amount of allocated memory and overall used memory for the
/// space. The statistics also contain statistics for each of the space's
/// pages, its freelist and the objects allocated on the space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpaceStatistics {
    /// * The space name
    pub name: basic_string<i8>,
    /// * Overall committed amount of memory for the heap.
    pub committed_size_bytes: usize,
    /// * Resident amount of memory held by the heap.
    pub resident_size_bytes: usize,
    /// * Amount of memory actually used on the space.
    pub used_size_bytes: usize,
    /// * Statistics for each of the pages in the space.
    pub page_stats: VectorPageStatistics,
    /// * Statistics for the freelist of the space.
    pub free_list_stats: FreeListStatistics,
}

impl PageStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            committed_size_bytes: 0,
            resident_size_bytes: 0,
            used_size_bytes: 0,
            object_statistics: VectorObjectStatsEntry::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            committed_size_bytes: (*p1).committed_size_bytes,
            resident_size_bytes: (*p1).resident_size_bytes,
            used_size_bytes: (*p1).used_size_bytes,
            object_statistics: VectorObjectStatsEntry::new_move(&raw mut (*p1).object_statistics),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorObjectStatsEntry::destroy(&raw mut (*this).object_statistics); }
}

impl FreeListStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bucket_size: VectorElementOfImplCorpusTypeAllocator::new(),
            free_count: VectorElementOfImplCorpusTypeAllocator::new(),
            free_size: VectorElementOfImplCorpusTypeAllocator::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            bucket_size: VectorElementOfImplCorpusTypeAllocator::new_move(&raw mut (*p1).bucket_size),
            free_count: VectorElementOfImplCorpusTypeAllocator::new_move(&raw mut (*p1).free_count),
            free_size: VectorElementOfImplCorpusTypeAllocator::new_move(&raw mut (*p1).free_size),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).free_size);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).free_count);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).bucket_size);
    }
}

impl SpaceStatistics {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).name);
        (*this).committed_size_bytes = 0;
        (*this).resident_size_bytes = 0;
        (*this).used_size_bytes = 0;
        (*this).page_stats = VectorPageStatistics::new();
        (*this).free_list_stats = FreeListStatistics::new();
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).committed_size_bytes = (*p1).committed_size_bytes;
        (*this).resident_size_bytes = (*p1).resident_size_bytes;
        (*this).used_size_bytes = (*p1).used_size_bytes;
        (*this).page_stats = VectorPageStatistics::new_move(&raw mut (*p1).page_stats);
        (*this).free_list_stats = FreeListStatistics::new_move(&raw mut (*p1).free_list_stats);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FreeListStatistics::destroy(&raw mut (*this).free_list_stats);
        VectorPageStatistics::destroy_2(&raw mut (*this).page_stats);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }
}

impl rt::Destroy for HeapStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStatistics) { HeapStatistics::destroy(this) }
}

impl New for PageStatistics {
    #[inline(always)]
    unsafe fn new() -> Self { PageStatistics::new() }
}

impl modules_fuzztest::New<*mut PageStatistics, false, (), (), (), false> for PageStatistics {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { PageStatistics::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for PageStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PageStatistics::destroy(this) }
}

impl Construct for SpaceStatistics {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SpaceStatistics::construct(this) }
}

impl ConstructCopy<*mut SpaceStatistics, 0, (), (), (), (), (), (), (), (), (), (), 0> for SpaceStatistics {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { SpaceStatistics::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for SpaceStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SpaceStatistics::destroy(this) }
}
