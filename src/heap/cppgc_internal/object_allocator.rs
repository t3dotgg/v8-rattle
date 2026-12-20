// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-allocator.cc, src/heap/cppgc-internal/object-allocator.h

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::internal::caged_heap_local_data::{
    AdjacentCardsPolicy, AgeTable, AgeTableAge, CagedHeapLocalData,
};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{MEMORY_ORDER_RELEASE, atomic_thread_fence};
use crate::lib::memory::allocator;
use crate::lib::new::align_val_t;
use crate::lib::optional::optional;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_221_VALUE, SOURCE_LOCATION_IMPL_31_VALUE, source_location};
use crate::lib::string::{add_str_copy, string};
use crate::src::base::bounded_page_allocator::BoundedPageAllocator;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_2, check_eq_3};
use crate::src::base::macros::round_up;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::free_list::{Filler, FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, LinearAllocationBuffer, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::{
    HeapVisitor, VisitLargePage, VisitLargePageSpace, VisitNormalPage, VisitNormalPageSpace,
};
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::raw_heap::{RawHeap, RegularSpaceType};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;
use crate::src::objects::backing_store::Call;
#[cfg(feature = "dchecks")]
use crate::{
    src::base::macros::is_aligned, src::heap::cppgc_internal::globals::ALLOCATION_MASK,
    src::heap::cppgc_internal::globals::FREE_LIST_ENTRY_SIZE,
};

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
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::No as i32 || number > Self::Yes as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ObjectAllocator {
    pub const SMALLEST_SPACE_SIZE: usize = 32;

    #[inline]
    pub unsafe fn get_allocation_timeout_for_testing(this: *const Self) -> i32 {
        *optional::deref(&raw const (*this).allocation_timeout)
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
        // DCHECK(!in_disallow_gc_scope());
        Self::trigger_gc_on_allocation_timeout_if_needed(this);
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::get_initial_space_index_for_size(allocation_size);
        <Self as AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>>::allocate_object_on_space(
            this,
            NormalPageSpace::from_mut(RawHeap::space_mut((*this).raw_heap, type_)),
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
        // DCHECK(!in_disallow_gc_scope());
        Self::trigger_gc_on_allocation_timeout_if_needed(this);
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::get_initial_space_index_for_size(allocation_size);
        Self::allocate_object_on_space_align_val_t::<MAY_CONTAIN_MIXINS>(
            this,
            NormalPageSpace::from_mut(RawHeap::space_mut((*this).raw_heap, type_)),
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
        // DCHECK(!in_disallow_gc_scope());
        Self::trigger_gc_on_allocation_timeout_if_needed(this);
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        <Self as AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>>::allocate_object_on_space(
            this,
            NormalPageSpace::from_mut(RawHeap::custom_space((*this).raw_heap, space_index)),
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
        // DCHECK(!in_disallow_gc_scope());
        Self::trigger_gc_on_allocation_timeout_if_needed(this);
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        Self::allocate_object_on_space_align_val_t::<MAY_CONTAIN_MIXINS>(
            this,
            NormalPageSpace::from_mut(RawHeap::custom_space((*this).raw_heap, space_index)),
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
        // DCHECK_EQ(2 * sizeof(HeapObjectHeader), static_cast<size_t>(alignment));
        let alignment_mask: usize = 2 * ALLOCATION_GRANULARITY - 1;
        let padding_size: usize = 2 * ALLOCATION_GRANULARITY - size_of::<HeapObjectHeader>();
        let current_lab = NormalPageSpace::linear_allocation_buffer_mut(space);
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
            return Self::out_of_line_allocate(this, space, size, alignment, gcinfo, MayContainMixins::from_raw(A0));
        }
        let object = <Self as AllocateObjectOnSpace<A0>>::allocate_object_on_space(this, space, size, gcinfo);
        // DCHECK_NOT_NULL(object);
        // DCHECK_EQ(0u, reinterpret_cast<uintptr_t>(object) & kAlignmentMask);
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
        let mut object = ptr::null_mut::<rt::c_void>();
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

    #[inline]
    pub unsafe fn allocate_object_on_space_no(
        this: *mut Self,
        space: *mut NormalPageSpace,
        size: usize,
        gcinfo: u16,
    ) -> *mut rt::c_void {
        // DCHECK_LT(0u, gcinfo);
        let current_lab = NormalPageSpace::linear_allocation_buffer_mut(space);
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
        // DCHECK_LT(0u, gcinfo);
        let current_lab = NormalPageSpace::linear_allocation_buffer_mut(space);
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
            NormalPage::object_start_bitmap(NormalPage::from_mut(BasePage::from_payload_mut(
                header as *mut rt::c_void,
            ))),
            header as *const u8,
        );
        atomic_thread_fence(MEMORY_ORDER_RELEASE);
        HeapObjectHeader::object_start(header) as *mut rt::c_void
    }
}

rt::forward!(ObjectAllocator as AllocateObjectOnSpace<{ MayContainMixins::No as i32 }>: allocate_object_on_space(this: *mut Self, space: *mut NormalPageSpace, size: usize, gcinfo: u16) -> *mut rt::c_void = Self::allocate_object_on_space_no);
rt::forward!(ObjectAllocator as AllocateObjectOnSpace<{ MayContainMixins::Yes as i32 }>: allocate_object_on_space(this: *mut Self, space: *mut NormalPageSpace, size: usize, gcinfo: u16) -> *mut rt::c_void = Self::allocate_object_on_space_yes);

pub unsafe fn mark_range_as_young(page: *mut BasePage, begin: *mut u8, end: *mut u8) {
    rt::dcheck!(begin < end);
    if !HeapBase::generational_gc_supported(BasePage::heap(page)) {
        return;
    }
    // Then, if the page is newly allocated, force the first and last cards to be
    // marked as young.
    let new_page = begin == BasePage::payload_start_mut(page) && end == BasePage::payload_end_mut(page);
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
    FreeList::add(NormalPageSpace::free_list_mut(space), FreeListBlock { address: start as *mut rt::c_void, size });
    // Concurrent marking may be running while the LAB is set up next to a live
    // object sharing the same cell in the bitmap.
    ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(
        NormalPage::object_start_bitmap(NormalPage::from_mut(BasePage::from_payload_mut(start as *mut rt::c_void))),
        start,
    );
}

pub unsafe fn replace_linear_allocation_buffer(
    space: *mut NormalPageSpace,
    stats_collector: *mut StatsCollector,
    new_buffer: *mut u8,
    new_size: usize,
) {
    let lab = NormalPageSpace::linear_allocation_buffer_mut(space);
    if (*lab).size() != 0 {
        add_to_free_list(space, (*lab).start(), (*lab).size());
        StatsCollector::notify_explicit_free(stats_collector, (*lab).size());
    }
    LinearAllocationBuffer::set(lab, new_buffer, new_size);
    if new_size != 0 {
        rt::dcheck!(!new_buffer.is_null());
        StatsCollector::notify_allocation(stats_collector, new_size);
        let page = NormalPage::from_mut(BasePage::from_payload_mut(new_buffer as *mut rt::c_void));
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
    let sweeper = HeapBase::sweeper_mut(RawHeap::heap(BaseSpace::raw_heap(space as *mut BaseSpace)));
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
    ptr::null_mut()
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
        return ptr::null_mut();
    }
    BaseSpace::add_page(space as *mut BaseSpace, page as *mut BasePage);
    let header = LargePage::object_header_mut(page);
    HeapObjectHeader::construct(header, HeapObjectHeader::LARGE_OBJECT_SIZE_IN_HEADER as usize, gcinfo);
    StatsCollector::notify_allocation(stats_collector, size);
    mark_range_as_young(page as *mut BasePage, LargePage::payload_start_mut(page), LargePage::payload_end_mut(page));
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
            HeapObjectHeader::mark_non_atomic(HeapObjectHeader::from_object_mut(*object));
            // Resetting the allocation buffer forces all further allocations in pre
            // finalizers to go through this slow path.
            replace_linear_allocation_buffer(space, (*this).stats_collector, ptr::null_mut(), 0);
            PreFinalizerHandler::notify_allocation_in_prefinalizer((*this).prefinalizer_handler, size);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Raw allocation, does not emit safepoint for conservative GC.
    pub unsafe fn out_of_line_allocate_impl(
        this: *mut Self,
        space: *mut NormalPageSpace,
        mut size: usize,
        alignment: align_val_t,
        mut gcinfo: u16,
        may_contain_mixins: MayContainMixins,
    ) -> *mut rt::c_void {
        rt::dcheck!(0 == (size & ALLOCATION_MASK));
        rt::dcheck!(FREE_LIST_ENTRY_SIZE <= size);
        // Out-of-line allocation allows for checking this is all situations.
        check!(!Self::in_disallow_gc_scope(this), c"!in_disallow_gc_scope()");
        // If this allocation is big enough, allocate a large object.
        if size >= LARGE_OBJECT_SIZE_THRESHOLD {
            let large_space = LargePageSpace::from(RawHeap::space_mut((*this).raw_heap, RegularSpaceType::Large));
            // LargePage has a natural alignment that already satisfies
            // `kMaxSupportedAlignment`.
            let mut result =
                try_allocate_large_object((*this).page_backend, large_space, (*this).stats_collector, size, gcinfo);
            if result.is_null() {
                GarbageCollector::retry_allocate(
                    (*this).garbage_collector,
                    FunctionRef::new(&ObjectAllocatorOutOfLineAllocateImplClosure {
                        result: &raw mut result,
                        this_: this,
                        large_space,
                        size: &raw mut size,
                        gcinfo: &raw mut gcinfo,
                    }),
                );
            }
            if result.is_null() {
                let last_alloc_status =
                    BoundedPageAllocator::get_last_allocation_status(CagedHeap::page_allocator(CagedHeap::instance()));
                rt::scoped!(
                    string,
                    suffix = string::with_value(
                        BoundedPageAllocator::allocation_status_to_string(last_alloc_status),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                {
                    rt::temp!(t, string);
                    FatalOutOfMemoryHandler::call(
                        (*this).oom_handler,
                        {
                            add_str_copy(t.p(), c"Oilpan: Large allocation. ".as_ptr(), &raw const suffix);
                            t.live()
                        },
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_221_VALUE.p() }),
                    )
                }
            }
            if !result.is_null() && !(*this).allocation_sampler.is_null() {
                if AllocationSampler::on_allocated((*this).allocation_sampler, result, size) {
                    HeapBase::add_sampled_object(
                        RawHeap::heap((*this).raw_heap),
                        HeapObjectHeader::from_object_mut(result),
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
            success = GarbageCollector::retry_allocate(
                (*this).garbage_collector,
                FunctionRef::new(&ObjectAllocatorOutOfLineAllocateImplClosure_2 {
                    this_: this,
                    space,
                    request_size: &raw mut request_size,
                }),
            );
        }
        if !success {
            let last_alloc_status =
                BoundedPageAllocator::get_last_allocation_status(CagedHeap::page_allocator(CagedHeap::instance()));
            rt::scoped!(
                string,
                suffix = string::with_value(
                    BoundedPageAllocator::allocation_status_to_string(last_alloc_status),
                    rt::zeroed!(allocator<i8>)
                )
            );
            {
                rt::temp!(t, string);
                FatalOutOfMemoryHandler::call(
                    (*this).oom_handler,
                    {
                        add_str_copy(t.p(), c"Oilpan: Normal allocation. ".as_ptr(), &raw const suffix);
                        t.live()
                    },
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_31_VALUE.p() }),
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
            if AllocationSampler::on_allocated((*this).allocation_sampler, result, size) {
                HeapBase::add_sampled_object(
                    RawHeap::heap((*this).raw_heap),
                    HeapObjectHeader::from_object_mut(result),
                );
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

rt::forward!(ObjectAllocatorOutOfLineAllocateImplClosure as Call<*const ObjectAllocatorOutOfLineAllocateImplClosure, *mut rt::c_void>: call(this: *const Self) -> *mut rt::c_void = Self::call);
rt::forward!(ObjectAllocatorOutOfLineAllocateImplClosure_2 as Call<*const ObjectAllocatorOutOfLineAllocateImplClosure_2, bool>: call(this: *const Self) -> bool = Self::call);

impl ObjectAllocator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn clamp_and_replace_linear_allocation_buffer(
        this: *mut Self,
        space: *mut NormalPageSpace,
        start: *mut u8,
        mut size: usize,
        requested_size: usize,
    ) {
        if !(*this).allocation_sampler.is_null() {
            let sample_interval = round_up::<8>(AllocationSampler::dyn_get_sample_interval((*this).allocation_sampler));
            let target_size = sample_interval.max(requested_size);
            rt::dcheck!(is_aligned(target_size, ALLOCATION_GRANULARITY));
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
            NormalPage::payload_start_mut(new_page),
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
        let sweeper = HeapBase::sweeper_mut(RawHeap::heap((*this).raw_heap));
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
        let entry = FreeList::allocate(NormalPageSpace::free_list_mut(space), size);
        if entry.address.is_null() {
            return false;
        }
        // Assume discarded memory on that page is now zero.
        let page = NormalPage::from_mut(BasePage::from_payload_mut(entry.address));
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
        HeapVisitor::traverse(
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
        replace_linear_allocation_buffer(space, (*this).stats_collector, ptr::null_mut(), 0);
        true
    }
}

rt::forward!(ResetLinearAllocationBuffersResetter as VisitLargePageSpace: visit_large_page_space(this: *mut Self, p1: *mut LargePageSpace) -> bool = Self::visit_large_page_space);
rt::forward!(ResetLinearAllocationBuffersResetter as VisitNormalPageSpace: visit_normal_page_space(this: *mut Self, space: *mut NormalPageSpace) -> bool = Self::visit_normal_page_space);

impl ObjectAllocator {
    pub unsafe fn mark_all_pages_as_young(this: *mut Self) {
        let mut visitor = rt::room!(YoungMarker);
        HeapVisitor::traverse(&raw mut visitor as *mut HeapVisitor<YoungMarker>, (*this).raw_heap);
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
        mark_range_as_young(
            page as *mut BasePage,
            NormalPage::payload_start_mut(page),
            NormalPage::payload_end_mut(page),
        );
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        mark_range_as_young(
            page as *mut BasePage,
            LargePage::payload_start_mut(page),
            LargePage::payload_end_mut(page),
        );
        true
    }
}

rt::forward!(YoungMarker as VisitNormalPage: visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool = Self::visit_normal_page);
rt::forward!(YoungMarker as VisitLargePage: visit_large_page(this: *mut Self, page: *mut LargePage) -> bool = Self::visit_large_page);

impl ObjectAllocator {
    pub unsafe fn in_disallow_gc_scope(this: *const Self) -> bool {
        HeapBase::is_gc_forbidden(RawHeap::heap((*this).raw_heap))
    }

    pub unsafe fn update_allocation_timeout(this: *mut Self) {
        (*this).allocation_timeout = GarbageCollector::update_allocation_timeout((*this).garbage_collector);
    }

    pub unsafe fn trigger_gc_on_allocation_timeout_if_needed(this: *mut Self) {
        if !(*this).allocation_timeout.to_bool() {
            return;
        }
        // DCHECK_GT(*allocation_timeout, 0);
        let p = optional::deref_mut(&raw mut (*this).allocation_timeout);
        *p = (*p).wrapping_sub(1);
        if *p == 0 {
            GarbageCollector::collect_garbage(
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
            (*this).allocation_timeout = GarbageCollector::update_allocation_timeout((*this).garbage_collector);
            // DCHECK(allocation_timeout);
            // DCHECK_GT(*allocation_timeout, 0);
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/object_allocator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
