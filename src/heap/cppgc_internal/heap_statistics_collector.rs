// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-statistics-collector.cc, src/heap/cppgc-internal/heap-statistics-collector.h

use crate::include::cppgc::heap_statistics::{
    DetailLevel, HeapStatistics, ObjectStatsEntry, PageStatistics, SpaceStatistics,
};
use crate::include::cppgc::internal::name_trait::HeapObjectName;
use crate::lib::hash_table::{HashNodeUsizeVoid, __hash_iterator};
use crate::lib::memory::allocator;
use crate::lib::string::{add_str, string};
use crate::lib::unordered_map::{UnorderedMapUsizeVoid, __hash_map_iterator, eq};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::heap::cppgc_internal::globals::{AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_base::{ClassNameAsHeapObjectNameScope, HeapBase};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollector {
    pub current_stats: Ptr<HeapStatistics>,
    pub current_space_stats: Ptr<SpaceStatistics>,
    pub current_page_stats: Ptr<PageStatistics>,
    /// Index from type name to final index in `HeapStats::type_names`.
    /// Canonicalizing based on `const void*` assuming stable addresses. If the
    /// implementation of `NameProvider` decides to return different type name
    /// c-strings, the final outcome is less compact.
    pub type_name_to_index_map: UnorderedMapUsizeVoid,
}

impl HeapStatisticsCollector {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            current_stats: Ptr::null(),
            current_space_stats: Ptr::null(),
            current_page_stats: Ptr::null(),
            type_name_to_index_map: UnorderedMapUsizeVoid::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.type_name_to_index_map.destroy_2(); }
}

impl rt::Destroy for HeapStatisticsCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStatisticsCollector) { HeapStatisticsCollector::destroy(&*this) }
}

rt::derives!(HeapStatisticsCollector as HeapVisitor<HeapStatisticsCollector>);

pub unsafe fn get_normal_page_space_name(ret: Ptr<string>, index: usize) {
    // Check that space is not a large object space.
    rt::dcheck!(RawHeap::NUMBER_OF_REGULAR_SPACES - 1 != index);
    // Handle regular normal page spaces.
    if index < RawHeap::NUMBER_OF_REGULAR_SPACES {
        {
            rt::temp!(t, string);
            to_string_usize(t.p().raw(), index);
            add_str(ret, c"NormalPageSpace".p(), t.live());
        }
        return;
    }
    // Space is a custom space.
    rt::temp!(t, string);
    to_string_usize(t.p().raw(), index - RawHeap::NUMBER_OF_REGULAR_SPACES);
    add_str(ret, c"CustomSpace".p(), t.live());
}

pub unsafe fn initialize_space(stats: Ptr<HeapStatistics>, name: Ptr<string>) -> Ptr<SpaceStatistics> {
    stats.space_stats.emplace_back_3();
    let space_stats = stats.space_stats.back_mut();
    space_stats.name.assign_move(name);
    space_stats
}

pub unsafe fn initialize_page(stats: Ptr<SpaceStatistics>) -> Ptr<PageStatistics> {
    stats.page_stats.emplace_back_2();
    let page_stats = stats.page_stats.back_mut();
    page_stats
}

pub unsafe fn finalize_page(space_stats: Ptr<SpaceStatistics>, page_stats: Ptr<Ptr<PageStatistics>>) {
    if !(*page_stats).is_null() {
        rt::dcheck!(!space_stats.is_null());
        space_stats.m().committed_size_bytes =
            space_stats.committed_size_bytes.wrapping_add((*page_stats).committed_size_bytes);
        space_stats.m().resident_size_bytes =
            space_stats.resident_size_bytes.wrapping_add((*page_stats).resident_size_bytes);
        space_stats.m().used_size_bytes = space_stats.used_size_bytes.wrapping_add((*page_stats).used_size_bytes);
    }
    *page_stats.m() = Ptr::null();
}

pub unsafe fn finalize_space(
    stats: Ptr<HeapStatistics>,
    space_stats: Ptr<Ptr<SpaceStatistics>>,
    page_stats: Ptr<Ptr<PageStatistics>>,
) {
    finalize_page(*space_stats, page_stats);
    if !(*space_stats).is_null() {
        rt::dcheck!(!stats.is_null());
        stats.m().committed_size_bytes = stats.committed_size_bytes.wrapping_add((*space_stats).committed_size_bytes);
        stats.m().resident_size_bytes = stats.resident_size_bytes.wrapping_add((*space_stats).resident_size_bytes);
        stats.m().used_size_bytes = stats.used_size_bytes.wrapping_add((*space_stats).used_size_bytes);
    }
    *space_stats.m() = Ptr::null();
}

pub unsafe fn record_object_type(
    type_map: Ptr<UnorderedMapUsizeVoid>,
    object_statistics: Ptr<vector<ObjectStatsEntry, allocator<ObjectStatsEntry>>>,
    header: Ptr<HeapObjectHeader>,
    object_size: usize,
) {
    // Tries to insert a new entry into the typemap with a running counter. If
    // the entry is already present, just returns the old one.
    // Internal cpp objects that do not inherit from NameProvider are recorded
    // as and merged under "InternalNode". For more detailed statistics Enable
    // the build flag CPPGC_SUPPORTS_OBJECT_NAMES to instead use the C++ class
    // name for more detailed statistics.
    let it: pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeUsizeVoid>>>, bool> = {
        let mut t = rt::room!(HeapObjectName);
        type_map.insert_move(Ptr::to(&mut {
            t = header.get_name();
            let p = t.value.p();
            let a = type_map.size();
            pair::<Ptr<rt::c_void>, usize>::with_u1_3(*p, a)
        }))
    };
    let type_index = it.first.second;
    if object_statistics.size() <= type_index {
        object_statistics.resize(type_index.wrapping_add(1));
    }
    let p = object_statistics.index_mut(type_index).allocated_bytes.p();
    *p.m() = (*p).wrapping_add(object_size);
    let p_2 = object_statistics.index_mut(type_index).object_count.p();
    *p_2.m() = (*p_2).wrapping_add(1);
}

impl HeapStatisticsCollector {
    pub unsafe fn collect_detailed_statistics(&self, ret: Ptr<HeapStatistics>, heap: Ptr<HeapBase>) {
        *ret.m() = HeapStatistics::new();
        let _stats = rt::guard(ret);
        ret.m().detail_level = DetailLevel::Detailed;
        self.m().current_stats = ret;
        rt::object!(class_names_scope = ClassNameAsHeapObjectNameScope::construct(heap));
        self.traverse_raw_heap(heap.raw_heap_mut());
        finalize_space(self.current_stats, self.current_space_stats.p(), self.current_page_stats.p());
        ret.type_names.resize_usize(self.type_name_to_index_map.size());
        let begin = self.type_name_to_index_map.begin_mut();
        let end = self.type_name_to_index_map.end_mut();
        while !eq(begin, end) {
            let it = begin.deref();
            ret.type_names.index_mut(it.second).assign_str_2(it.first.cast());
            begin.inc();
        }
        // Resident set size may be smaller than the than the recorded size in
        // `StatsCollector` due to discarded memory that is tracked on page level.
        // This only holds before we account for pooled memory.
        // DCHECK_GE(heap->stats_collector()->allocated_memory_size(), stats.resident_size_bytes);
        let pooled_memory = heap.page_backend_mut().page_pool().pooled_memory();
        ret.m().committed_size_bytes = ret.committed_size_bytes.wrapping_add(pooled_memory);
        ret.m().resident_size_bytes = ret.resident_size_bytes.wrapping_add(pooled_memory);
        ret.m().pooled_memory_size_bytes = pooled_memory;
        core::mem::forget(_stats);
    }

    pub unsafe fn visit_normal_page_space(&self, space: Ptr<NormalPageSpace>) -> bool {
        rt::dcheck!(0 == space.linear_allocation_buffer_mut().size());
        finalize_space(self.current_stats, self.current_space_stats.p(), self.current_page_stats.p());
        {
            let current_stats = self.current_stats;
            rt::object!(string, t = get_normal_page_space_name(space.index()));
            self.m().current_space_stats = initialize_space(current_stats, t);
        }
        space.free_list_mut().collect_statistics(self.current_space_stats.free_list_stats.p());
        false
    }

    pub unsafe fn visit_large_page_space(&self, space: Ptr<LargePageSpace>) -> bool {
        finalize_space(self.current_stats, self.current_space_stats.p(), self.current_page_stats.p());
        self.m().current_space_stats = initialize_space(
            self.current_stats,
            Ptr::to(&mut rt::scoped(string::with_value(c"LargePageSpace".p(), rt::zeroed!(allocator<i8>))).0),
        );
        false
    }

    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        rt::dcheck!(!self.current_space_stats.is_null());
        finalize_page(self.current_space_stats, self.current_page_stats.p());
        self.m().current_page_stats = initialize_page(self.current_space_stats);
        self.current_page_stats.m().committed_size_bytes = PAGE_SIZE;
        self.current_page_stats.m().resident_size_bytes = PAGE_SIZE.wrapping_sub(page.discarded_memory());
        false
    }

    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        rt::dcheck!(!self.current_space_stats.is_null());
        finalize_page(self.current_space_stats, self.current_page_stats.p());
        let object_size = page.payload_size();
        let allocated_size = LargePage::allocation_size(object_size);
        self.m().current_page_stats = initialize_page(self.current_space_stats);
        self.current_page_stats.m().committed_size_bytes = allocated_size;
        self.current_page_stats.m().resident_size_bytes = allocated_size;
        false
    }

    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        rt::dcheck!(!self.current_space_stats.is_null());
        rt::dcheck!(!self.current_page_stats.is_null());
        // For the purpose of heap statistics, the header counts towards the allocated
        // object size.
        let allocated_object_size: usize = if header.is_large_object::<{ AccessMode::NonAtomic as u8 }>() {
            LargePage::from_mut(BasePage::from_payload_mut(header.cast())).payload_size()
        } else {
            header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()
        };
        record_object_type(
            self.type_name_to_index_map.p(),
            self.current_page_stats.object_statistics.p(),
            header,
            allocated_object_size,
        );
        self.current_page_stats.m().used_size_bytes =
            self.current_page_stats.used_size_bytes.wrapping_add(allocated_object_size);
        true
    }
}
