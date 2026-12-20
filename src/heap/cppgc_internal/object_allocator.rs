// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-allocator.cc, src/heap/cppgc-internal/object-allocator.h

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap::{heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::internal::caged_heap_local_data::{
    AgeTable, CagedHeapLocalData, age_table_adjacent_cards_policy, age_table_age,
};
use crate::include::cppgc::platform::{AllocationSampler, AllocationSampler_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::fence::atomic_thread_fence;
use crate::lib::__atomic::memory_order::memory_order_release;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__new::align_val_t::align_val_t;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::source_location::{
    __Cr_source_location___impl_value_7f1f7, __Cr_source_location___impl_value_f36a2, source_location,
};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8};
use crate::src::base::bounded_page_allocator::BoundedPageAllocator;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::base::macros::RoundUp_8_usize;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::free_list::{Filler, FreeList, FreeList_Block};
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollector_vtable};
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kLargeObjectSizeThreshold};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{
    GCConfig, collection_type, free_memory_handling, marking_config_is_forced_gc,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{
    BaseSpace, LargePageSpace, NormalPageSpace, NormalPageSpace_LinearAllocationBuffer,
};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::raw_heap::{RawHeap, RawHeap_RegularSpaceType, raw_heap_regular_space_type};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;

pub unsafe fn MarkRangeAsYoung(page: *mut BasePage, begin: *mut u8, end: *mut u8) {
    if !HeapBase::generational_gc_supported(BasePage::heap(page)) {
        return;
    }
    // Then, if the page is newly allocated, force the first and last cards to be
    // marked as young.
    let new_page = begin == BasePage::PayloadStart(page) && end == BasePage::PayloadEnd(page);
    let age_table = &raw mut (*CagedHeapLocalData::Get()).age_table;
    AgeTable::SetAgeForRange(
        age_table,
        CagedHeap::OffsetFromAddress_usize(begin as *const rt::c_void),
        CagedHeap::OffsetFromAddress_usize(end as *const rt::c_void),
        age_table_age::kYoung,
        if new_page { age_table_adjacent_cards_policy::kIgnore } else { age_table_adjacent_cards_policy::kConsider },
    );
    BasePage::set_as_containing_young_objects(page, true);
}

pub unsafe fn AddToFreeList(space: *mut NormalPageSpace, start: *mut u8, size: usize) {
    // No need for SetMemoryInaccessible() as LAB memory is retrieved as free
    // inaccessible memory.
    FreeList::Add(NormalPageSpace::free_list(space), FreeList_Block { address: start as *mut rt::c_void, size });
    // Concurrent marking may be running while the LAB is set up next to a live
    // object sharing the same cell in the bitmap.
    ObjectStartBitmap::SetBit::<1>(
        NormalPage::object_start_bitmap(NormalPage::internal_From_BasePage_ptr_53d57(
            BasePage::internal_FromPayload_void_ptr_18f29(start as *mut rt::c_void),
        )),
        start,
    );
}

pub unsafe fn ReplaceLinearAllocationBuffer(
    space: *mut NormalPageSpace,
    stats_collector: *mut StatsCollector,
    new_buffer: *mut u8,
    new_size: usize,
) {
    let lab = NormalPageSpace::linear_allocation_buffer(space);
    if (*lab).size() != 0 {
        AddToFreeList(space, (*lab).start(), (*lab).size());
        StatsCollector::NotifyExplicitFree(stats_collector, (*lab).size());
    }
    NormalPageSpace_LinearAllocationBuffer::Set(lab, new_buffer, new_size);
    if new_size != 0 {
        StatsCollector::NotifyAllocation(stats_collector, new_size);
        let page = NormalPage::internal_From_BasePage_ptr_53d57(BasePage::internal_FromPayload_void_ptr_18f29(
            new_buffer as *mut rt::c_void,
        ));
        // Concurrent marking may be running while the LAB is set up next to a live
        // object sharing the same cell in the bitmap.
        ObjectStartBitmap::ClearBit::<1>(NormalPage::object_start_bitmap(page), new_buffer);
        MarkRangeAsYoung(page as *mut BasePage, new_buffer, new_buffer.add(new_size));
    }
}

pub unsafe fn TryAllocateLargeObjectImpl(
    page_backend: *mut PageBackend,
    space: *mut LargePageSpace,
    size: usize,
) -> *mut LargePage {
    let mut page = LargePage::TryCreate(page_backend, space, size);
    if !page.is_null() {
        return page;
    }
    let sweeper = HeapBase::sweeper(RawHeap::heap(BaseSpace::raw_heap(space as *mut BaseSpace)));
    // Lazily sweep pages of this heap. This is not exhaustive to limit jank on
    // allocation.
    if Sweeper::SweepForAllocationIfRunning(sweeper, space as *mut BaseSpace, size, TimeDelta::FromMicroseconds(500))
        && !({
            page = LargePage::TryCreate(page_backend, space, size);
            page
        })
        .is_null()
    {
        return page;
    }
    // Before finishing all sweeping, finish sweeping of a given space which is
    // cheaper.
    if Sweeper::SweepForAllocationIfRunning(sweeper, space as *mut BaseSpace, size, TimeDelta::Max())
        && !({
            page = LargePage::TryCreate(page_backend, space, size);
            page
        })
        .is_null()
    {
        return page;
    }
    if Sweeper::FinishIfRunning(sweeper)
        && !({
            page = LargePage::TryCreate(page_backend, space, size);
            page
        })
        .is_null()
    {
        return page;
    }
    std::ptr::null_mut::<LargePage>()
}

pub unsafe fn TryAllocateLargeObject(
    page_backend: *mut PageBackend,
    space: *mut LargePageSpace,
    stats_collector: *mut StatsCollector,
    size: usize,
    gcinfo: u16,
) -> *mut rt::c_void {
    let page = TryAllocateLargeObjectImpl(page_backend, space, size);
    if page.is_null() {
        return std::ptr::null_mut::<rt::c_void>();
    }
    BaseSpace::AddPage(space as *mut BaseSpace, page as *mut BasePage);
    let header = LargePage::ObjectHeader(page);
    HeapObjectHeader::ctor(header, HeapObjectHeader::kLargeObjectSizeInHeader as usize, gcinfo);
    StatsCollector::NotifyAllocation(stats_collector, size);
    MarkRangeAsYoung(page as *mut BasePage, LargePage::PayloadStart(page), LargePage::PayloadEnd(page));
    HeapObjectHeader::ObjectStart(header) as *mut rt::c_void
}

impl ObjectAllocator {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut RawHeap,
        page_backend: *mut PageBackend,
        stats_collector: *mut StatsCollector,
        prefinalizer_handler: *mut PreFinalizerHandler,
        oom_handler: *mut FatalOutOfMemoryHandler,
        garbage_collector: *mut GarbageCollector,
        allocation_sampler: *mut AllocationSampler,
    ) {
        (*this).raw_heap_ = heap;
        (*this).page_backend_ = page_backend;
        (*this).stats_collector_ = stats_collector;
        (*this).prefinalizer_handler_ = prefinalizer_handler;
        (*this).oom_handler_ = oom_handler;
        (*this).garbage_collector_ = garbage_collector;
        (*this).allocation_sampler_ = allocation_sampler;
        (*this).allocation_timeout_ = __Cr_optional_15d95::<i32>::__Cr_new_fc009();
    }

    /// Called from the fast path LAB allocation when the LAB capacity cannot fit
    /// the allocation or a large object is requested. Use out parameter as
    /// `V8_PRESERVE_MOST` cannot handle non-void return values.
    ///
    /// Prefer using `OutOfLineAllocate()`.
    pub unsafe fn OutOfLineAllocateGCSafePoint(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        may_contain_mixins: ObjectAllocator_MayContainMixins,
        object: *mut *mut rt::c_void,
    ) {
        *object = Self::OutOfLineAllocateImpl(this, space, size, alignment, gcinfo, may_contain_mixins);
        StatsCollector::NotifySafePointForConservativeCollection((*this).stats_collector_);
        if PreFinalizerHandler::IsInvokingPreFinalizers((*this).prefinalizer_handler_) {
            // Objects allocated during pre finalizers should be allocated as black
            // since marking is already done. Atomics are not needed because there is
            // no concurrent marking in the background.
            HeapObjectHeader::MarkNonAtomic(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(*object));
            // Resetting the allocation buffer forces all further allocations in pre
            // finalizers to go through this slow path.
            ReplaceLinearAllocationBuffer(space, (*this).stats_collector_, std::ptr::null_mut::<u8>(), 0);
            PreFinalizerHandler::NotifyAllocationInPrefinalizer((*this).prefinalizer_handler_, size);
        }
    }

    /// Raw allocation, does not emit safepoint for conservative GC.
    pub unsafe fn OutOfLineAllocateImpl(
        this: *mut Self,
        space: *mut NormalPageSpace,
        mut size: usize,
        alignment: align_val_t,
        mut gcinfo: u16,
        may_contain_mixins: ObjectAllocator_MayContainMixins,
    ) -> *mut rt::c_void {
        // Out-of-line allocation allows for checking this is all situations.
        rt::check!(!Self::in_disallow_gc_scope(this), V8_Fatal, c"!in_disallow_gc_scope()");
        // If this allocation is big enough, allocate a large object.
        if size >= kLargeObjectSizeThreshold {
            let large_space = LargePageSpace::From(RawHeap::Space_RegularSpaceType(
                (*this).raw_heap_,
                raw_heap_regular_space_type::kLarge,
            ));
            // LargePage has a natural alignment that already satisfies
            // `kMaxSupportedAlignment`.
            let mut result =
                TryAllocateLargeObject((*this).page_backend_, large_space, (*this).stats_collector_, size, gcinfo);
            if result.is_null() {
                ((**((*this).garbage_collector_ as *const *const GarbageCollector_vtable)).RetryAllocate)(
                    (*this).garbage_collector_,
                    FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_48907(
                        &ObjectAllocator_OutOfLineAllocateImpl_Lambda_184 {
                            result: &raw mut result,
                            this_: this,
                            large_space,
                            size: &raw mut size,
                            gcinfo: &raw mut gcinfo,
                        },
                    ),
                );
            }
            if result.is_null() {
                let last_alloc_status =
                    BoundedPageAllocator::get_last_allocation_status(CagedHeap::page_allocator(CagedHeap::Instance()));
                rt::local!(suffix, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    suffix,
                    BoundedPageAllocator::AllocationStatusToString(last_alloc_status),
                    rt::zeroed!(allocator<i8>),
                );
                let _suffix = rt::guard(suffix);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    FatalOutOfMemoryHandler::call(
                        (*this).oom_handler_,
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_1.p(),
                                c"Oilpan: Large allocation. ".as_ptr(),
                                suffix,
                            );
                            t_1.live()
                        },
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_7f1f7.p(),
                        }),
                    )
                }
            }
            if !result.is_null() && !(*this).allocation_sampler_.is_null() {
                if ((**((*this).allocation_sampler_ as *const *const AllocationSampler_vtable)).OnAllocated)(
                    (*this).allocation_sampler_,
                    result,
                    size,
                ) {
                    HeapBase::AddSampledObject(
                        RawHeap::heap((*this).raw_heap_),
                        HeapObjectHeader::internal_FromObject_void_ptr_e86a1(result),
                    );
                }
            }
            return result;
        }
        let mut request_size = size;
        // Adjust size to be able to accommodate alignment.
        let dynamic_alignment = alignment;
        if dynamic_alignment != kAllocationGranularity {
            let _cmp = CmpEQImpl_usize_usize(2 * size_of::<HeapObjectHeader>(), dynamic_alignment);
            rt::check!(_cmp, V8_Fatal, c"2 * sizeof(HeapObjectHeader) == dynamic_alignment");
            request_size = request_size.wrapping_add(kAllocationGranularity);
        }
        let mut success = Self::TryRefillLinearAllocationBuffer(this, space, request_size);
        if !success {
            success = ((**((*this).garbage_collector_ as *const *const GarbageCollector_vtable)).RetryAllocate)(
                (*this).garbage_collector_,
                FunctionRef::<unsafe fn(usize) -> bool>::base_new_Lambda_Lambda_ref_102_3c2b4(
                    &ObjectAllocator_OutOfLineAllocateImpl_Lambda_221 {
                        this_: this,
                        space,
                        request_size: &raw mut request_size,
                    },
                ),
            );
        }
        if !success {
            let last_alloc_status =
                BoundedPageAllocator::get_last_allocation_status(CagedHeap::page_allocator(CagedHeap::Instance()));
            rt::local!(suffix, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                suffix,
                BoundedPageAllocator::AllocationStatusToString(last_alloc_status),
                rt::zeroed!(allocator<i8>),
            );
            let _suffix_2 = rt::guard(suffix);
            {
                rt::temp!(t_2, basic_string<i8>);
                FatalOutOfMemoryHandler::call(
                    (*this).oom_handler_,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"Oilpan: Normal allocation. ".as_ptr(), suffix);
                        t_2.live()
                    },
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f36a2.p() }),
                )
            }
        }
        // The allocation must succeed, as we just refilled the LAB.
        let mut result: *mut rt::c_void = if dynamic_alignment == kAllocationGranularity {
            if may_contain_mixins == object_allocator_may_contain_mixins::kYes {
                Self::AllocateObjectOnSpace_1(this, space, size, gcinfo)
            } else {
                Self::AllocateObjectOnSpace_0(this, space, size, gcinfo)
            }
        } else if may_contain_mixins == object_allocator_may_contain_mixins::kYes {
            Self::AllocateObjectOnSpace_1_align_val_t(this, space, size, alignment, gcinfo)
        } else {
            Self::AllocateObjectOnSpace_0_align_val_t(this, space, size, alignment, gcinfo)
        };
        rt::check!(!result.is_null(), V8_Fatal, c"result");
        if !(*this).allocation_sampler_.is_null() {
            if ((**((*this).allocation_sampler_ as *const *const AllocationSampler_vtable)).OnAllocated)(
                (*this).allocation_sampler_,
                result,
                size,
            ) {
                HeapBase::AddSampledObject(
                    RawHeap::heap((*this).raw_heap_),
                    HeapObjectHeader::internal_FromObject_void_ptr_e86a1(result),
                );
            }
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAllocator_OutOfLineAllocateImpl_Lambda_184 {
    pub result: *mut *mut rt::c_void,
    pub this_: *mut ObjectAllocator,
    pub large_space: *mut LargePageSpace,
    pub size: *mut usize,
    pub gcinfo: *mut u16,
}

impl ObjectAllocator_OutOfLineAllocateImpl_Lambda_184 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void {
        let p_1 = (*this).result;
        *p_1 = TryAllocateLargeObject(
            (*(*this).this_).page_backend_,
            (*this).large_space,
            (*(*this).this_).stats_collector_,
            *(*this).size,
            *(*this).gcinfo,
        );
        *p_1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAllocator_OutOfLineAllocateImpl_Lambda_221 {
    pub this_: *mut ObjectAllocator,
    pub space: *mut NormalPageSpace,
    pub request_size: *mut usize,
}

impl ObjectAllocator_OutOfLineAllocateImpl_Lambda_221 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ObjectAllocator::TryRefillLinearAllocationBuffer((*this).this_, (*this).space, *(*this).request_size)
    }
}

impl ObjectAllocator {
    pub unsafe fn ClampAndReplaceLinearAllocationBuffer(
        this: *mut Self,
        space: *mut NormalPageSpace,
        start: *mut u8,
        mut size: usize,
        requested_size: usize,
    ) {
        if !(*this).allocation_sampler_.is_null() {
            let sample_interval = RoundUp_8_usize(((**((*this).allocation_sampler_
                as *const *const AllocationSampler_vtable))
                .GetSampleInterval)((*this).allocation_sampler_));
            let target_size = sample_interval.max(requested_size);
            if sample_interval > 0 && size > target_size {
                // Use only the first `target_size` bytes as the LAB payload and return
                // the remainder to the free list to trigger a sample on the next
                // interval.
                AddToFreeList(space, start.add(target_size), size.wrapping_sub(target_size));
                size = target_size;
            }
        }
        ReplaceLinearAllocationBuffer(space, (*this).stats_collector_, start, size);
    }

    pub unsafe fn TryExpandAndRefillLinearAllocationBuffer(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
    ) -> bool {
        let new_page = NormalPage::TryCreate((*this).page_backend_, space);
        if new_page.is_null() {
            return false;
        }
        BaseSpace::AddPage(space as *mut BaseSpace, new_page as *mut BasePage);
        Self::ClampAndReplaceLinearAllocationBuffer(
            this,
            space,
            NormalPage::PayloadStart(new_page),
            NormalPage::PayloadSize(),
            size,
        );
        true
    }

    pub unsafe fn TryRefillLinearAllocationBuffer(this: *mut Self, space: *mut NormalPageSpace, size: usize) -> bool {
        // Try to allocate from the freelist.
        if Self::TryRefillLinearAllocationBufferFromFreeList(this, space, size) {
            return true;
        }
        let sweeper = HeapBase::sweeper(RawHeap::heap((*this).raw_heap_));
        // Lazily sweep pages of this heap. This is not exhaustive to limit jank on
        // allocation. Allocation from the free list may still fail as actual  buckets
        // are not exhaustively searched for a suitable block. Instead, buckets are
        // tested from larger sizes that are guaranteed to fit the block to smaller
        // bucket sizes that may only potentially fit the block. For the bucket that
        // may exactly fit the allocation of `size` bytes (no overallocation), only
        // the first entry is checked.
        if Sweeper::SweepForAllocationIfRunning(
            sweeper,
            space as *mut BaseSpace,
            size,
            TimeDelta::FromMicroseconds(500),
        ) && Self::TryRefillLinearAllocationBufferFromFreeList(this, space, size)
        {
            return true;
        }
        // Sweeping was off or did not yield in any memory within limited
        // contributing. We expand at this point as that's cheaper than possibly
        // continuing sweeping the whole heap.
        if Self::TryExpandAndRefillLinearAllocationBuffer(this, space, size) {
            return true;
        }
        // Expansion failed. Before finishing all sweeping, finish sweeping of a given
        // space which is cheaper.
        if Sweeper::SweepForAllocationIfRunning(sweeper, space as *mut BaseSpace, size, TimeDelta::Max())
            && Self::TryRefillLinearAllocationBufferFromFreeList(this, space, size)
        {
            return true;
        }
        // Heap expansion and sweeping of a space failed. At this point the caller
        // could run OOM or do a full GC which needs to finish sweeping if it's
        // running. Hence, we may as well finish sweeping here. Note that this is
        // possibly very expensive but not more expensive than running a full GC as
        // the alternative is OOM.
        if Sweeper::FinishIfRunning(sweeper) {
            // Sweeping may have added memory to the free list.
            if Self::TryRefillLinearAllocationBufferFromFreeList(this, space, size) {
                return true;
            }
            // Sweeping may have freed pages completely.
            if Self::TryExpandAndRefillLinearAllocationBuffer(this, space, size) {
                return true;
            }
        }
        false
    }

    pub unsafe fn TryRefillLinearAllocationBufferFromFreeList(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
    ) -> bool {
        let entry = FreeList::Allocate(NormalPageSpace::free_list(space), size);
        if entry.address.is_null() {
            return false;
        }
        // Assume discarded memory on that page is now zero.
        let page =
            NormalPage::internal_From_BasePage_ptr_53d57(BasePage::internal_FromPayload_void_ptr_18f29(entry.address));
        if BasePage::discarded_memory(page as *const BasePage) != 0 {
            StatsCollector::DecrementDiscardedMemory(
                (*this).stats_collector_,
                BasePage::discarded_memory(page as *const BasePage),
            );
            BasePage::ResetDiscardedMemory(page as *mut BasePage);
        }
        Self::ClampAndReplaceLinearAllocationBuffer(this, space, entry.address as *mut u8, entry.size, size);
        true
    }

    pub unsafe fn ResetLinearAllocationBuffers(this: *mut Self) {
        let mut visitor = ObjectAllocator_ResetLinearAllocationBuffers_Resetter::new((*this).stats_collector_);
        HeapVisitor::<ObjectAllocator_ResetLinearAllocationBuffers_Resetter>::internal_Traverse_RawHeap_ref_53242(
            &raw mut visitor as *mut HeapVisitor<ObjectAllocator_ResetLinearAllocationBuffers_Resetter>,
            (*this).raw_heap_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAllocator_ResetLinearAllocationBuffers_Resetter {
    pub stats_collector_: *mut StatsCollector,
}

impl ObjectAllocator_ResetLinearAllocationBuffers_Resetter {
    #[inline]
    pub unsafe fn new(stats: *mut StatsCollector) -> Self { Self { stats_collector_: stats } }

    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { true }

    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        ReplaceLinearAllocationBuffer(space, (*this).stats_collector_, std::ptr::null_mut::<u8>(), 0);
        true
    }
}

impl ObjectAllocator {
    pub unsafe fn MarkAllPagesAsYoung(this: *mut Self) {
        let mut visitor = rt::room!(ObjectAllocator_MarkAllPagesAsYoung_YoungMarker);
        HeapVisitor::<ObjectAllocator_MarkAllPagesAsYoung_YoungMarker>::internal_Traverse_RawHeap_ref_6c552(
            &raw mut visitor as *mut HeapVisitor<ObjectAllocator_MarkAllPagesAsYoung_YoungMarker>,
            (*this).raw_heap_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAllocator_MarkAllPagesAsYoung_YoungMarker {
    pub _empty: u8,
}

impl ObjectAllocator_MarkAllPagesAsYoung_YoungMarker {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        MarkRangeAsYoung(page as *mut BasePage, NormalPage::PayloadStart(page), NormalPage::PayloadEnd(page));
        true
    }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        MarkRangeAsYoung(page as *mut BasePage, LargePage::PayloadStart(page), LargePage::PayloadEnd(page));
        true
    }
}

impl ObjectAllocator {
    pub unsafe fn in_disallow_gc_scope(this: *const Self) -> bool {
        let this_1 = RawHeap::heap((*this).raw_heap_) as *const HeapBase;
        HeapBase::IsGCForbidden(this_1)
    }

    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) {
        (*this).allocation_timeout_ = ((**((*this).garbage_collector_ as *const *const GarbageCollector_vtable))
            .UpdateAllocationTimeout)((*this).garbage_collector_);
    }

    pub unsafe fn TriggerGCOnAllocationTimeoutIfNeeded(this: *mut Self) {
        if !(*this).allocation_timeout_.__Cr_to_bool_const_b2e93() {
            return;
        }
        let p_1 = __Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut (*this).allocation_timeout_);
        *p_1 = (*p_1).wrapping_sub(1);
        if *p_1 == 0 {
            ((**((*this).garbage_collector_ as *const *const GarbageCollector_vtable)).CollectGarbage)(
                (*this).garbage_collector_,
                GCConfig {
                    collection_type: collection_type::kMajor,
                    stack_state: embedder_stack_state::kMayContainHeapPointers,
                    marking_type: heap_marking_type::kAtomic,
                    sweeping_type: heap_sweeping_type::kIncrementalAndConcurrent,
                    free_memory_handling: free_memory_handling::kReleaseMemory,
                    is_forced_gc: marking_config_is_forced_gc::kNotForced,
                },
            );
            (*this).allocation_timeout_ = ((**((*this).garbage_collector_ as *const *const GarbageCollector_vtable))
                .UpdateAllocationTimeout)((*this).garbage_collector_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationHandle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAllocator {
    pub raw_heap_: *mut RawHeap,
    pub page_backend_: *mut PageBackend,
    pub stats_collector_: *mut StatsCollector,
    pub prefinalizer_handler_: *mut PreFinalizerHandler,
    pub oom_handler_: *mut FatalOutOfMemoryHandler,
    pub garbage_collector_: *mut GarbageCollector,
    pub allocation_sampler_: *mut AllocationSampler,
    /// Specifies how many allocations should be performed until triggering a
    /// garbage collection.
    pub allocation_timeout_: __Cr_optional_15d95<i32>,
}

pub type ObjectAllocator_MayContainMixins = i32;
pub mod object_allocator_may_contain_mixins {
    pub const kNo: i32 = 0;
    pub const kYes: i32 = 1;
}

impl ObjectAllocator {
    pub const kSmallestSpaceSize: usize = 32;

    #[inline]
    pub unsafe fn get_allocation_timeout_for_testing(this: *const Self) -> i32 {
        *__Cr_optional_15d95::<i32>::__Cr_op_deref_const_d5249(&raw const (*this).allocation_timeout_)
    }

    #[inline]
    pub unsafe fn AllocateObject_0(this: *mut Self, size: usize, gcinfo: u16) -> *mut rt::c_void {
        Self::TriggerGCOnAllocationTimeoutIfNeeded(this);
        let allocation_size = RoundUp_8_usize(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::GetInitialSpaceIndexForSize(allocation_size);
        Self::AllocateObjectOnSpace_0(
            this,
            NormalPageSpace::internal_From_BaseSpace_ref_23387(RawHeap::Space_RegularSpaceType(
                (*this).raw_heap_,
                type_,
            )),
            allocation_size,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn AllocateObject_1(this: *mut Self, size: usize, gcinfo: u16) -> *mut rt::c_void {
        Self::TriggerGCOnAllocationTimeoutIfNeeded(this);
        let allocation_size = RoundUp_8_usize(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::GetInitialSpaceIndexForSize(allocation_size);
        Self::AllocateObjectOnSpace_1(
            this,
            NormalPageSpace::internal_From_BaseSpace_ref_23387(RawHeap::Space_RegularSpaceType(
                (*this).raw_heap_,
                type_,
            )),
            allocation_size,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn AllocateObject_0_usize_align_val_t_u16_151(
        this: *mut Self,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        Self::TriggerGCOnAllocationTimeoutIfNeeded(this);
        let allocation_size = RoundUp_8_usize(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::GetInitialSpaceIndexForSize(allocation_size);
        Self::AllocateObjectOnSpace_0_align_val_t(
            this,
            NormalPageSpace::internal_From_BaseSpace_ref_23387(RawHeap::Space_RegularSpaceType(
                (*this).raw_heap_,
                type_,
            )),
            allocation_size,
            alignment,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn AllocateObject_1_usize_align_val_t_u16_151(
        this: *mut Self,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        Self::TriggerGCOnAllocationTimeoutIfNeeded(this);
        let allocation_size = RoundUp_8_usize(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::GetInitialSpaceIndexForSize(allocation_size);
        Self::AllocateObjectOnSpace_1_align_val_t(
            this,
            NormalPageSpace::internal_From_BaseSpace_ref_23387(RawHeap::Space_RegularSpaceType(
                (*this).raw_heap_,
                type_,
            )),
            allocation_size,
            alignment,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn AllocateObject_0_CustomSpaceIndex(
        this: *mut Self,
        size: usize,
        gcinfo: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void {
        Self::TriggerGCOnAllocationTimeoutIfNeeded(this);
        let allocation_size = RoundUp_8_usize(size.wrapping_add(size_of::<HeapObjectHeader>()));
        Self::AllocateObjectOnSpace_0(
            this,
            NormalPageSpace::internal_From_BaseSpace_ref_23387(RawHeap::CustomSpace((*this).raw_heap_, space_index)),
            allocation_size,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn AllocateObject_1_CustomSpaceIndex(
        this: *mut Self,
        size: usize,
        gcinfo: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void {
        Self::TriggerGCOnAllocationTimeoutIfNeeded(this);
        let allocation_size = RoundUp_8_usize(size.wrapping_add(size_of::<HeapObjectHeader>()));
        Self::AllocateObjectOnSpace_1(
            this,
            NormalPageSpace::internal_From_BaseSpace_ref_23387(RawHeap::CustomSpace((*this).raw_heap_, space_index)),
            allocation_size,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn AllocateObject_0_usize_align_val_t_u16_CustomSpaceIndex_193(
        this: *mut Self,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void {
        Self::TriggerGCOnAllocationTimeoutIfNeeded(this);
        let allocation_size = RoundUp_8_usize(size.wrapping_add(size_of::<HeapObjectHeader>()));
        Self::AllocateObjectOnSpace_0_align_val_t(
            this,
            NormalPageSpace::internal_From_BaseSpace_ref_23387(RawHeap::CustomSpace((*this).raw_heap_, space_index)),
            allocation_size,
            alignment,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn AllocateObject_1_usize_align_val_t_u16_CustomSpaceIndex_193(
        this: *mut Self,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void {
        Self::TriggerGCOnAllocationTimeoutIfNeeded(this);
        let allocation_size = RoundUp_8_usize(size.wrapping_add(size_of::<HeapObjectHeader>()));
        Self::AllocateObjectOnSpace_1_align_val_t(
            this,
            NormalPageSpace::internal_From_BaseSpace_ref_23387(RawHeap::CustomSpace((*this).raw_heap_, space_index)),
            allocation_size,
            alignment,
            gcinfo,
        )
    }

    /// Returns the initially tried SpaceType to allocate an object of |size| bytes
    /// on. Returns the largest regular object size bucket for large objects.
    #[inline]
    pub unsafe fn GetInitialSpaceIndexForSize(size: usize) -> RawHeap_RegularSpaceType {
        const { assert!(Self::kSmallestSpaceSize == 32, "should be half the next larger size") };
        if size < 64 {
            if size < Self::kSmallestSpaceSize {
                return raw_heap_regular_space_type::kNormal1;
            }
            return raw_heap_regular_space_type::kNormal2;
        }
        if size < 128 {
            return raw_heap_regular_space_type::kNormal3;
        }
        raw_heap_regular_space_type::kNormal4
    }

    #[inline]
    pub unsafe fn OutOfLineAllocate(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        may_contain_mixins: ObjectAllocator_MayContainMixins,
    ) -> *mut rt::c_void {
        let mut object = std::ptr::null_mut::<rt::c_void>();
        Self::OutOfLineAllocateGCSafePoint(this, space, size, alignment, gcinfo, may_contain_mixins, &raw mut object);
        object
    }

    #[inline]
    pub unsafe fn AllocateObjectOnSpace_0_align_val_t(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        // The APIs are set up to support general alignment. Since we want to keep
        // track of the actual usage there the alignment support currently only covers
        // double-world alignment (8 bytes on 32bit and 16 bytes on 64bit
        // architectures). This is enforced on the public API via static_asserts
        // against alignof(T).
        let kAlignmentMask: usize = 2 * kAllocationGranularity - 1;
        let kPaddingSize: usize = 2 * kAllocationGranularity - size_of::<HeapObjectHeader>();
        let current_lab = NormalPageSpace::linear_allocation_buffer(space);
        let current_lab_size = (*current_lab).size();
        // Case 1: The LAB fits the request and the LAB start is already properly
        // aligned.
        let mut lab_allocation_will_succeed = current_lab_size >= size
            && ((*current_lab).start().add(size_of::<HeapObjectHeader>()) as usize & kAlignmentMask) == 0;
        // Case 2: The LAB fits an extended request to manually align the second
        // allocation.
        if !lab_allocation_will_succeed && current_lab_size >= size.wrapping_add(kPaddingSize) {
            let filler_memory =
                NormalPageSpace_LinearAllocationBuffer::Allocate(current_lab, kPaddingSize) as *mut rt::c_void;
            Filler::CreateAt(filler_memory, kPaddingSize);
            lab_allocation_will_succeed = true;
        }
        if !lab_allocation_will_succeed {
            return Self::OutOfLineAllocate(this, space, size, alignment, gcinfo, 0);
        }
        let object = Self::AllocateObjectOnSpace_0(this, space, size, gcinfo);
        object
    }

    #[inline]
    pub unsafe fn AllocateObjectOnSpace_1_align_val_t(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        // The APIs are set up to support general alignment. Since we want to keep
        // track of the actual usage there the alignment support currently only covers
        // double-world alignment (8 bytes on 32bit and 16 bytes on 64bit
        // architectures). This is enforced on the public API via static_asserts
        // against alignof(T).
        let kAlignmentMask: usize = 2 * kAllocationGranularity - 1;
        let kPaddingSize: usize = 2 * kAllocationGranularity - size_of::<HeapObjectHeader>();
        let current_lab = NormalPageSpace::linear_allocation_buffer(space);
        let current_lab_size = (*current_lab).size();
        // Case 1: The LAB fits the request and the LAB start is already properly
        // aligned.
        let mut lab_allocation_will_succeed = current_lab_size >= size
            && ((*current_lab).start().add(size_of::<HeapObjectHeader>()) as usize & kAlignmentMask) == 0;
        // Case 2: The LAB fits an extended request to manually align the second
        // allocation.
        if !lab_allocation_will_succeed && current_lab_size >= size.wrapping_add(kPaddingSize) {
            let filler_memory =
                NormalPageSpace_LinearAllocationBuffer::Allocate(current_lab, kPaddingSize) as *mut rt::c_void;
            Filler::CreateAt(filler_memory, kPaddingSize);
            lab_allocation_will_succeed = true;
        }
        if !lab_allocation_will_succeed {
            return Self::OutOfLineAllocate(this, space, size, alignment, gcinfo, 1);
        }
        let object = Self::AllocateObjectOnSpace_1(this, space, size, gcinfo);
        object
    }

    #[inline]
    pub unsafe fn AllocateObjectOnSpace_0(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        let current_lab = NormalPageSpace::linear_allocation_buffer(space);
        if (*current_lab).size() < size {
            return Self::OutOfLineAllocate(this, space, size, kAllocationGranularity, gcinfo, 0);
        }
        let raw = NormalPageSpace_LinearAllocationBuffer::Allocate(current_lab, size) as *mut rt::c_void;
        let header = raw as *mut HeapObjectHeader;
        HeapObjectHeader::ctor(header, size, gcinfo);
        HeapObjectHeader::ObjectStart(header) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn AllocateObjectOnSpace_1(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        let current_lab = NormalPageSpace::linear_allocation_buffer(space);
        if (*current_lab).size() < size {
            return Self::OutOfLineAllocate(this, space, size, kAllocationGranularity, gcinfo, 1);
        }
        let raw = NormalPageSpace_LinearAllocationBuffer::Allocate(current_lab, size) as *mut rt::c_void;
        let header = raw as *mut HeapObjectHeader;
        HeapObjectHeader::ctor(header, size, gcinfo);
        // Only set the bit for mixins to make sure the concurrent marker may find
        // them.
        ObjectStartBitmap::SetBit::<1>(
            NormalPage::object_start_bitmap(NormalPage::internal_From_BasePage_ptr_53d57(
                BasePage::internal_FromPayload_void_ptr_18f29(header as *mut rt::c_void),
            )),
            header as *const u8,
        );
        atomic_thread_fence(memory_order_release);
        HeapObjectHeader::ObjectStart(header) as *mut rt::c_void
    }
}
