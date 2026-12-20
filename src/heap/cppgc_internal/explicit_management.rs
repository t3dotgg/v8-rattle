// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/explicit-management.cc

use crate::include::cppgc::explicit_management::ExplicitManagementImpl;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::src::copies::base::macros::RoundUp_8_usize;
use crate::src::heap::cppgc_internal::free_list::{FreeList, FreeList_Block};
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kLargeObjectSizeThreshold};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, NormalPageSpace, NormalPageSpace_LinearAllocationBuffer};
use crate::src::heap::cppgc_internal::memory::SetMemoryInaccessible;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;

pub unsafe fn InGC(heap_handle: *mut HeapHandle) -> bool {
    let heap = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle) as *const HeapBase;
    // Whenever the GC is active, avoid modifying the object as it may mess with
    // state that the GC needs.
    HeapBase::in_atomic_pause(heap)
        || !HeapBase::marker(heap).is_null()
        || Sweeper::IsSweepingInProgress(HeapBase::sweeper_const(heap))
}

impl ExplicitManagementImpl {
    pub unsafe fn FreeUnreferencedObject(heap_handle: *mut HeapHandle, object: *mut rt::c_void) {
        if InGC(heap_handle) {
            return;
        }
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object);
        HeapBase::RemoveSampledObject(HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle), header);
        HeapObjectHeader::Finalize(header);
        // `object` is guaranteed to be of type GarbageCollected, so getting the
        // BasePage is okay for regular and large objects.
        let base_page = BasePage::internal_FromPayload_void_ptr_18f29(object);
        let object_size: usize = {
            let mut t_1 = rt::room!(ObjectView<0>);
            ObjectView::<0>::internal_ctor_HeapObjectHeader_ref_f0515(&raw mut t_1, header);
            ObjectView::<0>::internal_Size_const_e5911(&raw mut t_1)
        };
        let heap_base = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        if HeapBase::generational_gc_supported(heap_base) {
            OldToNewRememberedSet::InvalidateRememberedSlotsInRange(
                HeapBase::remembered_set(heap_base),
                object,
                (object as *mut u8).add(object_size) as *mut rt::c_void,
            );
            // If this object was registered as remembered, remove it. Do that before
            // the page gets destroyed.
            OldToNewRememberedSet::InvalidateRememberedSourceObject(HeapBase::remembered_set(heap_base), header);
            if HeapObjectHeader::IsMarked_0(header) {
                BasePage::DecrementMarkedBytes(
                    base_page,
                    if HeapObjectHeader::IsLargeObject_0(header) {
                        LargePage::PayloadSize(BasePage::internal_FromPayload_void_ptr_18f29(header as *mut rt::c_void)
                            as *const LargePage)
                    } else {
                        HeapObjectHeader::AllocatedSize_0(header)
                    },
                );
            }
        }
        if BasePage::is_large(base_page) {
            // Large object.
            BaseSpace::RemovePage(BasePage::space(base_page), base_page);
            StatsCollector::NotifyExplicitFree(
                HeapBase::stats_collector(BasePage::heap(base_page)),
                LargePage::PayloadSize(LargePage::internal_From_BasePage_ptr_458e0(base_page)),
            );
            LargePage::Destroy(LargePage::internal_From_BasePage_ptr_458e0(base_page));
        } else {
            // Regular object.
            let header_size = HeapObjectHeader::AllocatedSize_0(header);
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(base_page);
            let normal_space = BasePage::space(base_page) as *mut NormalPageSpace;
            let lab = NormalPageSpace::linear_allocation_buffer(normal_space);
            let payload_end = HeapObjectHeader::ObjectEnd_0(header) as *const u8;
            SetMemoryInaccessible(header as *mut rt::c_void, header_size);
            if payload_end == (*lab).start() as *const u8 {
                // Returning to LAB.
                NormalPageSpace_LinearAllocationBuffer::Set(
                    lab,
                    header as *mut u8,
                    (*lab).size().wrapping_add(header_size),
                );
                ObjectStartBitmap::ClearBit::<0>(NormalPage::object_start_bitmap(normal_page), (*lab).start());
            } else {
                // Returning to free list.
                StatsCollector::NotifyExplicitFree(HeapBase::stats_collector(BasePage::heap(base_page)), header_size);
                FreeList::Add(
                    NormalPageSpace::free_list(normal_space),
                    FreeList_Block { address: header as *mut rt::c_void, size: header_size },
                );
                // No need to update the bitmap as the same bit is reused for the free
                // list entry.
            }
        }
    }
}

pub unsafe fn Grow(
    header: *mut HeapObjectHeader,
    base_page: *mut BasePage,
    new_size: usize,
    size_delta: usize,
) -> bool {
    let normal_space = BasePage::space(base_page) as *mut NormalPageSpace;
    let lab = NormalPageSpace::linear_allocation_buffer(normal_space);
    if (*lab).start() == HeapObjectHeader::ObjectEnd_0(header) && (*lab).size() >= size_delta {
        // LABs are considered used memory which means that no allocated size
        // adjustments are needed.
        NormalPageSpace_LinearAllocationBuffer::Allocate(lab, size_delta);
        HeapObjectHeader::SetAllocatedSize(header, new_size);
        let heap_base = RawHeap::heap(BaseSpace::raw_heap(normal_space as *mut BaseSpace));
        if HeapBase::generational_gc_supported(heap_base) {
            if HeapObjectHeader::IsMarked_0(header) {
                BasePage::IncrementMarkedBytes(base_page, HeapObjectHeader::AllocatedSize_0(header));
            }
        }
        return true;
    }
    false
}

pub unsafe fn Shrink(
    header: *mut HeapObjectHeader,
    base_page: *mut BasePage,
    new_size: usize,
    size_delta: usize,
) -> bool {
    let normal_space = BasePage::space(base_page) as *mut NormalPageSpace;
    let lab = NormalPageSpace::linear_allocation_buffer(normal_space);
    let free_start = HeapObjectHeader::ObjectEnd_0(header).offset((size_delta as isize).wrapping_neg());
    if (*lab).start() == HeapObjectHeader::ObjectEnd_0(header) {
        // LABs are considered used memory which means that no allocated size
        // adjustments are needed.
        NormalPageSpace_LinearAllocationBuffer::Set(lab, free_start, (*lab).size().wrapping_add(size_delta));
        SetMemoryInaccessible((*lab).start() as *mut rt::c_void, size_delta);
        HeapObjectHeader::SetAllocatedSize(header, new_size);
    } else if size_delta >= ObjectAllocator::kSmallestSpaceSize {
        // Heuristic: Only return memory to the free list if the block is larger
        // than the smallest size class.
        SetMemoryInaccessible(free_start as *mut rt::c_void, size_delta);
        StatsCollector::NotifyExplicitFree(HeapBase::stats_collector(BasePage::heap(base_page)), size_delta);
        FreeList::Add(
            NormalPageSpace::free_list(normal_space),
            FreeList_Block { address: free_start as *mut rt::c_void, size: size_delta },
        );
        ObjectStartBitmap::SetBit::<0>(
            NormalPage::object_start_bitmap(NormalPage::internal_From_BasePage_ptr_53d57(base_page)),
            free_start,
        );
        HeapObjectHeader::SetAllocatedSize(header, new_size);
    }
    let heap = BasePage::heap(base_page);
    if HeapBase::generational_gc_supported(heap) {
        OldToNewRememberedSet::InvalidateRememberedSlotsInRange(
            HeapBase::remembered_set(heap),
            free_start as *mut rt::c_void,
            free_start.add(size_delta) as *mut rt::c_void,
        );
        if HeapObjectHeader::IsMarked_0(header) {
            BasePage::DecrementMarkedBytes(base_page, HeapObjectHeader::AllocatedSize_0(header));
        }
    }
    // Return success in any case, as we want to avoid that embedders start
    // copying memory because of small deltas.
    true
}

impl ExplicitManagementImpl {
    pub unsafe fn Resize(object: *mut rt::c_void, new_object_size: usize) -> bool {
        // `object` is guaranteed to be of type GarbageCollected, so getting the
        // BasePage is okay for regular and large objects.
        let base_page = BasePage::internal_FromPayload_void_ptr_18f29(object);
        if InGC(&raw mut (*BasePage::heap(base_page)).base_HeapHandle) {
            return false;
        }
        // TODO(chromium:1056170): Consider supporting large objects within certain
        // restrictions.
        if BasePage::is_large(base_page) {
            return false;
        }
        let new_size = RoundUp_8_usize(size_of::<HeapObjectHeader>().wrapping_add(new_object_size));
        // Size should not overflow.
        const { assert!(size_of::<HeapObjectHeader>() >= kAllocationGranularity) };
        if new_size >= kLargeObjectSizeThreshold {
            return false;
        }
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object);
        let old_size = HeapObjectHeader::AllocatedSize_0(header);
        if new_size > old_size {
            return Grow(header, base_page, new_size, new_size.wrapping_sub(old_size));
        } else if old_size > new_size {
            return Shrink(header, base_page, new_size, old_size.wrapping_sub(new_size));
        }
        // Same size considering internal restrictions, e.g. alignment.
        true
    }
}
