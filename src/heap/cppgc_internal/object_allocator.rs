// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-allocator.cc, src/heap/cppgc-internal/object-allocator.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::internal::caged_heap_local_data::{
    AdjacentCardsPolicy, AgeTable, AgeTableAge, CagedHeapLocalData,
};
use crate::include::cppgc::platform::{AllocationSampler, AllocationSamplerVtable};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{MEMORY_ORDER_RELEASE, atomic_thread_fence};
use crate::lib::memory::allocator;
use crate::lib::new::align_val_t;
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_220_VALUE, SOURCE_LOCATION_IMPL_30_VALUE, source_location};
use crate::lib::string::{add_str, basic_string};
use crate::src::api::api::Call;
use crate::src::base::bounded_page_allocator::BoundedPageAllocator;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_2, check_eq_3};
use crate::src::base::macros::round_up;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::free_list::{Filler, FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::garbage_collector::{GarbageCollector, GarbageCollectorVtable};
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, VisitLargePage, VisitNormalPage};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, LinearAllocationBuffer, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_statistics_collector::{VisitLargePageSpace, VisitNormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::raw_heap::{RawHeap, RegularSpaceType};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationHandle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAllocator {
    pub raw_heap: *mut RawHeap,
    pub page_backend: *mut PageBackend,
    pub stats_collector: *mut StatsCollector,
    pub prefinalizer_handler: *mut PreFinalizerHandler,
    pub oom_handler: *mut FatalOutOfMemoryHandler,
    pub garbage_collector: *mut GarbageCollector,
    pub allocation_sampler: *mut AllocationSampler,
    /// Specifies how many allocations should be performed until triggering a
    /// garbage collection.
    pub allocation_timeout: optional<i32>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MayContainMixins {
    No,
    Yes,
}

impl MayContainMixins {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn may_contain_mixins(number: i32) -> Self {
        if !matches!(number, 0..=1) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ObjectAllocator {
    pub const SMALLEST_SPACE_SIZE: usize = 32;

    #[inline]
    pub unsafe fn get_allocation_timeout_for_testing(this: *const Self) -> i32 {
        *optional::<i32>::deref(&raw const (*this).allocation_timeout)
    }

    #[inline]
    pub unsafe fn allocate_object<const MAY_CONTAIN_MIXINS: i32>(
        this: *mut Self,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void
    where
        Self: AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>,
    {
        Self::trigger_gc_on_allocation_timeout_if_needed(this);
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::get_initial_space_index_for_size(allocation_size);
        <Self as AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>>::allocate_object_on_space(
            this,
            NormalPageSpace::from(RawHeap::space((*this).raw_heap, type_)),
            allocation_size,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn allocate_object_align_val_t<const MAY_CONTAIN_MIXINS: i32>(
        this: *mut Self,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
    ) -> *mut rt::c_void
    where
        Self: AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>,
    {
        Self::trigger_gc_on_allocation_timeout_if_needed(this);
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::get_initial_space_index_for_size(allocation_size);
        Self::allocate_object_on_space_align_val_t::<MAY_CONTAIN_MIXINS>(
            this,
            NormalPageSpace::from(RawHeap::space((*this).raw_heap, type_)),
            allocation_size,
            alignment,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn allocate_object_with_space_index<const MAY_CONTAIN_MIXINS: i32>(
        this: *mut Self,
        size: usize,
        gcinfo: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void
    where
        Self: AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>,
    {
        Self::trigger_gc_on_allocation_timeout_if_needed(this);
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        <Self as AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>>::allocate_object_on_space(
            this,
            NormalPageSpace::from(RawHeap::custom_space((*this).raw_heap, space_index)),
            allocation_size,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn allocate_object_align_val_t_with_space_index<const MAY_CONTAIN_MIXINS: i32>(
        this: *mut Self,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        space_index: CustomSpaceIndex,
    ) -> *mut rt::c_void
    where
        Self: AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>,
    {
        Self::trigger_gc_on_allocation_timeout_if_needed(this);
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        Self::allocate_object_on_space_align_val_t::<MAY_CONTAIN_MIXINS>(
            this,
            NormalPageSpace::from(RawHeap::custom_space((*this).raw_heap, space_index)),
            allocation_size,
            alignment,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn allocate_object_on_space_align_val_t<const A0: i32>(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
    ) -> *mut rt::c_void
    where
        Self: AllocateObjectOnSpace<A0>,
    {
        // The APIs are set up to support general alignment. Since we want to keep
        // track of the actual usage there the alignment support currently only covers
        // double-world alignment (8 bytes on 32bit and 16 bytes on 64bit
        // architectures). This is enforced on the public API via static_asserts
        // against alignof(T).
        let alignment_mask: usize = 2 * ALLOCATION_GRANULARITY - 1;
        let padding_size: usize = 2 * ALLOCATION_GRANULARITY - size_of::<HeapObjectHeader>();
        let current_lab = NormalPageSpace::linear_allocation_buffer(space);
        let current_lab_size = (*current_lab).size();
        // Case 1: The LAB fits the request and the LAB start is already properly
        // aligned.
        let mut lab_allocation_will_succeed = current_lab_size >= size
            && ((*current_lab).start().add(size_of::<HeapObjectHeader>()) as usize & alignment_mask) == 0;
        // Case 2: The LAB fits an extended request to manually align the second
        // allocation.
        if !lab_allocation_will_succeed && current_lab_size >= size.wrapping_add(padding_size) {
            let filler_memory = LinearAllocationBuffer::allocate(current_lab, padding_size) as *mut rt::c_void;
            Filler::create_at(filler_memory, padding_size);
            lab_allocation_will_succeed = true;
        }
        if !lab_allocation_will_succeed {
            return Self::out_of_line_allocate(
                this,
                space,
                size,
                alignment,
                gcinfo,
                MayContainMixins::may_contain_mixins(A0),
            );
        }
        let object = <Self as AllocateObjectOnSpace<A0>>::allocate_object_on_space(this, space, size, gcinfo);
        object
    }

    /// Returns the initially tried SpaceType to allocate an object of |size| bytes
    /// on. Returns the largest regular object size bucket for large objects.
    #[inline]
    pub unsafe fn get_initial_space_index_for_size(size: usize) -> RegularSpaceType {
        const { assert!(Self::SMALLEST_SPACE_SIZE == 32, "should be half the next larger size") };
        if size < 64 {
            if size < Self::SMALLEST_SPACE_SIZE {
                return RegularSpaceType::Normal1;
            }
            return RegularSpaceType::Normal2;
        }
        if size < 128 {
            return RegularSpaceType::Normal3;
        }
        RegularSpaceType::Normal4
    }

    #[inline]
    pub unsafe fn out_of_line_allocate(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        may_contain_mixins: MayContainMixins,
    ) -> *mut rt::c_void {
        let mut object = std::ptr::null_mut::<rt::c_void>();
        Self::out_of_line_allocate_gc_safe_point(
            this,
            space,
            size,
            alignment,
            gcinfo,
            may_contain_mixins,
            &raw mut object,
        );
        object
    }
}

pub trait AllocateObjectOnSpace<const A0: i32>: Sized {
    unsafe fn allocate_object_on_space(
        this: *mut ObjectAllocator,
        space: *mut NormalPageSpace,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void;
}

impl ObjectAllocator {
    #[inline]
    pub unsafe fn allocate_object_on_space_no(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        let current_lab = NormalPageSpace::linear_allocation_buffer(space);
        if (*current_lab).size() < size {
            return Self::out_of_line_allocate(this, space, size, ALLOCATION_GRANULARITY, gcinfo, MayContainMixins::No);
        }
        let raw = LinearAllocationBuffer::allocate(current_lab, size) as *mut rt::c_void;
        let header = raw as *mut HeapObjectHeader;
        HeapObjectHeader::construct(header, size, gcinfo);
        HeapObjectHeader::object_start(header) as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn allocate_object_on_space_yes(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        let current_lab = NormalPageSpace::linear_allocation_buffer(space);
        if (*current_lab).size() < size {
            return Self::out_of_line_allocate(
                this,
                space,
                size,
                ALLOCATION_GRANULARITY,
                gcinfo,
                MayContainMixins::Yes,
            );
        }
        let raw = LinearAllocationBuffer::allocate(current_lab, size) as *mut rt::c_void;
        let header = raw as *mut HeapObjectHeader;
        HeapObjectHeader::construct(header, size, gcinfo);
        // Only set the bit for mixins to make sure the concurrent marker may find
        // them.
        ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(
            NormalPage::object_start_bitmap(NormalPage::from(BasePage::from_payload(header as *mut rt::c_void))),
            header as *const u8,
        );
        atomic_thread_fence(MEMORY_ORDER_RELEASE);
        HeapObjectHeader::object_start(header) as *mut rt::c_void
    }
}

impl AllocateObjectOnSpace<{ MayContainMixins::No as i32 }> for ObjectAllocator {
    #[inline(always)]
    unsafe fn allocate_object_on_space(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object_on_space_no(this, space, size, gcinfo)
    }
}

impl AllocateObjectOnSpace<{ MayContainMixins::Yes as i32 }> for ObjectAllocator {
    #[inline(always)]
    unsafe fn allocate_object_on_space(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        ObjectAllocator::allocate_object_on_space_yes(this, space, size, gcinfo)
    }
}

pub unsafe fn mark_range_as_young(page: *mut BasePage, begin: *mut u8, end: *mut u8) {
    if !HeapBase::generational_gc_supported(BasePage::heap(page)) {
        return;
    }
    // Then, if the page is newly allocated, force the first and last cards to be
    // marked as young.
    let new_page = begin == BasePage::payload_start(page) && end == BasePage::payload_end(page);
    let age_table = &raw mut (*CagedHeapLocalData::get()).age_table;
    AgeTable::set_age_for_range(
        age_table,
        CagedHeap::offset_from_address(begin as *const rt::c_void),
        CagedHeap::offset_from_address(end as *const rt::c_void),
        AgeTableAge::Young,
        if new_page { AdjacentCardsPolicy::Ignore } else { AdjacentCardsPolicy::Consider },
    );
    BasePage::set_as_containing_young_objects(page, true);
}

pub unsafe fn add_to_free_list(space: *mut NormalPageSpace, start: *mut u8, size: usize) {
    // No need for set_memory_inaccessible() as LAB memory is retrieved as free
    // inaccessible memory.
    FreeList::add(NormalPageSpace::free_list(space), FreeListBlock { address: start as *mut rt::c_void, size });
    // Concurrent marking may be running while the LAB is set up next to a live
    // object sharing the same cell in the bitmap.
    ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(
        NormalPage::object_start_bitmap(NormalPage::from(BasePage::from_payload(start as *mut rt::c_void))),
        start,
    );
}

pub unsafe fn replace_linear_allocation_buffer(
    space: *mut NormalPageSpace,
    stats_collector: *mut StatsCollector,
    new_buffer: *mut u8,
    new_size: usize,
) {
    let lab = NormalPageSpace::linear_allocation_buffer(space);
    if (*lab).size() != 0 {
        add_to_free_list(space, (*lab).start(), (*lab).size());
        StatsCollector::notify_explicit_free(stats_collector, (*lab).size());
    }
    LinearAllocationBuffer::set(lab, new_buffer, new_size);
    if new_size != 0 {
        StatsCollector::notify_allocation(stats_collector, new_size);
        let page = NormalPage::from(BasePage::from_payload(new_buffer as *mut rt::c_void));
        // Concurrent marking may be running while the LAB is set up next to a live
        // object sharing the same cell in the bitmap.
        ObjectStartBitmap::clear_bit::<{ AccessMode::Atomic as u8 }>(NormalPage::object_start_bitmap(page), new_buffer);
        mark_range_as_young(page as *mut BasePage, new_buffer, new_buffer.add(new_size));
    }
}

pub unsafe fn try_allocate_large_object_impl(
    page_backend: *mut PageBackend,
    space: *mut LargePageSpace,
    size: usize,
) -> *mut LargePage {
    let mut page = LargePage::try_create(page_backend, space, size);
    if !page.is_null() {
        return page;
    }
    let sweeper = HeapBase::sweeper(RawHeap::heap(BaseSpace::raw_heap(space as *mut BaseSpace)));
    // Lazily sweep pages of this heap. This is not exhaustive to limit jank on
    // allocation.
    if Sweeper::sweep_for_allocation_if_running(
        sweeper,
        space as *mut BaseSpace,
        size,
        TimeDelta::from_microseconds(500),
    ) && !({
        page = LargePage::try_create(page_backend, space, size);
        page
    })
    .is_null()
    {
        return page;
    }
    // Before finishing all sweeping, finish sweeping of a given space which is
    // cheaper.
    if Sweeper::sweep_for_allocation_if_running(sweeper, space as *mut BaseSpace, size, TimeDelta::max())
        && !({
            page = LargePage::try_create(page_backend, space, size);
            page
        })
        .is_null()
    {
        return page;
    }
    if Sweeper::finish_if_running(sweeper)
        && !({
            page = LargePage::try_create(page_backend, space, size);
            page
        })
        .is_null()
    {
        return page;
    }
    std::ptr::null_mut::<LargePage>()
}

pub unsafe fn try_allocate_large_object(
    page_backend: *mut PageBackend,
    space: *mut LargePageSpace,
    stats_collector: *mut StatsCollector,
    size: usize,
    gcinfo: u16,
) -> *mut rt::c_void {
    let page = try_allocate_large_object_impl(page_backend, space, size);
    if page.is_null() {
        return std::ptr::null_mut::<rt::c_void>();
    }
    BaseSpace::add_page(space as *mut BaseSpace, page as *mut BasePage);
    let header = LargePage::object_header(page);
    HeapObjectHeader::construct(header, HeapObjectHeader::LARGE_OBJECT_SIZE_IN_HEADER as usize, gcinfo);
    StatsCollector::notify_allocation(stats_collector, size);
    mark_range_as_young(page as *mut BasePage, LargePage::payload_start(page), LargePage::payload_end(page));
    HeapObjectHeader::object_start(header) as *mut rt::c_void
}

impl ObjectAllocator {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut RawHeap,
        page_backend: *mut PageBackend,
        stats_collector: *mut StatsCollector,
        prefinalizer_handler: *mut PreFinalizerHandler,
        oom_handler: *mut FatalOutOfMemoryHandler,
        garbage_collector: *mut GarbageCollector,
        allocation_sampler: *mut AllocationSampler,
    ) {
        (*this).raw_heap = heap;
        (*this).page_backend = page_backend;
        (*this).stats_collector = stats_collector;
        (*this).prefinalizer_handler = prefinalizer_handler;
        (*this).oom_handler = oom_handler;
        (*this).garbage_collector = garbage_collector;
        (*this).allocation_sampler = allocation_sampler;
        (*this).allocation_timeout = optional::<i32>::new_2();
    }

    /// Called from the fast path LAB allocation when the LAB capacity cannot fit
    /// the allocation or a large object is requested. Use out parameter as
    /// `V8_PRESERVE_MOST` cannot handle non-void return values.
    ///
    /// Prefer using `out_of_line_allocate()`.
    pub unsafe fn out_of_line_allocate_gc_safe_point(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        may_contain_mixins: MayContainMixins,
        object: *mut *mut rt::c_void,
    ) {
        *object = Self::out_of_line_allocate_impl(this, space, size, alignment, gcinfo, may_contain_mixins);
        StatsCollector::notify_safe_point_for_conservative_collection((*this).stats_collector);
        if PreFinalizerHandler::is_invoking_pre_finalizers((*this).prefinalizer_handler) {
            // Objects allocated during pre finalizers should be allocated as black
            // since marking is already done. Atomics are not needed because there is
            // no concurrent marking in the background.
            HeapObjectHeader::mark_non_atomic(HeapObjectHeader::from_object(*object));
            // Resetting the allocation buffer forces all further allocations in pre
            // finalizers to go through this slow path.
            replace_linear_allocation_buffer(space, (*this).stats_collector, std::ptr::null_mut::<u8>(), 0);
            PreFinalizerHandler::notify_allocation_in_prefinalizer((*this).prefinalizer_handler, size);
        }
    }

    /// Raw allocation, does not emit safepoint for conservative GC.
    pub unsafe fn out_of_line_allocate_impl(
        this: *mut Self,
        space: *mut NormalPageSpace,
        mut size: usize,
        alignment: align_val_t,
        mut gcinfo: u16,
        may_contain_mixins: MayContainMixins,
    ) -> *mut rt::c_void {
        // Out-of-line allocation allows for checking this is all situations.
        check!(!Self::in_disallow_gc_scope(this), c"!in_disallow_gc_scope()");
        // If this allocation is big enough, allocate a large object.
        if size >= LARGE_OBJECT_SIZE_THRESHOLD {
            let large_space = LargePageSpace::from(RawHeap::space((*this).raw_heap, RegularSpaceType::Large));
            // LargePage has a natural alignment that already satisfies
            // `kMaxSupportedAlignment`.
            let mut result =
                try_allocate_large_object((*this).page_backend, large_space, (*this).stats_collector, size, gcinfo);
            if result.is_null() {
                ((**((*this).garbage_collector as *const *const GarbageCollectorVtable)).retry_allocate)(
                    (*this).garbage_collector,
                    FunctionRef::<unsafe fn(usize) -> bool>::new::<ObjectAllocatorOutOfLineAllocateImplClosure>(
                        &ObjectAllocatorOutOfLineAllocateImplClosure {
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
                    BoundedPageAllocator::get_last_allocation_status(CagedHeap::page_allocator(CagedHeap::instance()));
                rt::object!(
                    basic_string<i8>,
                    suffix = <basic_string<i8>>::construct_with_s(
                        BoundedPageAllocator::allocation_status_to_string(last_alloc_status),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    FatalOutOfMemoryHandler::call(
                        (*this).oom_handler,
                        {
                            add_str(t.p(), c"Oilpan: Large allocation. ".as_ptr(), suffix);
                            t.live()
                        },
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_220_VALUE.p() }),
                    )
                }
            }
            if !result.is_null() && !(*this).allocation_sampler.is_null() {
                if ((**((*this).allocation_sampler as *const *const AllocationSamplerVtable)).on_allocated)(
                    (*this).allocation_sampler,
                    result,
                    size,
                ) {
                    HeapBase::add_sampled_object(
                        RawHeap::heap((*this).raw_heap),
                        HeapObjectHeader::from_object(result),
                    );
                }
            }
            return result;
        }
        let mut request_size = size;
        // Adjust size to be able to accommodate alignment.
        let dynamic_alignment = alignment;
        if dynamic_alignment != ALLOCATION_GRANULARITY {
            check_eq_3!(
                2 * size_of::<HeapObjectHeader>(),
                dynamic_alignment,
                c"2 * sizeof(HeapObjectHeader) == dynamic_alignment"
            );
            request_size = request_size.wrapping_add(ALLOCATION_GRANULARITY);
        }
        let mut success = Self::try_refill_linear_allocation_buffer(this, space, request_size);
        if !success {
            success = ((**((*this).garbage_collector as *const *const GarbageCollectorVtable)).retry_allocate)(
                (*this).garbage_collector,
                FunctionRef::<unsafe fn(usize) -> bool>::new::<ObjectAllocatorOutOfLineAllocateImplClosure_2>(
                    &ObjectAllocatorOutOfLineAllocateImplClosure_2 {
                        this_: this,
                        space,
                        request_size: &raw mut request_size,
                    },
                ),
            );
        }
        if !success {
            let last_alloc_status =
                BoundedPageAllocator::get_last_allocation_status(CagedHeap::page_allocator(CagedHeap::instance()));
            rt::object!(
                basic_string<i8>,
                suffix = <basic_string<i8>>::construct_with_s(
                    BoundedPageAllocator::allocation_status_to_string(last_alloc_status),
                    rt::zeroed!(allocator<i8>)
                )
            );
            {
                rt::temp!(t, basic_string<i8>);
                FatalOutOfMemoryHandler::call(
                    (*this).oom_handler,
                    {
                        add_str(t.p(), c"Oilpan: Normal allocation. ".as_ptr(), suffix);
                        t.live()
                    },
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_30_VALUE.p() }),
                )
            }
        }
        // The allocation must succeed, as we just refilled the LAB.
        let mut result: *mut rt::c_void = if dynamic_alignment == ALLOCATION_GRANULARITY {
            if matches!(may_contain_mixins, MayContainMixins::Yes) {
                Self::allocate_object_on_space_yes(this, space, size, gcinfo)
            } else {
                Self::allocate_object_on_space_no(this, space, size, gcinfo)
            }
        } else if matches!(may_contain_mixins, MayContainMixins::Yes) {
            Self::allocate_object_on_space_align_val_t::<{ MayContainMixins::Yes as i32 }>(
                this, space, size, alignment, gcinfo,
            )
        } else {
            Self::allocate_object_on_space_align_val_t::<{ MayContainMixins::No as i32 }>(
                this, space, size, alignment, gcinfo,
            )
        };
        check_2!(result, c"result");
        if !(*this).allocation_sampler.is_null() {
            if ((**((*this).allocation_sampler as *const *const AllocationSamplerVtable)).on_allocated)(
                (*this).allocation_sampler,
                result,
                size,
            ) {
                HeapBase::add_sampled_object(RawHeap::heap((*this).raw_heap), HeapObjectHeader::from_object(result));
            }
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAllocatorOutOfLineAllocateImplClosure {
    pub result: *mut *mut rt::c_void,
    pub this_: *mut ObjectAllocator,
    pub large_space: *mut LargePageSpace,
    pub size: *mut usize,
    pub gcinfo: *mut u16,
}

impl ObjectAllocatorOutOfLineAllocateImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void {
        let p = (*this).result;
        *p = try_allocate_large_object(
            (*(*this).this_).page_backend,
            (*this).large_space,
            (*(*this).this_).stats_collector,
            *(*this).size,
            *(*this).gcinfo,
        );
        *p
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectAllocatorOutOfLineAllocateImplClosure_2 {
    pub this_: *mut ObjectAllocator,
    pub space: *mut NormalPageSpace,
    pub request_size: *mut usize,
}

impl ObjectAllocatorOutOfLineAllocateImplClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        ObjectAllocator::try_refill_linear_allocation_buffer((*this).this_, (*this).space, *(*this).request_size)
    }
}

impl Call<*const ObjectAllocatorOutOfLineAllocateImplClosure, *mut rt::c_void>
    for ObjectAllocatorOutOfLineAllocateImplClosure
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> *mut rt::c_void { ObjectAllocatorOutOfLineAllocateImplClosure::call(this) }
}

impl Call<*const ObjectAllocatorOutOfLineAllocateImplClosure_2, bool>
    for ObjectAllocatorOutOfLineAllocateImplClosure_2
{
    #[inline(always)]
    unsafe fn call(this: *const Self) -> bool { ObjectAllocatorOutOfLineAllocateImplClosure_2::call(this) }
}

impl ObjectAllocator {
    pub unsafe fn clamp_and_replace_linear_allocation_buffer(
        this: *mut Self,
        space: *mut NormalPageSpace,
        start: *mut u8,
        mut size: usize,
        requested_size: usize,
    ) {
        if !(*this).allocation_sampler.is_null() {
            let sample_interval = round_up::<8>(((**((*this).allocation_sampler
                as *const *const AllocationSamplerVtable))
                .get_sample_interval)((*this).allocation_sampler));
            let target_size = sample_interval.max(requested_size);
            if sample_interval > 0 && size > target_size {
                // Use only the first `target_size` bytes as the LAB payload and return
                // the remainder to the free list to trigger a sample on the next
                // interval.
                add_to_free_list(space, start.add(target_size), size.wrapping_sub(target_size));
                size = target_size;
            }
        }
        replace_linear_allocation_buffer(space, (*this).stats_collector, start, size);
    }

    pub unsafe fn try_expand_and_refill_linear_allocation_buffer(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
    ) -> bool {
        let new_page = NormalPage::try_create((*this).page_backend, space);
        if new_page.is_null() {
            return false;
        }
        BaseSpace::add_page(space as *mut BaseSpace, new_page as *mut BasePage);
        Self::clamp_and_replace_linear_allocation_buffer(
            this,
            space,
            NormalPage::payload_start(new_page),
            NormalPage::payload_size(),
            size,
        );
        true
    }

    pub unsafe fn try_refill_linear_allocation_buffer(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
    ) -> bool {
        // Try to allocate from the freelist.
        if Self::try_refill_linear_allocation_buffer_from_free_list(this, space, size) {
            return true;
        }
        let sweeper = HeapBase::sweeper(RawHeap::heap((*this).raw_heap));
        // Lazily sweep pages of this heap. This is not exhaustive to limit jank on
        // allocation. Allocation from the free list may still fail as actual  buckets
        // are not exhaustively searched for a suitable block. Instead, buckets are
        // tested from larger sizes that are guaranteed to fit the block to smaller
        // bucket sizes that may only potentially fit the block. For the bucket that
        // may exactly fit the allocation of `size` bytes (no overallocation), only
        // the first entry is checked.
        if Sweeper::sweep_for_allocation_if_running(
            sweeper,
            space as *mut BaseSpace,
            size,
            TimeDelta::from_microseconds(500),
        ) && Self::try_refill_linear_allocation_buffer_from_free_list(this, space, size)
        {
            return true;
        }
        // Sweeping was off or did not yield in any memory within limited
        // contributing. We expand at this point as that's cheaper than possibly
        // continuing sweeping the whole heap.
        if Self::try_expand_and_refill_linear_allocation_buffer(this, space, size) {
            return true;
        }
        // Expansion failed. Before finishing all sweeping, finish sweeping of a given
        // space which is cheaper.
        if Sweeper::sweep_for_allocation_if_running(sweeper, space as *mut BaseSpace, size, TimeDelta::max())
            && Self::try_refill_linear_allocation_buffer_from_free_list(this, space, size)
        {
            return true;
        }
        // Heap expansion and sweeping of a space failed. At this point the caller
        // could run OOM or do a full GC which needs to finish sweeping if it's
        // running. Hence, we may as well finish sweeping here. Note that this is
        // possibly very expensive but not more expensive than running a full GC as
        // the alternative is OOM.
        if Sweeper::finish_if_running(sweeper) {
            // Sweeping may have added memory to the free list.
            if Self::try_refill_linear_allocation_buffer_from_free_list(this, space, size) {
                return true;
            }
            // Sweeping may have freed pages completely.
            if Self::try_expand_and_refill_linear_allocation_buffer(this, space, size) {
                return true;
            }
        }
        false
    }

    pub unsafe fn try_refill_linear_allocation_buffer_from_free_list(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
    ) -> bool {
        let entry = FreeList::allocate(NormalPageSpace::free_list(space), size);
        if entry.address.is_null() {
            return false;
        }
        // Assume discarded memory on that page is now zero.
        let page = NormalPage::from(BasePage::from_payload(entry.address));
        if BasePage::discarded_memory(page as *const BasePage) != 0 {
            StatsCollector::decrement_discarded_memory(
                (*this).stats_collector,
                BasePage::discarded_memory(page as *const BasePage),
            );
            BasePage::reset_discarded_memory(page as *mut BasePage);
        }
        Self::clamp_and_replace_linear_allocation_buffer(this, space, entry.address as *mut u8, entry.size, size);
        true
    }

    pub unsafe fn reset_linear_allocation_buffers(this: *mut Self) {
        let mut visitor = ResetLinearAllocationBuffersResetter::new((*this).stats_collector);
        HeapVisitor::<ResetLinearAllocationBuffersResetter>::traverse(
            &raw mut visitor as *mut HeapVisitor<ResetLinearAllocationBuffersResetter>,
            (*this).raw_heap,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResetLinearAllocationBuffersResetter {
    pub stats_collector: *mut StatsCollector,
}

impl ResetLinearAllocationBuffersResetter {
    #[inline]
    pub unsafe fn new(stats: *mut StatsCollector) -> Self { Self { stats_collector: stats } }

    #[inline]
    pub unsafe fn visit_large_page_space(this: *mut Self, p1: *mut LargePageSpace) -> bool { true }

    #[inline]
    pub unsafe fn visit_normal_page_space(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        replace_linear_allocation_buffer(space, (*this).stats_collector, std::ptr::null_mut::<u8>(), 0);
        true
    }
}

impl VisitLargePageSpace for ResetLinearAllocationBuffersResetter {
    #[inline(always)]
    unsafe fn visit_large_page_space(this: *mut Self, p1: *mut LargePageSpace) -> bool {
        ResetLinearAllocationBuffersResetter::visit_large_page_space(this, p1)
    }
}

impl VisitNormalPageSpace for ResetLinearAllocationBuffersResetter {
    #[inline(always)]
    unsafe fn visit_normal_page_space(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        ResetLinearAllocationBuffersResetter::visit_normal_page_space(this, space)
    }
}

impl ObjectAllocator {
    pub unsafe fn mark_all_pages_as_young(this: *mut Self) {
        let mut visitor = rt::room!(YoungMarker);
        HeapVisitor::<YoungMarker>::traverse(&raw mut visitor as *mut HeapVisitor<YoungMarker>, (*this).raw_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungMarker {
    pub _empty: u8,
}

impl YoungMarker {
    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        mark_range_as_young(page as *mut BasePage, NormalPage::payload_start(page), NormalPage::payload_end(page));
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        mark_range_as_young(page as *mut BasePage, LargePage::payload_start(page), LargePage::payload_end(page));
        true
    }
}

impl VisitNormalPage for YoungMarker {
    #[inline(always)]
    unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        YoungMarker::visit_normal_page(this, page)
    }
}

impl VisitLargePage for YoungMarker {
    #[inline(always)]
    unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        YoungMarker::visit_large_page(this, page)
    }
}

impl ObjectAllocator {
    pub unsafe fn in_disallow_gc_scope(this: *const Self) -> bool {
        let object = RawHeap::heap((*this).raw_heap) as *const HeapBase;
        HeapBase::is_gc_forbidden(object)
    }

    pub unsafe fn update_allocation_timeout(this: *mut Self) {
        (*this).allocation_timeout = ((**((*this).garbage_collector as *const *const GarbageCollectorVtable))
            .update_allocation_timeout)((*this).garbage_collector);
    }

    pub unsafe fn trigger_gc_on_allocation_timeout_if_needed(this: *mut Self) {
        if !(*this).allocation_timeout.to_bool() {
            return;
        }
        let p = optional::<i32>::deref_mut(&raw mut (*this).allocation_timeout);
        *p = (*p).wrapping_sub(1);
        if *p == 0 {
            ((**((*this).garbage_collector as *const *const GarbageCollectorVtable)).collect_garbage)(
                (*this).garbage_collector,
                GCConfig {
                    collection_type: CollectionType::Major,
                    stack_state: EmbedderStackState::MayContainHeapPointers,
                    marking_type: HeapMarkingType::Atomic,
                    sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
                    free_memory_handling: FreeMemoryHandling::ReleaseMemory,
                    is_forced_gc: IsForcedGC::NotForced,
                },
            );
            (*this).allocation_timeout = ((**((*this).garbage_collector as *const *const GarbageCollectorVtable))
                .update_allocation_timeout)((*this).garbage_collector);
        }
    }
}
