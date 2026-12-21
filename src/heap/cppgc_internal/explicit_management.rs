// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/explicit-management.cc

use crate::include::cppgc::explicit_management::ExplicitManagementImpl;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::src::base::macros::round_up;
use crate::src::heap::cppgc_internal::free_list::FreeListBlock;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::NormalPageSpace;
use crate::src::heap::cppgc_internal::memory::set_memory_inaccessible;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn in_gc(heap_handle: Ptr<HeapHandle>) -> bool {
    let heap = HeapBase::from_mut(heap_handle);
    // Whenever the GC is active, avoid modifying the object as it may mess with
    // state that the GC needs.
    heap.in_atomic_pause() || !heap.marker().is_null() || heap.sweeper().is_sweeping_in_progress()
}

impl ExplicitManagementImpl {
    pub unsafe fn free_unreferenced_object(heap_handle: Ptr<HeapHandle>, object: Ptr<rt::c_void>) {
        if in_gc(heap_handle) {
            return;
        }
        let header = HeapObjectHeader::from_object_mut(object);
        HeapBase::from_mut(heap_handle).remove_sampled_object(header);
        header.finalize();
        // `object` is guaranteed to be of type GarbageCollected, so getting the
        // BasePage is okay for regular and large objects.
        let base_page = BasePage::from_payload_mut(object);
        let object_size: usize = {
            let t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
            t.construct(header);
            t.size()
        };
        let heap_base = HeapBase::from_mut(heap_handle);
        if heap_base.generational_gc_supported() {
            heap_base
                .remembered_set()
                .invalidate_remembered_slots_in_range(object, object.cast::<u8>().add(object_size).cast());
            // If this object was registered as remembered, remove it. Do that before
            // the page gets destroyed.
            heap_base.remembered_set().invalidate_remembered_source_object(header);
            if header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
                base_page.decrement_marked_bytes(if header.is_large_object::<{ AccessMode::NonAtomic as u8 }>() {
                    BasePage::from_payload_mut(header.cast()).cast::<LargePage>().payload_size()
                } else {
                    header.allocated_size::<{ AccessMode::NonAtomic as u8 }>()
                });
            }
        }
        if base_page.is_large() {
            // Large object.
            base_page.space().remove_page(base_page);
            base_page.heap().stats_collector().notify_explicit_free(LargePage::from_mut(base_page).payload_size());
            LargePage::destroy_with_page(LargePage::from_mut(base_page));
        } else {
            // Regular object.
            let header_size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
            let normal_page = NormalPage::from_mut(base_page);
            let normal_space = base_page.space().cast::<NormalPageSpace>();
            let lab = normal_space.linear_allocation_buffer_mut();
            let payload_end = header.object_end();
            set_memory_inaccessible(header.cast(), header_size);
            if payload_end == lab.start() {
                // Returning to LAB.
                lab.set(header.cast(), lab.size().wrapping_add(header_size));
                normal_page.object_start_bitmap().clear_bit::<{ AccessMode::NonAtomic as u8 }>(lab.start());
            } else {
                // Returning to free list.
                base_page.heap().stats_collector().notify_explicit_free(header_size);
                (*normal_space.free_list_mut()).add(FreeListBlock { address: header.cast(), size: header_size });
                // No need to update the bitmap as the same bit is reused for the free
                // list entry.
            }
        }
    }
}

pub unsafe fn grow(
    header: Ptr<HeapObjectHeader>,
    base_page: Ptr<BasePage>,
    new_size: usize,
    size_delta: usize,
) -> bool {
    // DCHECK_GE(new_size, header.allocated_size() + ALLOCATION_GRANULARITY);
    rt::dcheck!(size_delta >= ALLOCATION_GRANULARITY);
    rt::dcheck!(new_size < LARGE_OBJECT_SIZE_THRESHOLD);
    rt::dcheck!(!base_page.is_large());
    let normal_space = base_page.space().cast::<NormalPageSpace>();
    let lab = normal_space.linear_allocation_buffer_mut();
    if lab.start() == header.object_end() && lab.size() >= size_delta {
        // LABs are considered used memory which means that no allocated size
        // adjustments are needed.
        lab.allocate(size_delta);
        header.set_allocated_size(new_size);
        let heap_base = normal_space.raw_heap().heap();
        if heap_base.generational_gc_supported() {
            if header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
                base_page.increment_marked_bytes(header.allocated_size::<{ AccessMode::NonAtomic as u8 }>());
            }
        }
        return true;
    }
    false
}

pub unsafe fn shrink(
    header: Ptr<HeapObjectHeader>,
    base_page: Ptr<BasePage>,
    new_size: usize,
    size_delta: usize,
) -> bool {
    // DCHECK_GE(header.allocated_size(), new_size + ALLOCATION_GRANULARITY);
    rt::dcheck!(size_delta >= ALLOCATION_GRANULARITY);
    rt::dcheck!(new_size >= size_of::<HeapObjectHeader>());
    rt::dcheck!(!base_page.is_large());
    let normal_space = base_page.space().cast::<NormalPageSpace>();
    let lab = normal_space.linear_allocation_buffer_mut();
    let free_start = header.object_end().offset((size_delta as isize).wrapping_neg());
    if lab.start() == header.object_end() {
        rt::dcheck!(free_start == lab.start().offset((size_delta as isize).wrapping_neg()));
        // LABs are considered used memory which means that no allocated size
        // adjustments are needed.
        lab.set(free_start, lab.size().wrapping_add(size_delta));
        set_memory_inaccessible(lab.start().cast(), size_delta);
        header.set_allocated_size(new_size);
    } else if size_delta >= ObjectAllocator::SMALLEST_SPACE_SIZE {
        // Heuristic: Only return memory to the free list if the block is larger
        // than the smallest size class.
        set_memory_inaccessible(free_start.cast(), size_delta);
        base_page.heap().stats_collector().notify_explicit_free(size_delta);
        (*normal_space.free_list_mut()).add(FreeListBlock { address: free_start.cast(), size: size_delta });
        NormalPage::from_mut(base_page).object_start_bitmap().set_bit::<{ AccessMode::NonAtomic as u8 }>(free_start);
        header.set_allocated_size(new_size);
    }
    let heap = base_page.heap();
    if heap.generational_gc_supported() {
        heap.remembered_set()
            .invalidate_remembered_slots_in_range(free_start.cast(), free_start.add(size_delta).cast());
        if header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
            base_page.decrement_marked_bytes(header.allocated_size::<{ AccessMode::NonAtomic as u8 }>());
        }
    }
    // Return success in any case, as we want to avoid that embedders start
    // copying memory because of small deltas.
    true
}

impl ExplicitManagementImpl {
    pub unsafe fn resize(object: Ptr<rt::c_void>, new_object_size: usize) -> bool {
        // `object` is guaranteed to be of type GarbageCollected, so getting the
        // BasePage is okay for regular and large objects.
        let base_page = BasePage::from_payload_mut(object);
        if in_gc(base_page.heap().base_heap_handle.p()) {
            return false;
        }
        // TODO(chromium:1056170): Consider supporting large objects within certain
        // restrictions.
        if base_page.is_large() {
            return false;
        }
        let new_size = round_up::<8>(size_of::<HeapObjectHeader>().wrapping_add(new_object_size));
        // Size should not overflow.
        const { assert!(size_of::<HeapObjectHeader>() >= ALLOCATION_GRANULARITY) };
        rt::dcheck!(new_size > size_of::<HeapObjectHeader>());
        if new_size >= LARGE_OBJECT_SIZE_THRESHOLD {
            return false;
        }
        let header = HeapObjectHeader::from_object_mut(object);
        let old_size = header.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
        if new_size > old_size {
            return grow(header, base_page, new_size, new_size.wrapping_sub(old_size));
        } else if old_size > new_size {
            return shrink(header, base_page, new_size, old_size.wrapping_sub(new_size));
        }
        // Same size considering internal restrictions, e.g. alignment.
        true
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/explicit_management.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
