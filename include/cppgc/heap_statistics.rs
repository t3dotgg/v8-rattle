// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-statistics.h

use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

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
            space_stats: vector::new(),
            type_names: vector::new(),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().committed_size_bytes = other.committed_size_bytes;
        self.m().resident_size_bytes = other.resident_size_bytes;
        self.m().used_size_bytes = other.used_size_bytes;
        self.m().pooled_memory_size_bytes = other.pooled_memory_size_bytes;
        self.m().detail_level = other.detail_level;
        self.space_stats.assign_move_move(other.space_stats.p());
        self.type_names.assign_move_move(other.type_names.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.type_names.destroy_2();
        self.space_stats.destroy_2();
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
        Self { committed_size_bytes: 0, resident_size_bytes: 0, used_size_bytes: 0, object_statistics: vector::new() }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            committed_size_bytes: other.committed_size_bytes,
            resident_size_bytes: other.resident_size_bytes,
            used_size_bytes: other.used_size_bytes,
            object_statistics: vector::new_move(other.object_statistics.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.object_statistics.destroy(); }
}

impl FreeListStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { bucket_size: vector::new(), free_count: vector::new(), free_size: vector::new() }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            bucket_size: vector::new_move(other.bucket_size.p()),
            free_count: vector::new_move(other.free_count.p()),
            free_size: vector::new_move(other.free_size.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.free_size.destroy();
        self.free_count.destroy();
        self.bucket_size.destroy();
    }
}

impl SpaceStatistics {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().name = string::new();
        self.m().committed_size_bytes = 0;
        self.m().resident_size_bytes = 0;
        self.m().used_size_bytes = 0;
        self.m().page_stats = vector::<PageStatistics, allocator<PageStatistics>>::new();
        self.m().free_list_stats = FreeListStatistics::new();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().name = string::new_move(other.name.p());
        self.m().committed_size_bytes = other.committed_size_bytes;
        self.m().resident_size_bytes = other.resident_size_bytes;
        self.m().used_size_bytes = other.used_size_bytes;
        self.m().page_stats = vector::new_move(other.page_stats.p());
        self.m().free_list_stats = FreeListStatistics::new_move(other.free_list_stats.p());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.free_list_stats.destroy();
        self.page_stats.destroy_2();
        self.name.destroy();
    }
}

impl rt::Destroy for HeapStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStatistics) { HeapStatistics::destroy(&*this) }
}

rt::forward!(PageStatistics as New: new() -> Self = Self::new);
rt::forward!(PageStatistics as NewWithZone<Ptr<PageStatistics>, false, (), (), (), false>: new(other: Ptr<PageStatistics>) -> Self = Self::new_move);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/heap_statistics.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
