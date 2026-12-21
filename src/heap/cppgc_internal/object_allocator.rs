// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-allocator.cc, src/heap/cppgc-internal/object-allocator.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType};
use crate::include::cppgc::internal::caged_heap_local_data::{AdjacentCardsPolicy, AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::atomic::{MEMORY_ORDER_RELEASE, atomic_thread_fence};
use crate::lib::memory::allocator;
use crate::lib::new::align_val_t;
use crate::lib::optional::optional_2;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_112_VALUE, SOURCE_LOCATION_IMPL_448_VALUE, source_location};
use crate::lib::string::{add_str_copy, string};
use crate::src::base::bounded_page_allocator::BoundedPageAllocator;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::{check, check_2, check_eq};
use crate::src::base::macros::round_up;
use crate::src::base::platform::time::TimeDelta;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::free_list::{Filler, FreeListBlock};
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, FreeMemoryHandling, GCConfig, IsForcedGC};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::platform::FatalOutOfMemoryHandler;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizerHandler;
use crate::src::heap::cppgc_internal::raw_heap::{RawHeap, RegularSpaceType};
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use rt::{Place as _, Ptr, Text as _};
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
    pub raw_heap: Ptr<RawHeap>,
    pub page_backend: Ptr<PageBackend>,
    pub stats_collector: Ptr<StatsCollector>,
    pub prefinalizer_handler: Ptr<PreFinalizerHandler>,
    pub oom_handler: Ptr<FatalOutOfMemoryHandler>,
    pub garbage_collector: Ptr<GarbageCollector>,
    pub allocation_sampler: Ptr<AllocationSampler>,
    /// Specifies how many allocations should be performed until triggering a
    /// garbage collection.
    pub allocation_timeout: optional_2<i32>,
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
    pub unsafe fn get_allocation_timeout_for_testing(&self) -> i32 { *self.allocation_timeout.deref() }

    #[inline]
    pub unsafe fn allocate_object<const MAY_CONTAIN_MIXINS: i32>(&self, size: usize, gcinfo: u16) -> Ptr<rt::c_void>
    where
        Self: AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>,
    {
        // DCHECK(!in_disallow_gc_scope());
        self.trigger_gc_on_allocation_timeout_if_needed();
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::get_initial_space_index_for_size(allocation_size);
        <Self as AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>>::allocate_object_on_space(
            self,
            NormalPageSpace::from_mut(self.raw_heap.space_mut(type_)),
            allocation_size,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn allocate_object_align_val_t<const MAY_CONTAIN_MIXINS: i32>(
        &self,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
    ) -> Ptr<rt::c_void>
    where
        Self: AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>,
    {
        // DCHECK(!in_disallow_gc_scope());
        self.trigger_gc_on_allocation_timeout_if_needed();
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        let type_ = Self::get_initial_space_index_for_size(allocation_size);
        self.allocate_object_on_space_align_val_t::<MAY_CONTAIN_MIXINS>(
            NormalPageSpace::from_mut(self.raw_heap.space_mut(type_)),
            allocation_size,
            alignment,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn allocate_object_with_space_index<const MAY_CONTAIN_MIXINS: i32>(
        &self,
        size: usize,
        gcinfo: u16,
        space_index: CustomSpaceIndex,
    ) -> Ptr<rt::c_void>
    where
        Self: AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>,
    {
        // DCHECK(!in_disallow_gc_scope());
        self.trigger_gc_on_allocation_timeout_if_needed();
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        <Self as AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>>::allocate_object_on_space(
            self,
            NormalPageSpace::from_mut(self.raw_heap.custom_space(space_index)),
            allocation_size,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn allocate_object_align_val_t_with_space_index<const MAY_CONTAIN_MIXINS: i32>(
        &self,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        space_index: CustomSpaceIndex,
    ) -> Ptr<rt::c_void>
    where
        Self: AllocateObjectOnSpace<MAY_CONTAIN_MIXINS>,
    {
        // DCHECK(!in_disallow_gc_scope());
        self.trigger_gc_on_allocation_timeout_if_needed();
        let allocation_size = round_up::<8>(size.wrapping_add(size_of::<HeapObjectHeader>()));
        self.allocate_object_on_space_align_val_t::<MAY_CONTAIN_MIXINS>(
            NormalPageSpace::from_mut(self.raw_heap.custom_space(space_index)),
            allocation_size,
            alignment,
            gcinfo,
        )
    }

    #[inline]
    pub unsafe fn allocate_object_on_space_align_val_t<const A0: i32>(
        &self,
        space: Ptr<NormalPageSpace>,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
    ) -> Ptr<rt::c_void>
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
        let current_lab = space.linear_allocation_buffer_mut();
        let current_lab_size = current_lab.size();
        // Case 1: The LAB fits the request and the LAB start is already properly
        // aligned.
        let mut lab_allocation_will_succeed = current_lab_size >= size
            && (current_lab.start().add(size_of::<HeapObjectHeader>()).raw() as usize & alignment_mask) == 0;
        // Case 2: The LAB fits an extended request to manually align the second
        // allocation.
        if !lab_allocation_will_succeed && current_lab_size >= size.wrapping_add(padding_size) {
            let filler_memory = current_lab.allocate(padding_size).cast::<rt::c_void>();
            Filler::create_at(filler_memory, padding_size);
            lab_allocation_will_succeed = true;
        }
        if !lab_allocation_will_succeed {
            return self.out_of_line_allocate(space, size, alignment, gcinfo, MayContainMixins::from_raw(A0));
        }
        let object = <Self as AllocateObjectOnSpace<A0>>::allocate_object_on_space(self, space, size, gcinfo);
        // DCHECK_NOT_NULL(object);
        // DCHECK_EQ(0u, reinterpret_cast<uintptr_t>(object) & kAlignmentMask);
        object
    }
}

pub trait AllocateObjectOnSpace<const A0: i32>: Sized {
    unsafe fn allocate_object_on_space(&self, space: Ptr<NormalPageSpace>, size: usize, gcinfo: u16)
    -> Ptr<rt::c_void>;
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
        &self,
        space: Ptr<NormalPageSpace>,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        may_contain_mixins: MayContainMixins,
    ) -> Ptr<rt::c_void> {
        let mut object = Ptr::<rt::c_void>::null();
        self.out_of_line_allocate_gc_safe_point(space, size, alignment, gcinfo, may_contain_mixins, object.p());
        object
    }

    #[inline]
    pub unsafe fn allocate_object_on_space_no(
        &self,
        space: Ptr<NormalPageSpace>,
        size: usize,
        gcinfo: u16,
    ) -> Ptr<rt::c_void> {
        // DCHECK_LT(0u, gcinfo);
        let current_lab = space.linear_allocation_buffer_mut();
        if current_lab.size() < size {
            return self.out_of_line_allocate(space, size, ALLOCATION_GRANULARITY, gcinfo, MayContainMixins::No);
        }
        let raw = current_lab.allocate(size).cast::<rt::c_void>();
        let header = raw.cast::<HeapObjectHeader>();
        header.construct(size, gcinfo);
        header.object_start().cast()
    }

    #[inline]
    pub unsafe fn allocate_object_on_space_yes(
        &self,
        space: Ptr<NormalPageSpace>,
        size: usize,
        gcinfo: u16,
    ) -> Ptr<rt::c_void> {
        // DCHECK_LT(0u, gcinfo);
        let current_lab = space.linear_allocation_buffer_mut();
        if current_lab.size() < size {
            return self.out_of_line_allocate(space, size, ALLOCATION_GRANULARITY, gcinfo, MayContainMixins::Yes);
        }
        let raw = current_lab.allocate(size).cast::<rt::c_void>();
        let header = raw.cast::<HeapObjectHeader>();
        header.construct(size, gcinfo);
        // Only set the bit for mixins to make sure the concurrent marker may find
        // them.
        NormalPage::from_mut(BasePage::from_payload_mut(header.cast()))
            .object_start_bitmap()
            .set_bit::<{ AccessMode::Atomic as u8 }>(header.cast());
        atomic_thread_fence(MEMORY_ORDER_RELEASE);
        header.object_start().cast()
    }
}

rt::forward!(ObjectAllocator as AllocateObjectOnSpace<{ MayContainMixins::No as i32 }>: allocate_object_on_space(&self, space: Ptr<NormalPageSpace>, size: usize, gcinfo: u16) -> Ptr<rt::c_void> = Self::allocate_object_on_space_no);
rt::forward!(ObjectAllocator as AllocateObjectOnSpace<{ MayContainMixins::Yes as i32 }>: allocate_object_on_space(&self, space: Ptr<NormalPageSpace>, size: usize, gcinfo: u16) -> Ptr<rt::c_void> = Self::allocate_object_on_space_yes);

pub unsafe fn mark_range_as_young(page: Ptr<BasePage>, begin: Ptr<u8>, end: Ptr<u8>) {
    rt::dcheck!(begin < end);
    if !page.heap().generational_gc_supported() {
        return;
    }
    // Then, if the page is newly allocated, force the first and last cards to be
    // marked as young.
    let new_page = begin == page.payload_start_mut() && end == page.payload_end_mut();
    let age_table = CagedHeapLocalData::get().age_table.p();
    age_table.set_age_for_range(
        CagedHeap::offset_from_address(begin.cast()),
        CagedHeap::offset_from_address(end.cast()),
        AgeTableAge::Young,
        if new_page { AdjacentCardsPolicy::Ignore } else { AdjacentCardsPolicy::Consider },
    );
    page.set_as_containing_young_objects(true);
}

pub unsafe fn add_to_free_list(space: Ptr<NormalPageSpace>, start: Ptr<u8>, size: usize) {
    // No need for set_memory_inaccessible() as LAB memory is retrieved as free
    // inaccessible memory.
    (*space.free_list_mut()).add(FreeListBlock { address: start.cast(), size });
    // Concurrent marking may be running while the LAB is set up next to a live
    // object sharing the same cell in the bitmap.
    NormalPage::from_mut(BasePage::from_payload_mut(start.cast()))
        .object_start_bitmap()
        .set_bit::<{ AccessMode::Atomic as u8 }>(start);
}

pub unsafe fn replace_linear_allocation_buffer(
    space: Ptr<NormalPageSpace>,
    stats_collector: Ptr<StatsCollector>,
    new_buffer: Ptr<u8>,
    new_size: usize,
) {
    let lab = space.linear_allocation_buffer_mut();
    if lab.size() != 0 {
        add_to_free_list(space, lab.start(), lab.size());
        stats_collector.notify_explicit_free(lab.size());
    }
    lab.set(new_buffer, new_size);
    if new_size != 0 {
        rt::dcheck!(!new_buffer.is_null());
        stats_collector.notify_allocation(new_size);
        let page = NormalPage::from_mut(BasePage::from_payload_mut(new_buffer.cast()));
        // Concurrent marking may be running while the LAB is set up next to a live
        // object sharing the same cell in the bitmap.
        page.object_start_bitmap().clear_bit::<{ AccessMode::Atomic as u8 }>(new_buffer);
        mark_range_as_young(page.cast(), new_buffer, new_buffer.add(new_size));
    }
}

pub unsafe fn try_allocate_large_object_impl(
    page_backend: Ptr<PageBackend>,
    space: Ptr<LargePageSpace>,
    size: usize,
) -> Ptr<LargePage> {
    let mut page = LargePage::try_create(page_backend, space, size);
    if !page.is_null() {
        return page;
    }
    let sweeper = space.raw_heap().heap().sweeper_mut();
    // Lazily sweep pages of this heap. This is not exhaustive to limit jank on
    // allocation.
    if sweeper.sweep_for_allocation_if_running(space.cast(), size, TimeDelta::from_microseconds(500))
        && !({
            page = LargePage::try_create(page_backend, space, size);
            page
        })
        .is_null()
    {
        return page;
    }
    // Before finishing all sweeping, finish sweeping of a given space which is
    // cheaper.
    if sweeper.sweep_for_allocation_if_running(space.cast(), size, TimeDelta::max())
        && !({
            page = LargePage::try_create(page_backend, space, size);
            page
        })
        .is_null()
    {
        return page;
    }
    if sweeper.finish_if_running()
        && !({
            page = LargePage::try_create(page_backend, space, size);
            page
        })
        .is_null()
    {
        return page;
    }
    Ptr::null()
}

pub unsafe fn try_allocate_large_object(
    page_backend: Ptr<PageBackend>,
    space: Ptr<LargePageSpace>,
    stats_collector: Ptr<StatsCollector>,
    size: usize,
    gcinfo: u16,
) -> Ptr<rt::c_void> {
    let page = try_allocate_large_object_impl(page_backend, space, size);
    if page.is_null() {
        return Ptr::null();
    }
    space.add_page(page.cast());
    let header = page.object_header_mut();
    header.construct(HeapObjectHeader::LARGE_OBJECT_SIZE_IN_HEADER as usize, gcinfo);
    stats_collector.notify_allocation(size);
    mark_range_as_young(page.cast(), page.payload_start_mut(), page.payload_end_mut());
    header.object_start().cast()
}

impl ObjectAllocator {
    pub unsafe fn construct(
        &self,
        heap: Ptr<RawHeap>,
        page_backend: Ptr<PageBackend>,
        stats_collector: Ptr<StatsCollector>,
        prefinalizer_handler: Ptr<PreFinalizerHandler>,
        oom_handler: Ptr<FatalOutOfMemoryHandler>,
        garbage_collector: Ptr<GarbageCollector>,
        allocation_sampler: Ptr<AllocationSampler>,
    ) {
        self.m().raw_heap = heap;
        self.m().page_backend = page_backend;
        self.m().stats_collector = stats_collector;
        self.m().prefinalizer_handler = prefinalizer_handler;
        self.m().oom_handler = oom_handler;
        self.m().garbage_collector = garbage_collector;
        self.m().allocation_sampler = allocation_sampler;
        self.m().allocation_timeout = optional_2::<i32>::new();
    }

    /// Called from the fast path LAB allocation when the LAB capacity cannot fit
    /// the allocation or a large object is requested. Use out parameter as
    /// `V8_PRESERVE_MOST` cannot handle non-void return values.
    ///
    /// Prefer using `out_of_line_allocate()`.
    pub unsafe fn out_of_line_allocate_gc_safe_point(
        &self,
        space: Ptr<NormalPageSpace>,
        size: usize,
        alignment: align_val_t,
        gcinfo: u16,
        may_contain_mixins: MayContainMixins,
        object: Ptr<Ptr<rt::c_void>>,
    ) {
        *object.m() = self.out_of_line_allocate_impl(space, size, alignment, gcinfo, may_contain_mixins);
        self.stats_collector.notify_safe_point_for_conservative_collection();
        if self.prefinalizer_handler.is_invoking_pre_finalizers() {
            // Objects allocated during pre finalizers should be allocated as black
            // since marking is already done. Atomics are not needed because there is
            // no concurrent marking in the background.
            HeapObjectHeader::from_object_mut(*object).mark_non_atomic();
            // Resetting the allocation buffer forces all further allocations in pre
            // finalizers to go through this slow path.
            replace_linear_allocation_buffer(space, self.stats_collector, Ptr::null(), 0);
            self.prefinalizer_handler.notify_allocation_in_prefinalizer(size);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Raw allocation, does not emit safepoint for conservative GC.
    pub unsafe fn out_of_line_allocate_impl(
        &self,
        space: Ptr<NormalPageSpace>,
        mut size: usize,
        alignment: align_val_t,
        mut gcinfo: u16,
        may_contain_mixins: MayContainMixins,
    ) -> Ptr<rt::c_void> {
        rt::dcheck!(0 == (size & ALLOCATION_MASK));
        rt::dcheck!(FREE_LIST_ENTRY_SIZE <= size);
        // Out-of-line allocation allows for checking this is all situations.
        check!(!self.in_disallow_gc_scope(), c"!in_disallow_gc_scope()");
        // If this allocation is big enough, allocate a large object.
        if size >= LARGE_OBJECT_SIZE_THRESHOLD {
            let large_space = LargePageSpace::from(self.raw_heap.space_mut(RegularSpaceType::Large));
            // LargePage has a natural alignment that already satisfies
            // `kMaxSupportedAlignment`.
            let mut result =
                try_allocate_large_object(self.page_backend, large_space, self.stats_collector, size, gcinfo);
            if result.is_null() {
                self.garbage_collector.retry_allocate(FunctionRef::new(Ptr::to(&mut OutOfLineAllocateImplClosure {
                    result: result.p(),
                    this_: self.p(),
                    large_space,
                    size: size.p(),
                    gcinfo: gcinfo.p(),
                })));
            }
            if result.is_null() {
                let last_alloc_status = CagedHeap::instance().page_allocator().get_last_allocation_status();
                rt::scoped!(
                    string,
                    suffix = string::with_value(
                        BoundedPageAllocator::allocation_status_to_string(last_alloc_status),
                        rt::zeroed!(allocator<i8>)
                    )
                );
                {
                    rt::temp!(t, string);
                    self.oom_handler.call(
                        {
                            add_str_copy(t.p(), c"Oilpan: Large allocation. ".p(), suffix.p());
                            t.live()
                        },
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_112_VALUE.p() }),
                    )
                }
            }
            if !result.is_null() && !self.allocation_sampler.is_null() {
                if self.allocation_sampler.on_allocated(result, size) {
                    self.raw_heap.heap().add_sampled_object(HeapObjectHeader::from_object_mut(result));
                }
            }
            return result;
        }
        let mut request_size = size;
        // Adjust size to be able to accommodate alignment.
        let dynamic_alignment = alignment;
        if dynamic_alignment != ALLOCATION_GRANULARITY {
            check_eq!(
                2 * size_of::<HeapObjectHeader>(),
                dynamic_alignment,
                c"2 * sizeof(HeapObjectHeader) == dynamic_alignment"
            );
            request_size = request_size.wrapping_add(ALLOCATION_GRANULARITY);
        }
        let mut success = self.try_refill_linear_allocation_buffer(space, request_size);
        if !success {
            success = self.garbage_collector.retry_allocate(rt::function_ref!(
                move || self.try_refill_linear_allocation_buffer(space, request_size)
            ));
        }
        if !success {
            let last_alloc_status = CagedHeap::instance().page_allocator().get_last_allocation_status();
            rt::scoped!(
                string,
                suffix = string::with_value(
                    BoundedPageAllocator::allocation_status_to_string(last_alloc_status),
                    rt::zeroed!(allocator<i8>)
                )
            );
            {
                rt::temp!(t, string);
                self.oom_handler.call(
                    {
                        add_str_copy(t.p(), c"Oilpan: Normal allocation. ".p(), suffix.p());
                        t.live()
                    },
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_448_VALUE.p() }),
                )
            }
        }
        // The allocation must succeed, as we just refilled the LAB.
        let mut result: Ptr<rt::c_void> = if dynamic_alignment == ALLOCATION_GRANULARITY {
            if matches!(may_contain_mixins, MayContainMixins::Yes) {
                self.allocate_object_on_space_yes(space, size, gcinfo)
            } else {
                self.allocate_object_on_space_no(space, size, gcinfo)
            }
        } else if matches!(may_contain_mixins, MayContainMixins::Yes) {
            self.allocate_object_on_space_align_val_t::<{ MayContainMixins::Yes as i32 }>(
                space, size, alignment, gcinfo,
            )
        } else {
            self.allocate_object_on_space_align_val_t::<{ MayContainMixins::No as i32 }>(space, size, alignment, gcinfo)
        };
        check_2!(result, c"result");
        if !self.allocation_sampler.is_null() {
            if self.allocation_sampler.on_allocated(result, size) {
                self.raw_heap.heap().add_sampled_object(HeapObjectHeader::from_object_mut(result));
            }
        }
        result
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineAllocateImplClosure {
    pub result: Ptr<Ptr<rt::c_void>>,
    pub this_: Ptr<ObjectAllocator>,
    pub large_space: Ptr<LargePageSpace>,
    pub size: Ptr<usize>,
    pub gcinfo: Ptr<u16>,
}

impl OutOfLineAllocateImplClosure {
    #[inline]
    pub unsafe fn call(&self) -> Ptr<rt::c_void> {
        let p = self.result;
        *p.m() = try_allocate_large_object(
            self.this_.page_backend,
            self.large_space,
            self.this_.stats_collector,
            *self.size,
            *self.gcinfo,
        );
        *p
    }
}

impl ObjectAllocator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn clamp_and_replace_linear_allocation_buffer(
        &self,
        space: Ptr<NormalPageSpace>,
        start: Ptr<u8>,
        mut size: usize,
        requested_size: usize,
    ) {
        if !self.allocation_sampler.is_null() {
            let sample_interval = round_up::<8>(self.allocation_sampler.dyn_get_sample_interval());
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
        replace_linear_allocation_buffer(space, self.stats_collector, start, size);
    }

    pub unsafe fn try_expand_and_refill_linear_allocation_buffer(
        &self,
        space: Ptr<NormalPageSpace>,
        size: usize,
    ) -> bool {
        let new_page = NormalPage::try_create(self.page_backend, space);
        if new_page.is_null() {
            return false;
        }
        space.add_page(new_page.cast());
        self.clamp_and_replace_linear_allocation_buffer(
            space,
            new_page.payload_start_mut(),
            NormalPage::payload_size(),
            size,
        );
        true
    }

    pub unsafe fn try_refill_linear_allocation_buffer(&self, space: Ptr<NormalPageSpace>, size: usize) -> bool {
        // Try to allocate from the freelist.
        if self.try_refill_linear_allocation_buffer_from_free_list(space, size) {
            return true;
        }
        let sweeper = self.raw_heap.heap().sweeper_mut();
        // Lazily sweep pages of this heap. This is not exhaustive to limit jank on
        // allocation. Allocation from the free list may still fail as actual  buckets
        // are not exhaustively searched for a suitable block. Instead, buckets are
        // tested from larger sizes that are guaranteed to fit the block to smaller
        // bucket sizes that may only potentially fit the block. For the bucket that
        // may exactly fit the allocation of `size` bytes (no overallocation), only
        // the first entry is checked.
        if sweeper.sweep_for_allocation_if_running(space.cast(), size, TimeDelta::from_microseconds(500))
            && self.try_refill_linear_allocation_buffer_from_free_list(space, size)
        {
            return true;
        }
        // Sweeping was off or did not yield in any memory within limited
        // contributing. We expand at this point as that's cheaper than possibly
        // continuing sweeping the whole heap.
        if self.try_expand_and_refill_linear_allocation_buffer(space, size) {
            return true;
        }
        // Expansion failed. Before finishing all sweeping, finish sweeping of a given
        // space which is cheaper.
        if sweeper.sweep_for_allocation_if_running(space.cast(), size, TimeDelta::max())
            && self.try_refill_linear_allocation_buffer_from_free_list(space, size)
        {
            return true;
        }
        // Heap expansion and sweeping of a space failed. At this point the caller
        // could run OOM or do a full GC which needs to finish sweeping if it's
        // running. Hence, we may as well finish sweeping here. Note that this is
        // possibly very expensive but not more expensive than running a full GC as
        // the alternative is OOM.
        if sweeper.finish_if_running() {
            // Sweeping may have added memory to the free list.
            if self.try_refill_linear_allocation_buffer_from_free_list(space, size) {
                return true;
            }
            // Sweeping may have freed pages completely.
            if self.try_expand_and_refill_linear_allocation_buffer(space, size) {
                return true;
            }
        }
        false
    }

    pub unsafe fn try_refill_linear_allocation_buffer_from_free_list(
        &self,
        space: Ptr<NormalPageSpace>,
        size: usize,
    ) -> bool {
        let entry = space.free_list_mut().allocate(size);
        if entry.address.is_null() {
            return false;
        }
        // Assume discarded memory on that page is now zero.
        let page = NormalPage::from_mut(BasePage::from_payload_mut(entry.address));
        if page.discarded_memory() != 0 {
            self.stats_collector.decrement_discarded_memory(page.discarded_memory());
            page.reset_discarded_memory();
        }
        self.clamp_and_replace_linear_allocation_buffer(space, entry.address.cast(), entry.size, size);
        true
    }

    pub unsafe fn reset_linear_allocation_buffers(&self) {
        let mut visitor = ResetLinearAllocationBuffersResetter::new(self.stats_collector);
        visitor.traverse(self.raw_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResetLinearAllocationBuffersResetter {
    pub stats_collector: Ptr<StatsCollector>,
}

impl ResetLinearAllocationBuffersResetter {
    #[inline]
    pub unsafe fn new(stats: Ptr<StatsCollector>) -> Self { Self { stats_collector: stats } }

    #[inline]
    pub unsafe fn visit_large_page_space(&self, p1: Ptr<LargePageSpace>) -> bool { true }

    #[inline]
    pub unsafe fn visit_normal_page_space(&self, space: Ptr<NormalPageSpace>) -> bool {
        replace_linear_allocation_buffer(space, self.stats_collector, Ptr::null(), 0);
        true
    }
}

rt::derives!(ResetLinearAllocationBuffersResetter as HeapVisitor<ResetLinearAllocationBuffersResetter>);

impl ObjectAllocator {
    pub unsafe fn mark_all_pages_as_young(&self) {
        let mut visitor = rt::room!(YoungMarker);
        visitor.traverse(self.raw_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungMarker {
    pub _empty: u8,
}

impl YoungMarker {
    #[inline]
    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        mark_range_as_young(page.cast(), page.payload_start_mut(), page.payload_end_mut());
        true
    }

    #[inline]
    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        mark_range_as_young(page.cast(), page.payload_start_mut(), page.payload_end_mut());
        true
    }
}

rt::derives!(YoungMarker as HeapVisitor<YoungMarker>);

impl ObjectAllocator {
    pub unsafe fn in_disallow_gc_scope(&self) -> bool { self.raw_heap.heap().is_gc_forbidden() }

    pub unsafe fn update_allocation_timeout(&self) {
        self.m().allocation_timeout = self.garbage_collector.update_allocation_timeout();
    }

    pub unsafe fn trigger_gc_on_allocation_timeout_if_needed(&self) {
        if !self.allocation_timeout.to_bool() {
            return;
        }
        // DCHECK_GT(*allocation_timeout, 0);
        let p = self.allocation_timeout.deref_mut();
        *p.m() = (*p).wrapping_sub(1);
        if *p == 0 {
            self.garbage_collector.collect_garbage(GCConfig {
                collection_type: CollectionType::Major,
                stack_state: EmbedderStackState::MayContainHeapPointers,
                marking_type: HeapMarkingType::Atomic,
                sweeping_type: HeapSweepingType::IncrementalAndConcurrent,
                free_memory_handling: FreeMemoryHandling::ReleaseMemory,
                is_forced_gc: IsForcedGC::NotForced,
            });
            self.m().allocation_timeout = self.garbage_collector.update_allocation_timeout();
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
