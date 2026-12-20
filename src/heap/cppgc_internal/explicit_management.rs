// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/explicit-management.cc

use crate::include::cppgc::explicit_management::ExplicitManagementImpl;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::src::base::macros::round_up;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeListBlock};
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, LARGE_OBJECT_SIZE_THRESHOLD};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LinearAllocationBuffer, NormalPageSpace};
use crate::src::heap::cppgc_internal::memory::set_memory_inaccessible;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;

pub unsafe fn in_gc(heap_handle: *mut HeapHandle) -> bool {
    let heap = HeapBase::from_mut(heap_handle) as *const HeapBase;
    // Whenever the GC is active, avoid modifying the object as it may mess with
    // state that the GC needs.
    HeapBase::in_atomic_pause(heap)
        || !HeapBase::marker(heap).is_null()
        || Sweeper::is_sweeping_in_progress(HeapBase::sweeper(heap))
}

impl ExplicitManagementImpl {
    pub unsafe fn free_unreferenced_object(heap_handle: *mut HeapHandle, object: *mut rt::c_void) {
        if in_gc(heap_handle) {
            return;
        }
        let header = HeapObjectHeader::from_object_mut(object);
        HeapBase::remove_sampled_object(HeapBase::from_mut(heap_handle), header);
        HeapObjectHeader::finalize(header);
        // `object` is guaranteed to be of type GarbageCollected, so getting the
        // BasePage is okay for regular and large objects.
        let base_page = BasePage::from_payload_mut(object);
        let object_size: usize = {
            let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
            ObjectView::construct(&raw mut t, header);
            ObjectView::size(&raw mut t)
        };
        let heap_base = HeapBase::from_mut(heap_handle);
        if HeapBase::generational_gc_supported(heap_base) {
            OldToNewRememberedSet::invalidate_remembered_slots_in_range(
                HeapBase::remembered_set(heap_base),
                object,
                (object as *mut u8).add(object_size) as *mut rt::c_void,
            );
            // If this object was registered as remembered, remove it. Do that before
            // the page gets destroyed.
            OldToNewRememberedSet::invalidate_remembered_source_object(HeapBase::remembered_set(heap_base), header);
            if HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
                BasePage::decrement_marked_bytes(
                    base_page,
                    if HeapObjectHeader::is_large_object::<{ AccessMode::NonAtomic as u8 }>(header) {
                        LargePage::payload_size(
                            BasePage::from_payload_mut(header as *mut rt::c_void) as *const LargePage
                        )
                    } else {
                        HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header)
                    },
                );
            }
        }
        if BasePage::is_large(base_page) {
            // Large object.
            BaseSpace::remove_page(BasePage::space(base_page), base_page);
            StatsCollector::notify_explicit_free(
                HeapBase::stats_collector(BasePage::heap(base_page)),
                LargePage::payload_size(LargePage::from_mut(base_page)),
            );
            LargePage::destroy_with_page(LargePage::from_mut(base_page));
        } else {
            // Regular object.
            let header_size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
            let normal_page = NormalPage::from_mut(base_page);
            let normal_space = BasePage::space(base_page) as *mut NormalPageSpace;
            let lab = NormalPageSpace::linear_allocation_buffer_mut(normal_space);
            let payload_end = HeapObjectHeader::object_end(header) as *const u8;
            set_memory_inaccessible(header as *mut rt::c_void, header_size);
            if payload_end == (*lab).start() as *const u8 {
                // Returning to LAB.
                LinearAllocationBuffer::set(lab, header as *mut u8, (*lab).size().wrapping_add(header_size));
                ObjectStartBitmap::clear_bit::<{ AccessMode::NonAtomic as u8 }>(
                    NormalPage::object_start_bitmap(normal_page),
                    (*lab).start(),
                );
            } else {
                // Returning to free list.
                StatsCollector::notify_explicit_free(HeapBase::stats_collector(BasePage::heap(base_page)), header_size);
                FreeList::add(
                    NormalPageSpace::free_list_mut(normal_space),
                    FreeListBlock { address: header as *mut rt::c_void, size: header_size },
                );
                // No need to update the bitmap as the same bit is reused for the free
                // list entry.
            }
        }
    }
}

pub unsafe fn grow(
    header: *mut HeapObjectHeader,
    base_page: *mut BasePage,
    new_size: usize,
    size_delta: usize,
) -> bool {
    // DCHECK_GE(new_size, header.allocated_size() + ALLOCATION_GRANULARITY);
    rt::dcheck!(size_delta >= ALLOCATION_GRANULARITY);
    rt::dcheck!(new_size < LARGE_OBJECT_SIZE_THRESHOLD);
    rt::dcheck!(!BasePage::is_large(base_page));
    let normal_space = BasePage::space(base_page) as *mut NormalPageSpace;
    let lab = NormalPageSpace::linear_allocation_buffer_mut(normal_space);
    if (*lab).start() == HeapObjectHeader::object_end(header) && (*lab).size() >= size_delta {
        // LABs are considered used memory which means that no allocated size
        // adjustments are needed.
        LinearAllocationBuffer::allocate(lab, size_delta);
        HeapObjectHeader::set_allocated_size(header, new_size);
        let heap_base = RawHeap::heap(BaseSpace::raw_heap(normal_space as *mut BaseSpace));
        if HeapBase::generational_gc_supported(heap_base) {
            if HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
                BasePage::increment_marked_bytes(
                    base_page,
                    HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
                );
            }
        }
        return true;
    }
    false
}

pub unsafe fn shrink(
    header: *mut HeapObjectHeader,
    base_page: *mut BasePage,
    new_size: usize,
    size_delta: usize,
) -> bool {
    // DCHECK_GE(header.allocated_size(), new_size + ALLOCATION_GRANULARITY);
    rt::dcheck!(size_delta >= ALLOCATION_GRANULARITY);
    rt::dcheck!(new_size >= size_of::<HeapObjectHeader>());
    rt::dcheck!(!BasePage::is_large(base_page));
    let normal_space = BasePage::space(base_page) as *mut NormalPageSpace;
    let lab = NormalPageSpace::linear_allocation_buffer_mut(normal_space);
    let free_start = HeapObjectHeader::object_end(header).offset((size_delta as isize).wrapping_neg());
    if (*lab).start() == HeapObjectHeader::object_end(header) {
        rt::dcheck!(free_start == (*lab).start().offset((size_delta as isize).wrapping_neg()));
        // LABs are considered used memory which means that no allocated size
        // adjustments are needed.
        LinearAllocationBuffer::set(lab, free_start, (*lab).size().wrapping_add(size_delta));
        set_memory_inaccessible((*lab).start() as *mut rt::c_void, size_delta);
        HeapObjectHeader::set_allocated_size(header, new_size);
    } else if size_delta >= ObjectAllocator::SMALLEST_SPACE_SIZE {
        // Heuristic: Only return memory to the free list if the block is larger
        // than the smallest size class.
        set_memory_inaccessible(free_start as *mut rt::c_void, size_delta);
        StatsCollector::notify_explicit_free(HeapBase::stats_collector(BasePage::heap(base_page)), size_delta);
        FreeList::add(
            NormalPageSpace::free_list_mut(normal_space),
            FreeListBlock { address: free_start as *mut rt::c_void, size: size_delta },
        );
        ObjectStartBitmap::set_bit::<{ AccessMode::NonAtomic as u8 }>(
            NormalPage::object_start_bitmap(NormalPage::from_mut(base_page)),
            free_start,
        );
        HeapObjectHeader::set_allocated_size(header, new_size);
    }
    let heap = BasePage::heap(base_page);
    if HeapBase::generational_gc_supported(heap) {
        OldToNewRememberedSet::invalidate_remembered_slots_in_range(
            HeapBase::remembered_set(heap),
            free_start as *mut rt::c_void,
            free_start.add(size_delta) as *mut rt::c_void,
        );
        if HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
            BasePage::decrement_marked_bytes(
                base_page,
                HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header),
            );
        }
    }
    // Return success in any case, as we want to avoid that embedders start
    // copying memory because of small deltas.
    true
}

impl ExplicitManagementImpl {
    pub unsafe fn resize(object: *mut rt::c_void, new_object_size: usize) -> bool {
        // `object` is guaranteed to be of type GarbageCollected, so getting the
        // BasePage is okay for regular and large objects.
        let base_page = BasePage::from_payload_mut(object);
        if in_gc(&raw mut (*BasePage::heap(base_page)).base_heap_handle) {
            return false;
        }
        // TODO(chromium:1056170): Consider supporting large objects within certain
        // restrictions.
        if BasePage::is_large(base_page) {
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
        let old_size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(header);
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
