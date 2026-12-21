// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-allocator.cc, src/heap/cppgc-internal/object-allocator.h
// What libv8.so has in another form than src/heap/cppgc_internal/object_allocator.rs, or alone.

use super::*;
use crate::include::cppgc::platform::AllocationSamplerVtable;

impl ObjectAllocator {
    /// Raw allocation, does not emit safepoint for conservative GC.
    pub unsafe fn out_of_line_allocate_impl(
        &self,
        space: Ptr<NormalPageSpace>,
        mut size: usize,
        alignment: align_val_t,
        mut gcinfo: u16,
        may_contain_mixins: MayContainMixins,
    ) -> Ptr<rt::c_void> {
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
                if ((*self.allocation_sampler.cast::<Ptr<AllocationSamplerVtable>>()).on_allocated)(
                    self.allocation_sampler.raw(),
                    result.raw(),
                    size,
                ) {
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
            if ((*self.allocation_sampler.cast::<Ptr<AllocationSamplerVtable>>()).on_allocated)(
                self.allocation_sampler.raw(),
                result.raw(),
                size,
            ) {
                self.raw_heap.heap().add_sampled_object(HeapObjectHeader::from_object_mut(result));
            }
        }
        result
    }
}

impl ObjectAllocator {
    pub unsafe fn clamp_and_replace_linear_allocation_buffer(
        &self,
        space: Ptr<NormalPageSpace>,
        start: Ptr<u8>,
        mut size: usize,
        requested_size: usize,
    ) {
        if !self.allocation_sampler.is_null() {
            let sample_interval = round_up::<8>(((*self.allocation_sampler.cast::<Ptr<AllocationSamplerVtable>>())
                .get_sample_interval)(self.allocation_sampler.raw()));
            let target_size = sample_interval.max(requested_size);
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
}
