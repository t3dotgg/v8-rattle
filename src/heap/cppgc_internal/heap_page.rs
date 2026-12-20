// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-page.cc, src/heap/cppgc-internal/heap-page.h

use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, __atomic_base_usize_1, atomic_usize};
use crate::lib::__atomic::fence::atomic_thread_fence;
use crate::lib::__atomic::memory_order::{memory_order_relaxed, memory_order_seq_cst};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundUp_usize;
use crate::src::copies::base::logging::CmpLTImpl_const_void_ptr_const_u8_ptr;
use crate::src::copies::base::macros::RoundUp_16_usize;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_SlotSet_SlotSetDeleter;
use crate::src::heap::base::basic_slot_set::BasicSlotSet_4;
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kPageSize};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_space::{
    BaseSpace, LargePageSpace, NormalPageSpace, NormalPageSpace_LinearAllocationBuffer,
};
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::SlotSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;

pub unsafe fn AlignAddress(address: *mut u8, alignment: usize) -> *mut u8 {
    RoundUp_usize(address as usize, alignment as isize) as *mut u8
}

impl BasePage {
    pub unsafe fn heap(this: *const Self) -> *mut HeapBase {
        ((*this).base.heap_handle_ as *mut u8).sub(8) as *mut HeapBase
    }

    // static
    pub unsafe fn internal_FromInnerAddress_HeapBase_ptr_void_ptr_5a1ea(
        heap: *const HeapBase,
        address: *mut rt::c_void,
    ) -> *mut Self {
        Self::internal_FromInnerAddress_HeapBase_ptr_void_ptr_16d2f(heap, address) as *mut Self
    }

    // static
    pub unsafe fn internal_FromInnerAddress_HeapBase_ptr_void_ptr_16d2f(
        heap: *const HeapBase,
        address: *const rt::c_void,
    ) -> *const Self {
        PageBackend::Lookup(HeapBase::page_backend_const(heap), address as *const u8) as *const Self
    }

    // static
    pub unsafe fn Destroy(page: *mut Self) {
        if Self::discarded_memory(page) != 0 {
            StatsCollector::DecrementDiscardedMemory(
                HeapBase::stats_collector(RawHeap::heap(BaseSpace::raw_heap(Self::space(page)))),
                Self::discarded_memory(page),
            );
        }
        if Self::is_large(page) {
            LargePage::Destroy(LargePage::internal_From_BasePage_ptr_458e0(page));
        } else {
            NormalPage::Destroy(NormalPage::internal_From_BasePage_ptr_53d57(page));
        }
    }

    pub unsafe fn PayloadStart(this: *mut Self) -> *mut u8 {
        if Self::is_large(this) {
            LargePage::PayloadStart(LargePage::internal_From_BasePage_ptr_458e0(this))
        } else {
            NormalPage::PayloadStart(NormalPage::internal_From_BasePage_ptr_53d57(this))
        }
    }

    pub unsafe fn PayloadStart_const(this: *const Self) -> *const u8 { Self::PayloadStart(this as *mut Self) }

    pub unsafe fn PayloadEnd(this: *mut Self) -> *mut u8 {
        if Self::is_large(this) {
            LargePage::PayloadEnd(LargePage::internal_From_BasePage_ptr_458e0(this))
        } else {
            NormalPage::PayloadEnd(NormalPage::internal_From_BasePage_ptr_53d57(this))
        }
    }

    pub unsafe fn PayloadEnd_const(this: *const Self) -> *const u8 { Self::PayloadEnd(this as *mut Self) }

    pub unsafe fn AllocatedSize(this: *const Self) -> usize {
        if Self::is_large(this) {
            LargePage::PageHeaderSize()
                .wrapping_add(LargePage::PayloadSize(LargePage::internal_From_BasePage_ptr_61197(this)))
        } else {
            NormalPage::PayloadSize()
                .wrapping_add(RoundUp_usize(size_of::<NormalPage>(), kAllocationGranularity as isize))
        }
    }

    pub unsafe fn AllocatedBytesAtLastGC(this: *const Self) -> usize {
        if Self::is_large(this) {
            LargePage::AllocatedBytesAtLastGC(LargePage::internal_From_BasePage_ptr_61197(this))
        } else {
            NormalPage::AllocatedBytesAtLastGC(NormalPage::internal_From_BasePage_ptr_26b62(this))
        }
    }

    pub unsafe fn internal_TryObjectHeaderFromInnerAddress_void_ptr_const_73f94(
        this: *const Self,
        address: *mut rt::c_void,
    ) -> *mut HeapObjectHeader {
        Self::internal_TryObjectHeaderFromInnerAddress_void_ptr_const_c1d61(this, address) as *mut HeapObjectHeader
    }

    pub unsafe fn internal_TryObjectHeaderFromInnerAddress_void_ptr_const_c1d61(
        this: *const Self,
        address: *const rt::c_void,
    ) -> *const HeapObjectHeader {
        if Self::is_large(this) {
            if !LargePage::PayloadContains(LargePage::internal_From_BasePage_ptr_61197(this), address as *const u8) {
                return std::ptr::null::<HeapObjectHeader>();
            }
            LargePage::ObjectHeader_const(LargePage::internal_From_BasePage_ptr_61197(this))
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_26b62(this);
            if !NormalPage::PayloadContains(normal_page, address as *const u8) {
                return std::ptr::null::<HeapObjectHeader>();
            }
            let bitmap: *mut ObjectStartBitmap =
                NormalPage::object_start_bitmap(NormalPage::internal_From_BasePage_ptr_26b62(this));
            let mut header = ObjectStartBitmap::FindHeader_0(bitmap, address as *const u8) as *const HeapObjectHeader;
            // We may find other headers (before this object) because not all object
            // start bits are initially set. The fixup then makes sure that we indeed
            // find the right one.
            let mut object_end: *const u8 = if header.is_null()
                || (header as *const rt::c_void) < Self::PayloadStart_const(this) as *const rt::c_void
            {
                Self::PayloadStart_const(this)
            } else {
                (header as *const u8).add(HeapObjectHeader::AllocatedSize_1(header))
            };
            let page_end = Self::PayloadEnd_const(this);
            while object_end as *const rt::c_void <= address {
                ObjectStartBitmap::SetBit_1(bitmap, object_end);
                header = object_end as *const HeapObjectHeader;
                object_end = object_end.add(HeapObjectHeader::AllocatedSize_1(header));
            }
            if header.is_null() {
                return std::ptr::null::<HeapObjectHeader>();
            }
            // Boundary check.
            if address >= (header as *const u8).add(HeapObjectHeader::AllocatedSize_1(header)) as *const rt::c_void {
                // Found an object below the current address.
                return std::ptr::null::<HeapObjectHeader>();
            }
            if HeapObjectHeader::IsFree_0(header) {
                return std::ptr::null::<HeapObjectHeader>();
            }
            header
        }
    }

    pub unsafe fn AllocateSlotSet(this: *mut Self) {
        unique_ptr_SlotSet_SlotSetDeleter::op_assign(
            &raw mut (*this).slot_set_,
            &mut rt::scoped(unique_ptr_SlotSet_SlotSetDeleter::new_SlotSetDeleter_0(
                BasicSlotSet_4::Allocate(BasicSlotSet_4::BucketsForSize(Self::AllocatedSize(this))) as *mut SlotSet,
                BasePage_SlotSetDeleter { page_size_: Self::AllocatedSize(this) },
            ))
            .0,
        );
    }
}

impl BasePage_SlotSetDeleter {
    pub unsafe fn call(this: *const Self, slot_set: *mut SlotSet) {
        BasicSlotSet_4::Delete(slot_set as *mut BasicSlotSet_4);
    }
}

impl BasePage {
    pub unsafe fn ResetSlotSet(this: *mut Self) {
        unique_ptr_SlotSet_SlotSetDeleter::reset(&raw mut (*this).slot_set_, std::ptr::null_mut::<SlotSet>());
    }

    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, space: *mut BaseSpace, type_: BasePage_PageType) {
        *(this as *mut BasePageHandle) = BasePageHandle::new(&raw mut (*heap).base_HeapHandle);
        (*this).space_ = space;
        (*this).type_ = type_;
        (*this).contains_young_objects_ = false;
        (*this).slot_set_ = unique_ptr_SlotSet_SlotSetDeleter::new_SlotSetDeleter_0(
            std::ptr::null_mut::<SlotSet>(),
            BasePage_SlotSetDeleter { page_size_: 0 },
        );
        (*this).discarded_memory_ = 0;
        (*this).marked_bytes_ = atomic_usize::new_usize(0);
    }

    pub unsafe fn ChangeOwner(this: *mut Self, space: *mut BaseSpace) { (*this).space_ = space; }
}

impl NormalPage {
    // static
    pub unsafe fn TryCreate(page_backend: *mut PageBackend, space: *mut NormalPageSpace) -> *mut Self {
        let memory = PageBackend::TryAllocateNormalPageMemory(page_backend) as *mut rt::c_void;
        if memory.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let normal_page: *mut Self = memory as *mut Self;
        Self::ctor(normal_page, RawHeap::heap(BaseSpace::raw_heap(space as *mut BaseSpace)), space as *mut BaseSpace);
        BasePage::SynchronizedStore(normal_page as *mut BasePage);
        StatsCollector::NotifyAllocatedMemory(
            HeapBase::stats_collector(BasePage::heap(normal_page as *const BasePage)),
            kPageSize as isize,
        );
        // Memory is zero initialized as
        // a) memory retrieved from the OS is zeroed;
        // b) memory retrieved from the page pool was swept and thus is zeroed except
        //    for the first header which will anyways serve as header again.
        //
        // The following is a subset of SetMemoryInaccessible() to establish the
        // invariant that memory is in the same state as it would be after sweeping.
        // This allows to return newly allocated pages to go into that LAB and back
        // into the free list.
        let begin: *mut u8 = Self::PayloadStart(normal_page).add(size_of::<HeapObjectHeader>());
        let size: usize = Self::PayloadSize().wrapping_sub(size_of::<HeapObjectHeader>());
        normal_page
    }

    // static
    pub unsafe fn Destroy(page: *mut Self) {
        let heap: *mut HeapBase = BasePage::heap(page as *const BasePage);
        let space: *const BaseSpace = BasePage::space(page as *const BasePage);
        Self::dtor(page);
        let backend = HeapBase::page_backend(heap);
        StatsCollector::NotifyFreedMemory(HeapBase::stats_collector(heap), kPageSize as isize);
        PageBackend::FreeNormalPageMemory(backend, page as *mut u8);
    }

    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, space: *mut BaseSpace) {
        BasePage::ctor(this as *mut BasePage, heap, space, base_page_page_type::kNormal);
        (*this).allocated_bytes_at_last_gc_ = 0;
        ObjectStartBitmap::ctor(&raw mut (*this).object_start_bitmap_);
    }

    pub unsafe fn begin(this: *mut Self) -> NormalPage_IteratorImpl_HeapObjectHeader {
        let lab: *const NormalPageSpace_LinearAllocationBuffer = NormalPageSpace::linear_allocation_buffer(
            NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(this as *const BasePage)),
        );
        NormalPage_IteratorImpl_HeapObjectHeader::new(
            Self::PayloadStart(this) as *mut HeapObjectHeader,
            (*lab).start(),
            (*lab).size(),
        )
    }

    pub unsafe fn begin_const(this: *const Self) -> NormalPage_IteratorImpl_const_HeapObjectHeader {
        let lab: *const NormalPageSpace_LinearAllocationBuffer = NormalPageSpace::linear_allocation_buffer(
            NormalPageSpace::internal_From_BaseSpace_ref_23387(BasePage::space(this as *const BasePage)),
        );
        NormalPage_IteratorImpl_const_HeapObjectHeader::new(
            Self::PayloadStart_const(this) as *const HeapObjectHeader,
            (*lab).start(),
            (*lab).size(),
        )
    }

    pub unsafe fn PayloadStart(this: *mut Self) -> *mut u8 {
        AlignAddress(this.add(1) as *mut u8, kAllocationGranularity)
    }

    pub unsafe fn PayloadStart_const(this: *const Self) -> *const u8 { Self::PayloadStart(this as *mut Self) }

    pub unsafe fn PayloadEnd(this: *mut Self) -> *mut u8 { Self::PayloadStart(this).add(Self::PayloadSize()) }

    pub unsafe fn PayloadEnd_const(this: *const Self) -> *const u8 { Self::PayloadEnd(this as *mut Self) }
}

impl LargePage {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, space: *mut BaseSpace, size: usize) {
        BasePage::ctor(this as *mut BasePage, heap, space, base_page_page_type::kLarge);
        (*this).payload_size_ = size;
    }

    // static
    pub unsafe fn AllocationSize(payload_size: usize) -> usize { Self::PageHeaderSize().wrapping_add(payload_size) }

    // static
    pub unsafe fn TryCreate(page_backend: *mut PageBackend, space: *mut LargePageSpace, size: usize) -> *mut Self {
        // Ensure that the API-provided alignment guarantees does not violate the
        // internally guaranteed alignment of large page allocations.
        let allocation_size = Self::AllocationSize(size);
        let heap = RawHeap::heap(BaseSpace::raw_heap(space as *mut BaseSpace));
        let memory = PageBackend::TryAllocateLargePageMemory(page_backend, allocation_size) as *mut rt::c_void;
        if memory.is_null() {
            return std::ptr::null_mut::<Self>();
        }
        let page: *mut Self = memory as *mut Self;
        Self::ctor(page, heap, space as *mut BaseSpace, size);
        BasePage::SynchronizedStore(page as *mut BasePage);
        StatsCollector::NotifyAllocatedMemory(
            HeapBase::stats_collector(BasePage::heap(page as *const BasePage)),
            allocation_size as isize,
        );
        page
    }

    // static
    pub unsafe fn Destroy(page: *mut Self) {
        let heap: *mut HeapBase = BasePage::heap(page as *const BasePage);
        let payload_size = Self::PayloadSize(page);
        Self::dtor(page);
        let backend = HeapBase::page_backend(heap);
        StatsCollector::NotifyFreedMemory(HeapBase::stats_collector(heap), Self::AllocationSize(payload_size) as isize);
        PageBackend::FreeLargePageMemory(backend, page as *mut u8);
    }

    pub unsafe fn ObjectHeader(this: *mut Self) -> *mut HeapObjectHeader {
        Self::PayloadStart(this) as *mut HeapObjectHeader
    }

    pub unsafe fn ObjectHeader_const(this: *const Self) -> *const HeapObjectHeader {
        Self::PayloadStart_const(this) as *const HeapObjectHeader
    }

    pub unsafe fn PayloadStart(this: *mut Self) -> *mut u8 { (this as *mut u8).add(Self::PageHeaderSize()) }

    pub unsafe fn PayloadStart_const(this: *const Self) -> *const u8 { Self::PayloadStart(this as *mut Self) }

    pub unsafe fn PayloadEnd(this: *mut Self) -> *mut u8 { Self::PayloadStart(this).add(Self::PayloadSize(this)) }

    pub unsafe fn PayloadEnd_const(this: *const Self) -> *const u8 { Self::PayloadEnd(this as *mut Self) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePage {
    pub base: BasePageHandle,
    pub space_: *mut BaseSpace,
    pub type_: BasePage_PageType,
    pub contains_young_objects_: bool,
    pub slot_set_: unique_ptr_SlotSet_SlotSetDeleter,
    pub discarded_memory_: usize,
    pub marked_bytes_: atomic_usize,
}

impl BasePage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_SlotSet_SlotSetDeleter::dtor(&raw mut (*this).slot_set_); }

    #[inline]
    pub unsafe fn space(this: *const Self) -> *mut BaseSpace { (*this).space_ }

    #[inline]
    pub unsafe fn is_large(this: *const Self) -> bool { (*this).type_ == base_page_page_type::kLarge }

    #[inline]
    pub unsafe fn SynchronizedStore(this: *mut Self) { atomic_thread_fence(memory_order_seq_cst); }

    #[inline]
    pub unsafe fn IncrementDiscardedMemory(this: *mut Self, value: usize) {
        (*this).discarded_memory_ = (*this).discarded_memory_.wrapping_add(value);
    }

    #[inline]
    pub unsafe fn ResetDiscardedMemory(this: *mut Self) { (*this).discarded_memory_ = 0; }

    #[inline]
    pub unsafe fn discarded_memory(this: *const Self) -> usize { (*this).discarded_memory_ }

    #[inline]
    pub unsafe fn IncrementMarkedBytes(this: *mut Self, value: usize) {
        let old_marked_bytes =
            __atomic_base_usize_1::fetch_add(&raw mut (*this).marked_bytes_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn DecrementMarkedBytes(this: *mut Self, value: usize) {
        let old_marked_bytes =
            __atomic_base_usize_1::fetch_sub(&raw mut (*this).marked_bytes_.base, value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn ResetMarkedBytes(this: *mut Self, new_value: usize) {
        __atomic_base_usize_0::store(&raw mut (*this).marked_bytes_.base.base, new_value, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn marked_bytes(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).marked_bytes_.base.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn contains_young_objects(this: *const Self) -> bool { (*this).contains_young_objects_ }

    #[inline]
    pub unsafe fn set_as_containing_young_objects(this: *mut Self, value: bool) {
        (*this).contains_young_objects_ = value;
    }

    #[inline(always)]
    pub unsafe fn slot_set(this: *const Self) -> *mut SlotSet { (*this).slot_set_.get() }
}

pub type BasePage_PageType = u8;
pub mod base_page_page_type {
    pub const kNormal: u8 = 0;
    pub const kLarge: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePage_SlotSetDeleter {
    pub page_size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage {
    pub base: BasePage,
    pub allocated_bytes_at_last_gc_: usize,
    pub object_start_bitmap_: ObjectStartBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage_IteratorImpl_const_HeapObjectHeader {
    pub p_: *const HeapObjectHeader,
    pub lab_start_: *const u8,
    pub lab_size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage_IteratorImpl_HeapObjectHeader {
    pub p_: *mut HeapObjectHeader,
    pub lab_start_: *const u8,
    pub lab_size_: usize,
}

impl NormalPage_IteratorImpl_const_HeapObjectHeader {
    #[inline]
    pub unsafe fn new(p: *const HeapObjectHeader, lab_start: *const u8, lab_size: usize) -> Self {
        let mut this = Self { p_: p, lab_start_: lab_start, lab_size_: lab_size };
        if this.p_ as *const u8 == this.lab_start_ {
            this.p_ = this.p_.add(this.lab_size_ / size_of::<HeapObjectHeader>());
        }
        this
    }
}

impl NormalPage_IteratorImpl_HeapObjectHeader {
    #[inline]
    pub unsafe fn new(p: *mut HeapObjectHeader, lab_start: *const u8, lab_size: usize) -> Self {
        let mut this = Self { p_: p, lab_start_: lab_start, lab_size_: lab_size };
        if this.p_ as *const u8 == this.lab_start_ {
            this.p_ = this.p_.add(this.lab_size_ / size_of::<HeapObjectHeader>());
        }
        this
    }
}

impl NormalPage_IteratorImpl_const_HeapObjectHeader {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *const HeapObjectHeader { (*this).p_ }
}

impl NormalPage_IteratorImpl_HeapObjectHeader {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut HeapObjectHeader { (*this).p_ }
}

impl NormalPage_IteratorImpl_const_HeapObjectHeader {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool { (*this).p_ == other.p_ }
}

impl NormalPage_IteratorImpl_HeapObjectHeader {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool { (*this).p_ == other.p_ }
}

impl NormalPage_IteratorImpl_const_HeapObjectHeader {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: Self) -> bool { !Self::op_eq(this, other) }
}

impl NormalPage_IteratorImpl_HeapObjectHeader {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: Self) -> bool { !Self::op_eq(this, other) }
}

impl NormalPage_IteratorImpl_const_HeapObjectHeader {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        let size = HeapObjectHeader::AllocatedSize_0((*this).p_);
        (*this).p_ = (*this).p_.add(size / size_of::<HeapObjectHeader>());
        if (*this).p_ as *const u8 == (*this).lab_start_ {
            (*this).p_ = (*this).p_.add((*this).lab_size_ / size_of::<HeapObjectHeader>());
        }
        this
    }
}

impl NormalPage_IteratorImpl_HeapObjectHeader {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        let size = HeapObjectHeader::AllocatedSize_0((*this).p_);
        (*this).p_ = (*this).p_.add(size / size_of::<HeapObjectHeader>());
        if (*this).p_ as *const u8 == (*this).lab_start_ {
            (*this).p_ = (*this).p_.add((*this).lab_size_ / size_of::<HeapObjectHeader>());
        }
        this
    }
}

impl NormalPage {
    #[inline]
    pub unsafe fn internal_From_BasePage_ptr_53d57(page: *mut BasePage) -> *mut Self { page as *mut Self }

    #[inline]
    pub unsafe fn internal_From_BasePage_ptr_26b62(page: *const BasePage) -> *const Self {
        Self::internal_From_BasePage_ptr_53d57(page as *mut BasePage)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> NormalPage_IteratorImpl_HeapObjectHeader {
        NormalPage_IteratorImpl_HeapObjectHeader::new(
            Self::PayloadEnd(this) as *mut HeapObjectHeader,
            std::ptr::null::<u8>(),
            0,
        )
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> NormalPage_IteratorImpl_const_HeapObjectHeader {
        NormalPage_IteratorImpl_const_HeapObjectHeader::new(
            Self::PayloadEnd_const(this) as *const HeapObjectHeader,
            std::ptr::null::<u8>(),
            0,
        )
    }

    #[inline]
    pub unsafe fn PayloadContains(this: *const Self, address: *const u8) -> bool {
        Self::PayloadStart_const(this) <= address && address < Self::PayloadEnd_const(this)
    }

    #[inline]
    pub unsafe fn AllocatedBytesAtLastGC(this: *const Self) -> usize { (*this).allocated_bytes_at_last_gc_ }

    #[inline]
    pub unsafe fn SetAllocatedBytesAtLastGC(this: *mut Self, bytes: usize) {
        (*this).allocated_bytes_at_last_gc_ = bytes;
    }

    #[inline]
    pub unsafe fn object_start_bitmap(this: *const Self) -> *mut ObjectStartBitmap {
        &raw mut (*(this as *mut Self)).object_start_bitmap_
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasePage::dtor(this as *mut BasePage); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePage {
    pub base: BasePage,
    pub payload_size_: usize,
}

impl LargePage {
    #[inline]
    pub unsafe fn PageHeaderSize() -> usize {
        // Header should be un-aligned to `kAllocationGranularity` so that adding a
        // `HeapObjectHeader` gets the user object aligned to
        // `kGuaranteedObjectAlignment`.
        RoundUp_16_usize(size_of::<Self>() + size_of::<HeapObjectHeader>()).wrapping_sub(size_of::<HeapObjectHeader>())
    }

    #[inline]
    pub unsafe fn internal_From_BasePage_ptr_458e0(page: *mut BasePage) -> *mut Self { page as *mut Self }

    #[inline]
    pub unsafe fn internal_From_BasePage_ptr_61197(page: *const BasePage) -> *const Self {
        Self::internal_From_BasePage_ptr_458e0(page as *mut BasePage)
    }

    #[inline]
    pub unsafe fn PayloadSize(this: *const Self) -> usize { (*this).payload_size_ }

    #[inline]
    pub unsafe fn ObjectSize(this: *const Self) -> usize {
        (*this).payload_size_.wrapping_sub(size_of::<HeapObjectHeader>())
    }

    #[inline]
    pub unsafe fn AllocatedBytesAtLastGC(this: *const Self) -> usize { Self::ObjectSize(this) }

    #[inline]
    pub unsafe fn PayloadContains(this: *const Self, address: *const u8) -> bool {
        Self::PayloadStart_const(this) <= address && address < Self::PayloadEnd_const(this)
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasePage::dtor(this as *mut BasePage); }
}

impl BasePage {
    // static
    #[inline]
    pub unsafe fn internal_FromPayload_void_ptr_18f29(payload: *mut rt::c_void) -> *mut Self {
        BasePageHandle::internal_FromPayload_void_ptr_7e59e(payload) as *mut Self
    }

    // static
    #[inline]
    pub unsafe fn internal_FromPayload_void_ptr_aee38(payload: *const rt::c_void) -> *const Self {
        BasePageHandle::internal_FromPayload_void_ptr_a359b(payload) as *const Self
    }

    pub unsafe fn ObjectHeaderFromInnerAddress_1(this: *const Self, address: *mut rt::c_void) -> *mut HeapObjectHeader {
        Self::ObjectHeaderFromInnerAddress_1_342(this, address) as *mut HeapObjectHeader
    }

    pub unsafe fn ObjectHeaderFromInnerAddress_0(this: *const Self, address: *mut rt::c_void) -> *mut HeapObjectHeader {
        Self::ObjectHeaderFromInnerAddress_0_342(this, address) as *mut HeapObjectHeader
    }

    pub unsafe fn ObjectHeaderFromInnerAddress_1_342(
        this: *const Self,
        address: *const rt::c_void,
    ) -> *const HeapObjectHeader {
        // This method might be called for |address| found via a Trace method of
        // another object. If |address| is on a newly allocated page , there will
        // be no sync between the page allocation and a concurrent marking thread,
        // resulting in a race with page initialization (specifically with writing
        // the page |type_| field). This can occur when tracing a Member holding a
        // reference to a mixin type
        if Self::is_large(this) {
            return LargePage::ObjectHeader_const(LargePage::internal_From_BasePage_ptr_61197(this));
        }
        // We may find other headers (before this object) because not all object start
        // bits are initially set. The fixup then makes sure that we indeed find the
        // right one.
        let bitmap: *mut ObjectStartBitmap =
            NormalPage::object_start_bitmap(NormalPage::internal_From_BasePage_ptr_26b62(this));
        let mut header = ObjectStartBitmap::FindHeader_1(bitmap, address as *const u8) as *const HeapObjectHeader;
        let mut object_end: *const u8 = if header.is_null()
            || (header as *const rt::c_void) < Self::PayloadStart_const(this) as *const rt::c_void
        {
            Self::PayloadStart_const(this)
        } else {
            (header as *const u8).add(HeapObjectHeader::AllocatedSize_1(header))
        };
        let page_end = Self::PayloadEnd_const(this);
        let lab: *const NormalPageSpace_LinearAllocationBuffer = NormalPageSpace::linear_allocation_buffer(
            NormalPageSpace::internal_From_BaseSpace_ref_23387(Self::space(this)),
        );
        let lab_start = if (*lab).size() != 0 { (*lab).start() } else { std::ptr::null_mut::<u8>() } as *const u8;
        let lab_size: usize = (*lab).size();
        while object_end as *const rt::c_void <= address {
            if !lab_start.is_null() && object_end == lab_start {
                // Jump over current lab.
                object_end = lab_start.add(lab_size);
                continue;
            }
            ObjectStartBitmap::SetBit_1(bitmap, object_end);
            header = object_end as *const HeapObjectHeader;
            object_end = object_end.add(HeapObjectHeader::AllocatedSize_1(header));
        }
        let _cmp = CmpLTImpl_const_void_ptr_const_u8_ptr(
            address,
            (header as *const u8).add(HeapObjectHeader::AllocatedSize_1(header)),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"address < reinterpret_cast<ConstAddress>(header) + header->AllocatedSize<AccessMode::kAtomic>()"
        );
        header
    }

    pub unsafe fn ObjectHeaderFromInnerAddress_0_342(
        this: *const Self,
        address: *const rt::c_void,
    ) -> *const HeapObjectHeader {
        // This method might be called for |address| found via a Trace method of
        // another object. If |address| is on a newly allocated page , there will
        // be no sync between the page allocation and a concurrent marking thread,
        // resulting in a race with page initialization (specifically with writing
        // the page |type_| field). This can occur when tracing a Member holding a
        // reference to a mixin type
        if Self::is_large(this) {
            return LargePage::ObjectHeader_const(LargePage::internal_From_BasePage_ptr_61197(this));
        }
        // We may find other headers (before this object) because not all object start
        // bits are initially set. The fixup then makes sure that we indeed find the
        // right one.
        let bitmap: *mut ObjectStartBitmap =
            NormalPage::object_start_bitmap(NormalPage::internal_From_BasePage_ptr_26b62(this));
        let mut header = ObjectStartBitmap::FindHeader_0(bitmap, address as *const u8) as *const HeapObjectHeader;
        let mut object_end: *const u8 = if header.is_null()
            || (header as *const rt::c_void) < Self::PayloadStart_const(this) as *const rt::c_void
        {
            Self::PayloadStart_const(this)
        } else {
            (header as *const u8).add(HeapObjectHeader::AllocatedSize_1(header))
        };
        let page_end = Self::PayloadEnd_const(this);
        let lab: *const NormalPageSpace_LinearAllocationBuffer = NormalPageSpace::linear_allocation_buffer(
            NormalPageSpace::internal_From_BaseSpace_ref_23387(Self::space(this)),
        );
        let lab_start = if (*lab).size() != 0 { (*lab).start() } else { std::ptr::null_mut::<u8>() } as *const u8;
        let lab_size: usize = (*lab).size();
        while object_end as *const rt::c_void <= address {
            if !lab_start.is_null() && object_end == lab_start {
                // Jump over current lab.
                object_end = lab_start.add(lab_size);
                continue;
            }
            ObjectStartBitmap::SetBit_1(bitmap, object_end);
            header = object_end as *const HeapObjectHeader;
            object_end = object_end.add(HeapObjectHeader::AllocatedSize_1(header));
        }
        let _cmp = CmpLTImpl_const_void_ptr_const_u8_ptr(
            address,
            (header as *const u8).add(HeapObjectHeader::AllocatedSize_1(header)),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"address < reinterpret_cast<ConstAddress>(header) + header->AllocatedSize<AccessMode::kAtomic>()"
        );
        header
    }

    pub unsafe fn ObjectHeaderFromInnerAddressConcurrent_1(
        this: *const Self,
        address: *const rt::c_void,
    ) -> *const HeapObjectHeader {
        if Self::is_large(this) {
            return LargePage::ObjectHeader_const(LargePage::internal_From_BasePage_ptr_61197(this));
        }
        let bitmap: *mut ObjectStartBitmap =
            NormalPage::object_start_bitmap(NormalPage::internal_From_BasePage_ptr_26b62(this));
        let header = ObjectStartBitmap::FindHeader_1(bitmap, address as *const u8) as *const HeapObjectHeader;
        let _cmp = CmpLTImpl_const_void_ptr_const_u8_ptr(
            address,
            (header as *const u8).add(HeapObjectHeader::AllocatedSize_1(header)),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"address < reinterpret_cast<ConstAddress>(header) + header->AllocatedSize<AccessMode::kAtomic>()"
        );
        header
    }

    #[inline(always)]
    pub unsafe fn GetOrAllocateSlotSet(this: *mut Self) -> *mut SlotSet {
        if !(*this).slot_set_.to_bool() {
            Self::AllocateSlotSet(this);
        }
        (*this).slot_set_.op_deref_SlotSet_ptr_0()
    }
}

impl NormalPage {
    // static
    #[inline]
    pub unsafe fn PayloadSize() -> usize {
        kPageSize.wrapping_sub(RoundUp_usize(size_of::<Self>(), kAllocationGranularity as isize))
    }
}
