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
            let large_space = LargePageSpace::from(RawHeap::space_mut((*this).raw_heap, RegularSpaceType::Large));
            // LargePage has a natural alignment that already satisfies
            // `kMaxSupportedAlignment`.
            let mut result =
                try_allocate_large_object((*this).page_backend, large_space, (*this).stats_collector, size, gcinfo);
            if result.is_null() {
                GarbageCollector::retry_allocate(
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
                rt::scoped!(
                    string,
                    suffix = string::with_s(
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
                if ((**((*this).allocation_sampler as *const *const AllocationSamplerVtable)).on_allocated)(
                    (*this).allocation_sampler,
                    result,
                    size,
                ) {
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
            rt::scoped!(
                string,
                suffix = string::with_s(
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
            if ((**((*this).allocation_sampler as *const *const AllocationSamplerVtable)).on_allocated)(
                (*this).allocation_sampler,
                result,
                size,
            ) {
                HeapBase::add_sampled_object(
                    RawHeap::heap((*this).raw_heap),
                    HeapObjectHeader::from_object_mut(result),
                );
            }
        }
        result
    }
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
}
