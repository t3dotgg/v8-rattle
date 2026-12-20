// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-statistics.h

use crate::lib::__vector::vector::{
    vector_ElementOfImplCorpusType, vector_ObjectStatsEntry, vector_PageStatistics, vector_SpaceStatistics,
    vector_string,
};
use crate::lib::string::basic_string;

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
    pub detail_level: HeapStatistics_DetailLevel,
    /// * Statistics for each of the spaces in the heap. Filled only when
    /// `detail_level` is `DetailLevel::kDetailed`.
    pub space_stats: vector_SpaceStatistics,
    /// *
    /// Vector of `cppgc::GarbageCollected` type names.
    pub type_names: vector_string,
}

impl rt::Destroy for HeapStatistics {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStatistics) { HeapStatistics::dtor(this) }
}

impl HeapStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            committed_size_bytes: 0,
            resident_size_bytes: 0,
            used_size_bytes: 0,
            pooled_memory_size_bytes: 0,
            detail_level: 0,
            space_stats: vector_SpaceStatistics::new(),
            type_names: vector_string::new(),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).committed_size_bytes = (*p1).committed_size_bytes;
        (*this).resident_size_bytes = (*p1).resident_size_bytes;
        (*this).used_size_bytes = (*p1).used_size_bytes;
        (*this).pooled_memory_size_bytes = (*p1).pooled_memory_size_bytes;
        (*this).detail_level = (*p1).detail_level;
        vector_SpaceStatistics::op_assign_vector_SpaceStatistics_ref(
            &raw mut (*this).space_stats,
            &raw mut (*p1).space_stats,
        );
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).type_names, &raw mut (*p1).type_names);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).type_names);
        vector_SpaceStatistics::__Cr_dtor_778c2(&raw mut (*this).space_stats);
    }
}

/// *
/// Specifies the detail level of the heap statistics. Brief statistics contain
/// only the top-level allocated and used memory statistics for the entire
/// heap. Detailed statistics also contain a break down per space and page, as
/// well as freelist statistics and object type histograms. Note that used
/// memory reported by brief statistics and detailed statistics might differ
/// slightly.
pub type HeapStatistics_DetailLevel = u8;
impl HeapStatistics {
    pub const kBrief: HeapStatistics_DetailLevel = 0;
    pub const kDetailed: HeapStatistics_DetailLevel = 1;
}

/// *
/// Object statistics for a single type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatistics_ObjectStatsEntry {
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
pub struct HeapStatistics_PageStatistics {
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
    pub object_statistics: vector_ObjectStatsEntry,
}

impl HeapStatistics_PageStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            committed_size_bytes: 0,
            resident_size_bytes: 0,
            used_size_bytes: 0,
            object_statistics: vector_ObjectStatsEntry::new(),
        }
    }

    #[inline]
    pub unsafe fn new_PageStatistics_ref(p1: *mut Self) -> Self {
        Self {
            committed_size_bytes: (*p1).committed_size_bytes,
            resident_size_bytes: (*p1).resident_size_bytes,
            used_size_bytes: (*p1).used_size_bytes,
            object_statistics: vector_ObjectStatsEntry::__Cr_new_T_8c437(&raw mut (*p1).object_statistics),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ObjectStatsEntry::__Cr_dtor_6810b(&raw mut (*this).object_statistics);
    }
}

/// *
/// Statistics of the freelist (used only in non-large object spaces). For
/// each bucket in the freelist the statistics record the bucket size, the
/// number of freelist entries in the bucket, and the overall allocated memory
/// consumed by these freelist entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatistics_FreeListStatistics {
    /// * bucket sizes in the freelist.
    pub bucket_size: vector_ElementOfImplCorpusType,
    /// * number of freelist entries per bucket.
    pub free_count: vector_ElementOfImplCorpusType,
    /// * memory size consumed by freelist entries per size.
    pub free_size: vector_ElementOfImplCorpusType,
}

impl HeapStatistics_FreeListStatistics {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bucket_size: vector_ElementOfImplCorpusType::new(),
            free_count: vector_ElementOfImplCorpusType::new(),
            free_size: vector_ElementOfImplCorpusType::new(),
        }
    }

    #[inline]
    pub unsafe fn new_FreeListStatistics_ref(p1: *mut Self) -> Self {
        Self {
            bucket_size: vector_ElementOfImplCorpusType::__Cr_new_T_8c437(&raw mut (*p1).bucket_size),
            free_count: vector_ElementOfImplCorpusType::__Cr_new_T_8c437(&raw mut (*p1).free_count),
            free_size: vector_ElementOfImplCorpusType::__Cr_new_T_8c437(&raw mut (*p1).free_size),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).free_size);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).free_count);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).bucket_size);
    }
}

/// *
/// Space granularity statistics. For each space the statistics record the
/// space name, the amount of allocated memory and overall used memory for the
/// space. The statistics also contain statistics for each of the space's
/// pages, its freelist and the objects allocated on the space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatistics_SpaceStatistics {
    /// * The space name
    pub name: basic_string<i8>,
    /// * Overall committed amount of memory for the heap.
    pub committed_size_bytes: usize,
    /// * Resident amount of memory held by the heap.
    pub resident_size_bytes: usize,
    /// * Amount of memory actually used on the space.
    pub used_size_bytes: usize,
    /// * Statistics for each of the pages in the space.
    pub page_stats: vector_PageStatistics,
    /// * Statistics for the freelist of the space.
    pub free_list_stats: HeapStatistics_FreeListStatistics,
}

impl HeapStatistics_SpaceStatistics {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).name);
        (*this).committed_size_bytes = 0;
        (*this).resident_size_bytes = 0;
        (*this).used_size_bytes = 0;
        (*this).page_stats = vector_PageStatistics::new();
        (*this).free_list_stats = HeapStatistics_FreeListStatistics::new();
    }

    #[inline]
    pub unsafe fn ctor_SpaceStatistics_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).name, &raw mut (*p1).name);
        (*this).committed_size_bytes = (*p1).committed_size_bytes;
        (*this).resident_size_bytes = (*p1).resident_size_bytes;
        (*this).used_size_bytes = (*p1).used_size_bytes;
        (*this).page_stats = vector_PageStatistics::__Cr_new_T_8c437(&raw mut (*p1).page_stats);
        (*this).free_list_stats =
            HeapStatistics_FreeListStatistics::new_FreeListStatistics_ref(&raw mut (*p1).free_list_stats);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        HeapStatistics_FreeListStatistics::dtor(&raw mut (*this).free_list_stats);
        vector_PageStatistics::__Cr_dtor_c5608(&raw mut (*this).page_stats);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name);
    }
}
