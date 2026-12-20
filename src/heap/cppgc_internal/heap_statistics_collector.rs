// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-statistics-collector.cc, src/heap/cppgc-internal/heap-statistics-collector.h

use crate::include::cppgc::heap_statistics::{DetailLevel, HeapStatistics, PageStatistics, SpaceStatistics};
use crate::lib::hash_table::{HashNodeUsizeVoid, __hash_iterator};
use crate::lib::memory::allocator;
use crate::lib::string::{add_str_move, basic_string};
use crate::lib::unordered_map::{UnorderedMapUsizeVoid, __hash_map_iterator, eq};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorObjectStatsEntry, VectorPageStatistics, VectorSpaceStatistics, VectorStringAllocator};
use crate::src::heap::cppgc_internal::free_list::FreeList;
use crate::src::heap::cppgc_internal::globals::{AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_base::{
    ClassNameAsHeapObjectNameScope, HeapBase, VisitHeapObjectHeader, VisitLargePage, VisitNormalPage,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::page_memory::{NormalPageMemoryPool, PageBackend};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::third_party::libc__::src::src::string::to_string_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollector {
    pub current_stats: *mut HeapStatistics,
    pub current_space_stats: *mut SpaceStatistics,
    pub current_page_stats: *mut PageStatistics,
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
            current_stats: std::ptr::null_mut::<HeapStatistics>(),
            current_space_stats: std::ptr::null_mut::<SpaceStatistics>(),
            current_page_stats: std::ptr::null_mut::<PageStatistics>(),
            type_name_to_index_map: UnorderedMapUsizeVoid::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapUsizeVoid::destroy(&raw mut (*this).type_name_to_index_map); }
}

impl rt::Destroy for HeapStatisticsCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStatisticsCollector) { HeapStatisticsCollector::destroy(this) }
}

pub unsafe fn get_normal_page_space_name(ret: *mut basic_string<i8>, index: usize) {
    // Check that space is not a large object space.
    // Handle regular normal page spaces.
    if index < RawHeap::NUMBER_OF_REGULAR_SPACES {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_move(ret, c"NormalPageSpace".as_ptr(), {
                to_string_usize(t.p(), index);
                t.live()
            });
        }
        return;
    }
    // Space is a custom space.
    {
        rt::temp!(t, basic_string<i8>);
        add_str_move(ret, c"CustomSpace".as_ptr(), {
            to_string_usize(t.p(), index - RawHeap::NUMBER_OF_REGULAR_SPACES);
            t.live()
        });
    }
}

pub unsafe fn initialize_space(stats: *mut HeapStatistics, name: *mut basic_string<i8>) -> *mut SpaceStatistics {
    VectorSpaceStatistics::emplace_back_2(&raw mut (*stats).space_stats);
    let space_stats = VectorSpaceStatistics::back(&raw mut (*stats).space_stats);
    <basic_string<i8>>::assign_move(&raw mut (*space_stats).name, name);
    space_stats
}

pub unsafe fn initialize_page(stats: *mut SpaceStatistics) -> *mut PageStatistics {
    VectorPageStatistics::emplace_back_page_statistics(&raw mut (*stats).page_stats);
    let page_stats = VectorPageStatistics::back(&raw mut (*stats).page_stats);
    page_stats
}

pub unsafe fn finalize_page(space_stats: *mut SpaceStatistics, page_stats: *mut *mut PageStatistics) {
    if !(*page_stats).is_null() {
        (*space_stats).committed_size_bytes =
            (*space_stats).committed_size_bytes.wrapping_add((**page_stats).committed_size_bytes);
        (*space_stats).resident_size_bytes =
            (*space_stats).resident_size_bytes.wrapping_add((**page_stats).resident_size_bytes);
        (*space_stats).used_size_bytes = (*space_stats).used_size_bytes.wrapping_add((**page_stats).used_size_bytes);
    }
    *page_stats = std::ptr::null_mut::<PageStatistics>();
}

pub unsafe fn finalize_space(
    stats: *mut HeapStatistics,
    space_stats: *mut *mut SpaceStatistics,
    page_stats: *mut *mut PageStatistics,
) {
    finalize_page(*space_stats, page_stats);
    if !(*space_stats).is_null() {
        (*stats).committed_size_bytes =
            (*stats).committed_size_bytes.wrapping_add((**space_stats).committed_size_bytes);
        (*stats).resident_size_bytes = (*stats).resident_size_bytes.wrapping_add((**space_stats).resident_size_bytes);
        (*stats).used_size_bytes = (*stats).used_size_bytes.wrapping_add((**space_stats).used_size_bytes);
    }
    *space_stats = std::ptr::null_mut::<SpaceStatistics>();
}

pub unsafe fn record_object_type(
    type_map: *mut UnorderedMapUsizeVoid,
    object_statistics: *mut VectorObjectStatsEntry,
    header: *mut HeapObjectHeader,
    object_size: usize,
) {
    // Tries to insert a new entry into the typemap with a running counter. If
    // the entry is already present, just returns the old one.
    // Internal cpp objects that do not inherit from NameProvider are recorded
    // as and merged under "InternalNode". For more detailed statistics Enable
    // the build flag CPPGC_SUPPORTS_OBJECT_NAMES to instead use the C++ class
    // name for more detailed statistics.
    let mut t = HeapObjectHeader::get_name(header);
    let p = &raw mut t.value;
    let a = UnorderedMapUsizeVoid::size(type_map);
    let it = UnorderedMapUsizeVoid::insert_move_void(
        type_map,
        &mut pair::<*const rt::c_void, usize>::with_u1_move_2::<i8>(*p, a),
    );
    let type_index = (*it.first.arrow()).second;
    if VectorObjectStatsEntry::size(object_statistics) <= type_index {
        VectorObjectStatsEntry::resize(object_statistics, type_index.wrapping_add(1));
    }
    let p_2 = &raw mut (*VectorObjectStatsEntry::index(object_statistics, type_index)).allocated_bytes;
    *p_2 = (*p_2).wrapping_add(object_size);
    let p_3 = &raw mut (*VectorObjectStatsEntry::index(object_statistics, type_index)).object_count;
    *p_3 = (*p_3).wrapping_add(1);
}

impl HeapStatisticsCollector {
    pub unsafe fn collect_detailed_statistics(ret: *mut HeapStatistics, this: *mut Self, heap: *mut HeapBase) {
        *ret = HeapStatistics::new();
        let _stats = rt::guard(ret);
        (*ret).detail_level = DetailLevel::Detailed;
        (*this).current_stats = ret;
        rt::object!(class_names_scope = ClassNameAsHeapObjectNameScope::construct(heap));
        HeapVisitor::<Self>::traverse(this as *mut HeapVisitor<Self>, HeapBase::raw_heap(heap));
        finalize_space(
            (*this).current_stats,
            &raw mut (*this).current_space_stats,
            &raw mut (*this).current_page_stats,
        );
        VectorStringAllocator::resize_usize_3(
            &raw mut (*ret).type_names,
            UnorderedMapUsizeVoid::size(&raw const (*this).type_name_to_index_map),
        );
        let mut begin = UnorderedMapUsizeVoid::begin(&raw mut (*this).type_name_to_index_map);
        let end = UnorderedMapUsizeVoid::end(&raw mut (*this).type_name_to_index_map);
        while !eq::<*const rt::c_void, usize>(begin, end) {
            let it = begin.deref();
            <basic_string<i8>>::assign_str_2(
                VectorStringAllocator::index(&raw mut (*ret).type_names, (*it).second),
                (*it).first as *const i8,
            );
            __hash_map_iterator::<__hash_iterator<*mut HashNodeUsizeVoid>>::inc(&raw mut begin);
        }
        // Resident set size may be smaller than the than the recorded size in
        // `StatsCollector` due to discarded memory that is tracked on page level.
        // This only holds before we account for pooled memory.
        let pooled_memory = NormalPageMemoryPool::pooled_memory(PageBackend::page_pool(HeapBase::page_backend(heap)));
        (*ret).committed_size_bytes = (*ret).committed_size_bytes.wrapping_add(pooled_memory);
        (*ret).resident_size_bytes = (*ret).resident_size_bytes.wrapping_add(pooled_memory);
        (*ret).pooled_memory_size_bytes = pooled_memory;
        core::mem::forget(_stats);
    }
}

pub trait VisitNormalPageSpace: Sized {
    unsafe fn visit_normal_page_space(this: *mut Self, space: *mut NormalPageSpace) -> bool;
}

impl HeapStatisticsCollector {
    pub unsafe fn visit_normal_page_space(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        finalize_space(
            (*this).current_stats,
            &raw mut (*this).current_space_stats,
            &raw mut (*this).current_page_stats,
        );
        {
            rt::temp!(t, basic_string<i8>);
            (*this).current_space_stats = initialize_space((*this).current_stats, {
                get_normal_page_space_name(t.p(), BaseSpace::index(space as *const BaseSpace));
                t.live()
            });
        }
        FreeList::collect_statistics(
            NormalPageSpace::free_list(space),
            &raw mut (*(*this).current_space_stats).free_list_stats,
        );
        false
    }
}

impl VisitNormalPageSpace for HeapStatisticsCollector {
    #[inline(always)]
    unsafe fn visit_normal_page_space(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        HeapStatisticsCollector::visit_normal_page_space(this, space)
    }
}

pub trait VisitLargePageSpace: Sized {
    unsafe fn visit_large_page_space(this: *mut Self, space: *mut LargePageSpace) -> bool;
}

impl HeapStatisticsCollector {
    pub unsafe fn visit_large_page_space(this: *mut Self, space: *mut LargePageSpace) -> bool {
        finalize_space(
            (*this).current_stats,
            &raw mut (*this).current_space_stats,
            &raw mut (*this).current_page_stats,
        );
        {
            rt::temp!(t, basic_string<i8>);
            (*this).current_space_stats = initialize_space((*this).current_stats, {
                <basic_string<i8>>::construct_with_s(t.p(), c"LargePageSpace".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        false
    }
}

impl VisitLargePageSpace for HeapStatisticsCollector {
    #[inline(always)]
    unsafe fn visit_large_page_space(this: *mut Self, space: *mut LargePageSpace) -> bool {
        HeapStatisticsCollector::visit_large_page_space(this, space)
    }
}

impl HeapStatisticsCollector {
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        finalize_page((*this).current_space_stats, &raw mut (*this).current_page_stats);
        (*this).current_page_stats = initialize_page((*this).current_space_stats);
        (*(*this).current_page_stats).committed_size_bytes = PAGE_SIZE;
        (*(*this).current_page_stats).resident_size_bytes =
            PAGE_SIZE.wrapping_sub(BasePage::discarded_memory(page as *const BasePage));
        false
    }
}

impl VisitNormalPage for HeapStatisticsCollector {
    #[inline(always)]
    unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        HeapStatisticsCollector::visit_normal_page(this, page)
    }
}

impl HeapStatisticsCollector {
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        finalize_page((*this).current_space_stats, &raw mut (*this).current_page_stats);
        let object_size = LargePage::payload_size(page);
        let allocated_size = LargePage::allocation_size(object_size);
        (*this).current_page_stats = initialize_page((*this).current_space_stats);
        (*(*this).current_page_stats).committed_size_bytes = allocated_size;
        (*(*this).current_page_stats).resident_size_bytes = allocated_size;
        false
    }
}

impl VisitLargePage for HeapStatisticsCollector {
    #[inline(always)]
    unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        HeapStatisticsCollector::visit_large_page(this, page)
    }
}

impl HeapStatisticsCollector {
    pub unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::is_free::<{ AccessMode::NonAtomic as u8 }>(header) {
            return true;
        }
        // For the purpose of heap statistics, the header counts towards the allocated
        // object size.
        let allocated_object_size: usize =
            if HeapObjectHeader::is_large_object::<{ AccessMode::NonAtomic as u8 }>(header) {
                LargePage::payload_size(LargePage::from(BasePage::from_payload(header as *mut rt::c_void)))
            } else {
                HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header)
            };
        record_object_type(
            &raw mut (*this).type_name_to_index_map,
            &raw mut (*(*this).current_page_stats).object_statistics,
            header,
            allocated_object_size,
        );
        (*(*this).current_page_stats).used_size_bytes =
            (*(*this).current_page_stats).used_size_bytes.wrapping_add(allocated_object_size);
        true
    }
}

impl VisitHeapObjectHeader for HeapStatisticsCollector {
    #[inline(always)]
    unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        HeapStatisticsCollector::visit_heap_object_header(this, header)
    }
}
