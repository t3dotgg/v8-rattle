// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-statistics-collector.cc, src/heap/cppgc-internal/heap-statistics-collector.h

use crate::include::cppgc::heap_statistics::{
    HeapStatistics, HeapStatistics_PageStatistics, HeapStatistics_SpaceStatistics,
};
use crate::lib::__hash_table::{__hash_iterator, __hash_node_9648};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_ObjectStatsEntry, vector_PageStatistics, vector_SpaceStatistics, vector_string};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_3740};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator, unordered_map_const_void_ptr_usize};
use crate::src::heap::cppgc_internal::free_list::FreeList;
use crate::src::heap::cppgc_internal::globals::kPageSize;
use crate::src::heap::cppgc_internal::heap_base::{ClassNameAsHeapObjectNameScope, HeapBase};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::page_memory::{NormalPageMemoryPool, PageBackend};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::third_party::libc__::src::src::string::to_string_usize;

pub unsafe fn GetNormalPageSpaceName(ret: *mut basic_string<i8>, index: usize) {
    // Check that space is not a large object space.
    // Handle regular normal page spaces.
    if index < RawHeap::kNumberOfRegularSpaces {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"NormalPageSpace".as_ptr(), {
                to_string_usize(t_1.p(), index);
                t_1.live()
            });
        }
        return;
    }
    // Space is a custom space.
    {
        rt::temp!(t_2, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"CustomSpace".as_ptr(), {
            to_string_usize(t_2.p(), index.wrapping_sub(RawHeap::kNumberOfRegularSpaces));
            t_2.live()
        });
    }
}

pub unsafe fn InitializeSpace(
    stats: *mut HeapStatistics,
    name: *mut basic_string<i8>,
) -> *mut HeapStatistics_SpaceStatistics {
    vector_SpaceStatistics::__Cr_emplace_back_1091_c8ef0(&raw mut (*stats).space_stats);
    let space_stats = vector_SpaceStatistics::back(&raw mut (*stats).space_stats);
    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*space_stats).name, name);
    space_stats
}

pub unsafe fn InitializePage(stats: *mut HeapStatistics_SpaceStatistics) -> *mut HeapStatistics_PageStatistics {
    vector_PageStatistics::__Cr_emplace_back_1091_2c1b8(&raw mut (*stats).page_stats);
    let page_stats = vector_PageStatistics::back(&raw mut (*stats).page_stats);
    page_stats
}

pub unsafe fn FinalizePage(
    space_stats: *mut HeapStatistics_SpaceStatistics,
    page_stats: *mut *mut HeapStatistics_PageStatistics,
) {
    if !(*page_stats).is_null() {
        (*space_stats).committed_size_bytes =
            (*space_stats).committed_size_bytes.wrapping_add((**page_stats).committed_size_bytes);
        (*space_stats).resident_size_bytes =
            (*space_stats).resident_size_bytes.wrapping_add((**page_stats).resident_size_bytes);
        (*space_stats).used_size_bytes = (*space_stats).used_size_bytes.wrapping_add((**page_stats).used_size_bytes);
    }
    *page_stats = std::ptr::null_mut::<HeapStatistics_PageStatistics>();
}

pub unsafe fn FinalizeSpace(
    stats: *mut HeapStatistics,
    space_stats: *mut *mut HeapStatistics_SpaceStatistics,
    page_stats: *mut *mut HeapStatistics_PageStatistics,
) {
    FinalizePage(*space_stats, page_stats);
    if !(*space_stats).is_null() {
        (*stats).committed_size_bytes =
            (*stats).committed_size_bytes.wrapping_add((**space_stats).committed_size_bytes);
        (*stats).resident_size_bytes = (*stats).resident_size_bytes.wrapping_add((**space_stats).resident_size_bytes);
        (*stats).used_size_bytes = (*stats).used_size_bytes.wrapping_add((**space_stats).used_size_bytes);
    }
    *space_stats = std::ptr::null_mut::<HeapStatistics_SpaceStatistics>();
}

pub unsafe fn RecordObjectType(
    type_map: *mut unordered_map_const_void_ptr_usize,
    object_statistics: *mut vector_ObjectStatsEntry,
    header: *mut HeapObjectHeader,
    object_size: usize,
) {
    // Tries to insert a new entry into the typemap with a running counter. If
    // the entry is already present, just returns the old one.
    // Internal cpp objects that do not inherit from NameProvider are recorded
    // as and merged under "InternalNode". For more detailed statistics Enable
    // the build flag CPPGC_SUPPORTS_OBJECT_NAMES to instead use the C++ class
    // name for more detailed statistics.
    let mut t_3 = HeapObjectHeader::GetName(header);
    let p_1 = &raw mut t_3.value;
    let a_2 = unordered_map_const_void_ptr_usize::size(type_map);
    let it = unordered_map_const_void_ptr_usize::insert_pair_const_void_ptr_usize_ref(
        type_map,
        &mut pair::<*const rt::c_void, usize>::__Cr_new_T_T_155_6ee25::<i8>(*p_1, a_2),
    );
    let type_index = (*it.first.op_arrow()).second;
    if vector_ObjectStatsEntry::size(object_statistics) <= type_index {
        vector_ObjectStatsEntry::__Cr_resize_usize_c909f(object_statistics, type_index.wrapping_add(1));
    }
    let p_4 = &raw mut (*vector_ObjectStatsEntry::op_index(object_statistics, type_index)).allocated_bytes;
    *p_4 = (*p_4).wrapping_add(object_size);
    let p_5 = &raw mut (*vector_ObjectStatsEntry::op_index(object_statistics, type_index)).object_count;
    *p_5 = (*p_5).wrapping_add(1);
}

impl HeapStatisticsCollector {
    pub unsafe fn CollectDetailedStatistics(ret: *mut HeapStatistics, this: *mut Self, heap: *mut HeapBase) {
        *ret = HeapStatistics::new();
        let _stats = rt::guard(ret);
        (*ret).detail_level = HeapStatistics::kDetailed;
        (*this).current_stats_ = ret;
        rt::local!(class_names_scope, ClassNameAsHeapObjectNameScope);
        ClassNameAsHeapObjectNameScope::ctor(class_names_scope, heap);
        let _class_names_scope = rt::guard(class_names_scope);
        HeapVisitor::<Self>::internal_Traverse_RawHeap_ref_72a1b(
            this as *mut HeapVisitor<Self>,
            HeapBase::raw_heap(heap),
        );
        FinalizeSpace(
            (*this).current_stats_,
            &raw mut (*this).current_space_stats_,
            &raw mut (*this).current_page_stats_,
        );
        vector_string::__Cr_resize_usize_6cdf6(
            &raw mut (*ret).type_names,
            unordered_map_const_void_ptr_usize::size(&raw const (*this).type_name_to_index_map_),
        );
        let mut begin_1 = unordered_map_const_void_ptr_usize::begin(&raw mut (*this).type_name_to_index_map_);
        let end_1 = unordered_map_const_void_ptr_usize::end(&raw mut (*this).type_name_to_index_map_);
        while !__Cr_op_eq_T_T_95895::<*const rt::c_void, usize>(begin_1, end_1) {
            let it = begin_1.op_deref();
            <basic_string<i8>>::op_assign_i8_ptr(
                vector_string::op_index(&raw mut (*ret).type_names, (*it).second),
                (*it).first as *const i8,
            );
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_9648>>::op_inc(&raw mut begin_1);
        }
        // Resident set size may be smaller than the than the recorded size in
        // `StatsCollector` due to discarded memory that is tracked on page level.
        // This only holds before we account for pooled memory.
        let pooled_memory = NormalPageMemoryPool::PooledMemory(PageBackend::page_pool(HeapBase::page_backend(heap)));
        (*ret).committed_size_bytes = (*ret).committed_size_bytes.wrapping_add(pooled_memory);
        (*ret).resident_size_bytes = (*ret).resident_size_bytes.wrapping_add(pooled_memory);
        (*ret).pooled_memory_size_bytes = pooled_memory;
        core::mem::forget(_stats);
    }

    pub unsafe fn VisitNormalPageSpace(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        FinalizeSpace(
            (*this).current_stats_,
            &raw mut (*this).current_space_stats_,
            &raw mut (*this).current_page_stats_,
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            (*this).current_space_stats_ = InitializeSpace((*this).current_stats_, {
                GetNormalPageSpaceName(t_1.p(), BaseSpace::index(space as *const BaseSpace));
                t_1.live()
            });
        }
        FreeList::CollectStatistics(
            NormalPageSpace::free_list(space),
            &raw mut (*(*this).current_space_stats_).free_list_stats,
        );
        false
    }

    pub unsafe fn VisitLargePageSpace(this: *mut Self, space: *mut LargePageSpace) -> bool {
        FinalizeSpace(
            (*this).current_stats_,
            &raw mut (*this).current_space_stats_,
            &raw mut (*this).current_page_stats_,
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            (*this).current_space_stats_ = InitializeSpace((*this).current_stats_, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"LargePageSpace".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
        false
    }

    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        FinalizePage((*this).current_space_stats_, &raw mut (*this).current_page_stats_);
        (*this).current_page_stats_ = InitializePage((*this).current_space_stats_);
        (*(*this).current_page_stats_).committed_size_bytes = kPageSize;
        (*(*this).current_page_stats_).resident_size_bytes =
            kPageSize.wrapping_sub(BasePage::discarded_memory(page as *const BasePage));
        false
    }

    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        FinalizePage((*this).current_space_stats_, &raw mut (*this).current_page_stats_);
        let object_size = LargePage::PayloadSize(page);
        let allocated_size = LargePage::AllocationSize(object_size);
        (*this).current_page_stats_ = InitializePage((*this).current_space_stats_);
        (*(*this).current_page_stats_).committed_size_bytes = allocated_size;
        (*(*this).current_page_stats_).resident_size_bytes = allocated_size;
        false
    }

    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        if HeapObjectHeader::IsFree_0(header) {
            return true;
        }
        // For the purpose of heap statistics, the header counts towards the allocated
        // object size.
        let allocated_object_size: usize = if HeapObjectHeader::IsLargeObject_0(header) {
            LargePage::PayloadSize(LargePage::internal_From_BasePage_ptr_458e0(
                BasePage::internal_FromPayload_void_ptr_18f29(header as *mut rt::c_void),
            ))
        } else {
            HeapObjectHeader::AllocatedSize_0(header)
        };
        RecordObjectType(
            &raw mut (*this).type_name_to_index_map_,
            &raw mut (*(*this).current_page_stats_).object_statistics,
            header,
            allocated_object_size,
        );
        (*(*this).current_page_stats_).used_size_bytes =
            (*(*this).current_page_stats_).used_size_bytes.wrapping_add(allocated_object_size);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapStatisticsCollector {
    pub current_stats_: *mut HeapStatistics,
    pub current_space_stats_: *mut HeapStatistics_SpaceStatistics,
    pub current_page_stats_: *mut HeapStatistics_PageStatistics,
    /// Index from type name to final index in `HeapStats::type_names`.
    /// Canonicalizing based on `const void*` assuming stable addresses. If the
    /// implementation of `NameProvider` decides to return different type name
    /// c-strings, the final outcome is less compact.
    pub type_name_to_index_map_: unordered_map_const_void_ptr_usize,
}

impl rt::Destroy for HeapStatisticsCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut HeapStatisticsCollector) { HeapStatisticsCollector::dtor(this) }
}

impl HeapStatisticsCollector {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            current_stats_: std::ptr::null_mut::<HeapStatistics>(),
            current_space_stats_: std::ptr::null_mut::<HeapStatistics_SpaceStatistics>(),
            current_page_stats_: std::ptr::null_mut::<HeapStatistics_PageStatistics>(),
            type_name_to_index_map_: unordered_map_const_void_ptr_usize::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_const_void_ptr_usize::__Cr_dtor_0fbf7(&raw mut (*this).type_name_to_index_map_);
    }
}
