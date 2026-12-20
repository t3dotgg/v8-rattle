// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-page.cc, src/heap/cppgc-internal/heap-page.h

use std::ptr;
use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic,
    atomic_thread_fence,
};
use crate::lib::memory::unique_ptr_2;
use crate::src::base::logging::v8_fatal;
use crate::src::base::macros::{round_up, round_up_usize};
use crate::src::copies::base::logging::cmp_lt_impl_lhs_str;
use crate::src::heap::base::basic_slot_set::BasicSlotSet;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, LinearAllocationBuffer, NormalPageSpace};
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::SlotSet;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector;
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{
    src::heap::cppgc_internal::globals::LARGE_OBJECT_SIZE_THRESHOLD,
    src::heap::cppgc_internal::globals::PAGE_OFFSET_MASK,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePage {
    pub base: BasePageHandle,
    pub space: *mut BaseSpace,
    pub type_: BasePagePageType,
    pub contains_young_objects: bool,
    pub slot_set: unique_ptr_2<SlotSet, SlotSetDeleter>,
    pub discarded_memory: usize,
    pub marked_bytes: atomic<usize, AtomicBaseTrue<usize>>,
}

impl BasePage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <unique_ptr_2<SlotSet, SlotSetDeleter>>::destroy_slot_set(&raw mut (*this).slot_set);
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BasePagePageType {
    Normal,
    Large,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotSetDeleter {
    pub page_size: usize,
}

impl BasePage {
    #[inline]
    pub unsafe fn space(this: *const Self) -> *mut BaseSpace { (*this).space }

    #[inline]
    pub unsafe fn is_large(this: *const Self) -> bool { matches!((*this).type_, BasePagePageType::Large) }

    #[inline]
    pub unsafe fn synchronized_store(this: *mut Self) { atomic_thread_fence(MEMORY_ORDER_SEQ_CST); }

    #[inline]
    pub unsafe fn increment_discarded_memory(this: *mut Self, value: usize) {
        rt::dcheck!((*this).discarded_memory.wrapping_add(value) >= (*this).discarded_memory);
        (*this).discarded_memory = (*this).discarded_memory.wrapping_add(value);
    }

    #[inline]
    pub unsafe fn reset_discarded_memory(this: *mut Self) { (*this).discarded_memory = 0; }

    #[inline]
    pub unsafe fn discarded_memory(this: *const Self) -> usize { (*this).discarded_memory }

    #[inline]
    pub unsafe fn increment_marked_bytes(this: *mut Self, value: usize) {
        AtomicBaseTrue::fetch_add(&raw mut (*this).marked_bytes.base, value, MEMORY_ORDER_RELAXED);
        // DCHECK_GE(old_marked_bytes + value, old_marked_bytes);
    }

    #[inline]
    pub unsafe fn decrement_marked_bytes(this: *mut Self, value: usize) {
        AtomicBaseTrue::fetch_sub(&raw mut (*this).marked_bytes.base, value, MEMORY_ORDER_RELAXED);
        // DCHECK_LE(old_marked_bytes - value, old_marked_bytes);
    }

    #[inline]
    pub unsafe fn reset_marked_bytes(this: *mut Self, new_value: usize) {
        __atomic_base::store(&raw mut (*this).marked_bytes.base.base, new_value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn marked_bytes(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).marked_bytes.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn contains_young_objects(this: *const Self) -> bool { (*this).contains_young_objects }

    #[inline]
    pub unsafe fn set_as_containing_young_objects(this: *mut Self, value: bool) {
        (*this).contains_young_objects = value;
    }

    #[inline(always)]
    pub unsafe fn slot_set(this: *const Self) -> *mut SlotSet { (*this).slot_set.get_2() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage {
    pub base: BasePage,
    pub allocated_bytes_at_last_gc: usize,
    pub object_start_bitmap: ObjectStartBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageIteratorImpl<T> {
    pub p: T,
    pub lab_start: *const u8,
    pub lab_size: usize,
}

impl NormalPageIteratorImpl<*const HeapObjectHeader> {
    #[inline]
    pub unsafe fn new(p: *const HeapObjectHeader, lab_start: *const u8, lab_size: usize) -> Self {
        let mut this = Self { p, lab_start, lab_size };
        // DCHECK(p);
        // DCHECK_EQ(0, (lab_size & (sizeof(T) - 1)));
        if this.p as *const u8 == this.lab_start {
            this.p = this.p.add(this.lab_size / size_of::<HeapObjectHeader>());
        }
        this
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: Self) -> bool { (*this).p == other.p }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>((*this).p);
        // DCHECK_EQ(0, (size & (sizeof(T) - 1)));
        (*this).p = (*this).p.add(size / size_of::<HeapObjectHeader>());
        if (*this).p as *const u8 == (*this).lab_start {
            (*this).p = (*this).p.add((*this).lab_size / size_of::<HeapObjectHeader>());
        }
        this
    }
}

impl NormalPageIteratorImpl<*mut HeapObjectHeader> {
    #[inline]
    pub unsafe fn new(p: *mut HeapObjectHeader, lab_start: *const u8, lab_size: usize) -> Self {
        let mut this = Self { p, lab_start, lab_size };
        // DCHECK(p);
        // DCHECK_EQ(0, (lab_size & (sizeof(T) - 1)));
        if this.p as *const u8 == this.lab_start {
            this.p = this.p.add(this.lab_size / size_of::<HeapObjectHeader>());
        }
        this
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: Self) -> bool { (*this).p == other.p }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        let size = HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>((*this).p);
        // DCHECK_EQ(0, (size & (sizeof(T) - 1)));
        (*this).p = (*this).p.add(size / size_of::<HeapObjectHeader>());
        if (*this).p as *const u8 == (*this).lab_start {
            (*this).p = (*this).p.add((*this).lab_size / size_of::<HeapObjectHeader>());
        }
        this
    }
}

impl<T: Copy> NormalPageIteratorImpl<T> {
    #[inline]
    pub unsafe fn deref(this: *mut Self) -> T { (*this).p }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: Self) -> bool
    where
        Self: Eq,
    {
        !<Self as Eq>::eq(this, other)
    }
}

impl NormalPage {
    #[inline]
    // DCHECK(!page->is_large());
    pub unsafe fn from_mut(page: *mut BasePage) -> *mut Self { page as *mut Self }

    #[inline]
    pub unsafe fn from(page: *const BasePage) -> *const Self { Self::from_mut(page as *mut BasePage) }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> NormalPageIteratorImpl<*mut HeapObjectHeader> {
        NormalPageIteratorImpl::<*mut HeapObjectHeader>::new(
            Self::payload_end_mut(this) as *mut HeapObjectHeader,
            ptr::null(),
            0,
        )
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> NormalPageIteratorImpl<*const HeapObjectHeader> {
        NormalPageIteratorImpl::<*const HeapObjectHeader>::new(
            Self::payload_end(this) as *const HeapObjectHeader,
            ptr::null(),
            0,
        )
    }

    #[inline]
    pub unsafe fn payload_contains(this: *const Self, address: *const u8) -> bool {
        Self::payload_start(this) <= address && address < Self::payload_end(this)
    }

    #[inline]
    pub unsafe fn allocated_bytes_at_last_gc(this: *const Self) -> usize { (*this).allocated_bytes_at_last_gc }

    #[inline]
    pub unsafe fn set_allocated_bytes_at_last_gc(this: *mut Self, bytes: usize) {
        (*this).allocated_bytes_at_last_gc = bytes;
    }

    #[inline]
    pub unsafe fn object_start_bitmap(this: *const Self) -> *mut ObjectStartBitmap {
        &raw mut (*(this as *mut Self)).object_start_bitmap
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasePage::destroy(this as *mut BasePage); }
}

rt::forward!(NormalPageIteratorImpl<*const HeapObjectHeader> as Eq: eq(this: *const Self, other: Self) -> bool = Self::eq);
rt::forward!(NormalPageIteratorImpl<*mut HeapObjectHeader> as Eq: eq(this: *const Self, other: Self) -> bool = Self::eq);

pub trait Eq: Sized {
    unsafe fn eq(this: *const Self, other: Self) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePage {
    pub base: BasePage,
    pub payload_size: usize,
}

impl LargePage {
    #[inline]
    pub unsafe fn page_header_size() -> usize {
        // Header should be un-aligned to `ALLOCATION_GRANULARITY` so that adding a
        // `HeapObjectHeader` gets the user object aligned to
        // `kGuaranteedObjectAlignment`.
        round_up::<16>(size_of::<Self>() + size_of::<HeapObjectHeader>()).wrapping_sub(size_of::<HeapObjectHeader>())
    }

    #[inline]
    // DCHECK(page->is_large());
    pub unsafe fn from_mut(page: *mut BasePage) -> *mut Self { page as *mut Self }

    #[inline]
    pub unsafe fn from(page: *const BasePage) -> *const Self { Self::from_mut(page as *mut BasePage) }

    #[inline]
    pub unsafe fn payload_size(this: *const Self) -> usize { (*this).payload_size }

    #[inline]
    // DCHECK_GT(payload_size, sizeof(HeapObjectHeader));
    pub unsafe fn object_size(this: *const Self) -> usize {
        (*this).payload_size.wrapping_sub(size_of::<HeapObjectHeader>())
    }

    #[inline]
    pub unsafe fn allocated_bytes_at_last_gc(this: *const Self) -> usize { Self::object_size(this) }

    #[inline]
    pub unsafe fn payload_contains(this: *const Self, address: *const u8) -> bool {
        Self::payload_start(this) <= address && address < Self::payload_end(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BasePage::destroy(this as *mut BasePage); }
}

impl BasePage {
    #[inline]
    pub unsafe fn from_payload_mut(payload: *mut rt::c_void) -> *mut Self {
        BasePageHandle::from_payload_mut(payload) as *mut Self
    }

    #[inline]
    pub unsafe fn from_payload(payload: *const rt::c_void) -> *const Self {
        BasePageHandle::from_payload(payload) as *const Self
    }

    /// |address| must refer to real object.
    /// These methods must run on the main thread as they may fix up object start
    /// bits.
    pub unsafe fn object_header_from_inner_address_mut<const MODE: u8>(
        this: *const Self,
        address: *mut rt::c_void,
    ) -> *mut HeapObjectHeader {
        Self::object_header_from_inner_address::<MODE>(this, address) as *mut HeapObjectHeader
    }

    pub unsafe fn object_header_from_inner_address<const MODE: u8>(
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
            return LargePage::object_header(LargePage::from(this));
        }
        // We may find other headers (before this object) because not all object start
        // bits are initially set. The fixup then makes sure that we indeed find the
        // right one.
        let bitmap = NormalPage::object_start_bitmap(NormalPage::from(this));
        let mut header =
            ObjectStartBitmap::find_header::<MODE>(bitmap, address as *const u8) as *const HeapObjectHeader;
        let mut object_end: *const u8 =
            if header.is_null() || (header as *const rt::c_void) < Self::payload_start(this) as *const rt::c_void {
                Self::payload_start(this)
            } else {
                (header as *const u8).add(HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header))
            };
        Self::payload_end(this);
        let lab = NormalPageSpace::linear_allocation_buffer_mut(NormalPageSpace::from_mut(Self::space(this)))
            as *const LinearAllocationBuffer;
        let lab_start = if (*lab).size() != 0 { (*lab).start() } else { ptr::null_mut::<u8>() } as *const u8;
        let lab_size = (*lab).size();
        while object_end as *const rt::c_void <= address {
            // Assuming no past-the-end pointers, object_end may not refer to the
            // payload end.
            // DCHECK_NE(object_end, page_end);
            if !lab_start.is_null() && object_end == lab_start {
                // Jump over current lab.
                object_end = lab_start.add(lab_size);
                continue;
            }
            ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(bitmap, object_end);
            header = object_end as *const HeapObjectHeader;
            object_end = object_end.add(HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header));
        }
        // DCHECK_LT(address, object_end);
        // Make sure that the pointer is within the object bounds.
        let _cmp = cmp_lt_impl_lhs_str(
            address,
            (header as *const u8).add(HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header)),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"address < reinterpret_cast<ConstAddress>(header) + header->AllocatedSize<AccessMode::kAtomic>()"
        );
        // DCHECK_NE(FREE_LIST_GC_INFO_INDEX, header->get_gc_info_index<mode>());
        header
    }

    pub unsafe fn object_header_from_inner_address_concurrent(
        this: *const Self,
        address: *const rt::c_void,
    ) -> *const HeapObjectHeader {
        if Self::is_large(this) {
            return LargePage::object_header(LargePage::from(this));
        }
        let bitmap = NormalPage::object_start_bitmap(NormalPage::from(this));
        let header = ObjectStartBitmap::find_header::<{ AccessMode::Atomic as u8 }>(bitmap, address as *const u8)
            as *const HeapObjectHeader;
        // Make sure that the pointer is within the object bounds.
        let _cmp = cmp_lt_impl_lhs_str(
            address,
            (header as *const u8).add(HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header)),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"address < reinterpret_cast<ConstAddress>(header) + header->AllocatedSize<AccessMode::kAtomic>()"
        );
        // DCHECK_NE(FREE_LIST_GC_INFO_INDEX, header->get_gc_info_index<mode>());
        header
    }

    #[inline(always)]
    pub unsafe fn get_or_allocate_slot_set(this: *mut Self) -> *mut SlotSet {
        if !(*this).slot_set.to_bool() {
            Self::allocate_slot_set(this);
        }
        (*this).slot_set.deref_slot_set()
    }
}

impl NormalPage {
    #[inline]
    pub unsafe fn payload_size() -> usize {
        PAGE_SIZE.wrapping_sub(round_up_usize(size_of::<Self>(), ALLOCATION_GRANULARITY as isize))
    }
}

pub unsafe fn align_address(address: *mut u8, alignment: usize) -> *mut u8 {
    round_up_usize(address as usize, alignment as isize) as *mut u8
}

impl BasePage {
    pub unsafe fn heap(this: *const Self) -> *mut HeapBase {
        ((*this).base.heap_handle as *mut u8).sub(offset_of!(HeapBase, base_heap_handle)) as *mut HeapBase
    }

    pub unsafe fn from_inner_address_mut(heap: *const HeapBase, address: *mut rt::c_void) -> *mut Self {
        Self::from_inner_address(heap, address) as *mut Self
    }

    pub unsafe fn from_inner_address(heap: *const HeapBase, address: *const rt::c_void) -> *const Self {
        PageBackend::lookup(HeapBase::page_backend(heap), address as *const u8) as *const Self
    }

    pub unsafe fn destroy_with_page(page: *mut Self) {
        if Self::discarded_memory(page) != 0 {
            StatsCollector::decrement_discarded_memory(
                HeapBase::stats_collector(RawHeap::heap(BaseSpace::raw_heap(Self::space(page)))),
                Self::discarded_memory(page),
            );
        }
        if Self::is_large(page) {
            LargePage::destroy_with_page(LargePage::from_mut(page));
        } else {
            NormalPage::destroy_with_page(NormalPage::from_mut(page));
        }
    }

    pub unsafe fn payload_start_mut(this: *mut Self) -> *mut u8 {
        if Self::is_large(this) {
            LargePage::payload_start_mut(LargePage::from_mut(this))
        } else {
            NormalPage::payload_start_mut(NormalPage::from_mut(this))
        }
    }

    pub unsafe fn payload_start(this: *const Self) -> *const u8 { Self::payload_start_mut(this as *mut Self) }

    pub unsafe fn payload_end_mut(this: *mut Self) -> *mut u8 {
        if Self::is_large(this) {
            LargePage::payload_end_mut(LargePage::from_mut(this))
        } else {
            NormalPage::payload_end_mut(NormalPage::from_mut(this))
        }
    }

    pub unsafe fn payload_end(this: *const Self) -> *const u8 { Self::payload_end_mut(this as *mut Self) }

    /// Size of the payload with the page header.
    pub unsafe fn allocated_size(this: *const Self) -> usize {
        if Self::is_large(this) {
            LargePage::page_header_size().wrapping_add(LargePage::payload_size(LargePage::from(this)))
        } else {
            NormalPage::payload_size()
                .wrapping_add(round_up_usize(size_of::<NormalPage>(), ALLOCATION_GRANULARITY as isize))
        }
    }

    /// Returns the size of live objects on the page at the last GC.
    /// The counter is update after sweeping.
    pub unsafe fn allocated_bytes_at_last_gc(this: *const Self) -> usize {
        if Self::is_large(this) {
            LargePage::allocated_bytes_at_last_gc(LargePage::from(this))
        } else {
            NormalPage::allocated_bytes_at_last_gc(NormalPage::from(this))
        }
    }

    /// |address| is guaranteed to point into the page but not payload. Returns
    /// nullptr when pointing into free list entries and the valid header
    /// otherwise. The function is not thread-safe and cannot be called when
    /// e.g. sweeping is in progress.
    pub unsafe fn try_object_header_from_inner_address_mut(
        this: *const Self,
        address: *mut rt::c_void,
    ) -> *mut HeapObjectHeader {
        Self::try_object_header_from_inner_address(this, address) as *mut HeapObjectHeader
    }

    pub unsafe fn try_object_header_from_inner_address(
        this: *const Self,
        address: *const rt::c_void,
    ) -> *const HeapObjectHeader {
        if Self::is_large(this) {
            if !LargePage::payload_contains(LargePage::from(this), address as *const u8) {
                return ptr::null();
            }
            LargePage::object_header(LargePage::from(this))
        } else {
            let normal_page = NormalPage::from(this);
            if !NormalPage::payload_contains(normal_page, address as *const u8) {
                return ptr::null();
            }
            // Check that the space has no linear allocation buffer.
            rt::dcheck!(
                (*NormalPageSpace::linear_allocation_buffer_mut(NormalPageSpace::from_mut(Self::space(
                    normal_page as *const Self
                ))))
                .size()
                    == 0
            );
            let bitmap = NormalPage::object_start_bitmap(NormalPage::from(this));
            let mut header =
                ObjectStartBitmap::find_header::<{ AccessMode::NonAtomic as u8 }>(bitmap, address as *const u8)
                    as *const HeapObjectHeader;
            // We may find other headers (before this object) because not all object
            // start bits are initially set. The fixup then makes sure that we indeed
            // find the right one.
            let mut object_end: *const u8 =
                if header.is_null() || (header as *const rt::c_void) < Self::payload_start(this) as *const rt::c_void {
                    Self::payload_start(this)
                } else {
                    (header as *const u8).add(HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header))
                };
            Self::payload_end(this);
            while object_end as *const rt::c_void <= address {
                // DCHECK_NE(object_end, page_end);
                ObjectStartBitmap::set_bit::<{ AccessMode::Atomic as u8 }>(bitmap, object_end);
                header = object_end as *const HeapObjectHeader;
                object_end = object_end.add(HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header));
            }
            if header.is_null() {
                return ptr::null();
            }
            // Boundary check.
            if address
                >= (header as *const u8).add(HeapObjectHeader::allocated_size::<{ AccessMode::Atomic as u8 }>(header))
                    as *const rt::c_void
            {
                // Found an object below the current address.
                return ptr::null();
            }
            if HeapObjectHeader::is_free::<{ AccessMode::NonAtomic as u8 }>(header) {
                return ptr::null();
            }
            // DCHECK_NE(FREE_LIST_GC_INFO_INDEX, header->get_gc_info_index());
            header
        }
    }

    pub unsafe fn allocate_slot_set(this: *mut Self) {
        // DCHECK_NULL(slot_set);
        <unique_ptr_2<SlotSet, SlotSetDeleter>>::assign_move(
            &raw mut (*this).slot_set,
            &mut rt::scoped(<unique_ptr_2<SlotSet, SlotSetDeleter>>::with_ptr_move(
                BasicSlotSet::<4>::allocate(BasicSlotSet::<4>::buckets_for_size(Self::allocated_size(this)))
                    as *mut SlotSet,
                SlotSetDeleter { page_size: Self::allocated_size(this) },
            ))
            .0,
        );
    }
}

impl SlotSetDeleter {
    pub unsafe fn call(this: *const Self, slot_set: *mut SlotSet) {
        rt::dcheck!(!slot_set.is_null());
        BasicSlotSet::delete(slot_set as *mut BasicSlotSet<4>);
    }
}

impl BasePage {
    pub unsafe fn reset_slot_set(this: *mut Self) {
        <unique_ptr_2<SlotSet, SlotSetDeleter>>::reset_slot_set(&raw mut (*this).slot_set, ptr::null_mut());
    }

    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, space: *mut BaseSpace, type_: BasePagePageType) {
        *(this as *mut BasePageHandle) = BasePageHandle::new(&raw mut (*heap).base_heap_handle);
        (*this).space = space;
        (*this).type_ = type_;
        (*this).contains_young_objects = false;
        (*this).slot_set = unique_ptr_2::with_ptr_move(ptr::null_mut(), SlotSetDeleter { page_size: 0 });
        (*this).discarded_memory = 0;
        (*this).marked_bytes = atomic::from_value(0);
        rt::dcheck!(0 == (this as usize & PAGE_OFFSET_MASK));
        rt::dcheck!(HeapBase::raw_heap_mut(heap) == BaseSpace::raw_heap((*this).space));
    }

    pub unsafe fn change_owner(this: *mut Self, space: *mut BaseSpace) {
        rt::dcheck!(BaseSpace::raw_heap((*this).space) == BaseSpace::raw_heap(space));
        (*this).space = space;
    }
}

impl NormalPage {
    /// Allocates a new page in the detached state.
    pub unsafe fn try_create(page_backend: *mut PageBackend, space: *mut NormalPageSpace) -> *mut Self {
        let memory = PageBackend::try_allocate_normal_page_memory(page_backend) as *mut rt::c_void;
        if memory.is_null() {
            return ptr::null_mut();
        }
        let normal_page = memory as *mut Self;
        Self::construct(
            normal_page,
            RawHeap::heap(BaseSpace::raw_heap(space as *mut BaseSpace)),
            space as *mut BaseSpace,
        );
        BasePage::synchronized_store(normal_page as *mut BasePage);
        StatsCollector::notify_allocated_memory(
            HeapBase::stats_collector(BasePage::heap(normal_page as *const BasePage)),
            PAGE_SIZE as isize,
        );
        // Memory is zero initialized as
        // a) memory retrieved from the OS is zeroed;
        // b) memory retrieved from the page pool was swept and thus is zeroed except
        //    for the first header which will anyways serve as header again.
        //
        // The following is a subset of set_memory_inaccessible() to establish the
        // invariant that memory is in the same state as it would be after sweeping.
        // This allows to return newly allocated pages to go into that LAB and back
        // into the free list.
        Self::payload_start_mut(normal_page).add(size_of::<HeapObjectHeader>());
        Self::payload_size().wrapping_sub(size_of::<HeapObjectHeader>());
        normal_page
    }

    /// Destroys and frees the page. The page must be detached from the
    /// corresponding space (i.e. be swept when called).
    pub unsafe fn destroy_with_page(page: *mut Self) {
        rt::dcheck!(!page.is_null());
        let heap = BasePage::heap(page as *const BasePage);
        // DCHECK_EQ(space.end(), std::find(space.begin(), space.end(), page));
        Self::destroy(page);
        let backend = HeapBase::page_backend_mut(heap);
        StatsCollector::notify_freed_memory(HeapBase::stats_collector(heap), PAGE_SIZE as isize);
        PageBackend::free_normal_page_memory(backend, page as *mut u8);
    }

    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, space: *mut BaseSpace) {
        BasePage::construct(this as *mut BasePage, heap, space, BasePagePageType::Normal);
        (*this).allocated_bytes_at_last_gc = 0;
        ObjectStartBitmap::construct(&raw mut (*this).object_start_bitmap);
        rt::dcheck!(
            LARGE_OBJECT_SIZE_THRESHOLD
                < rt::ptr_diff(Self::payload_end_mut(this), Self::payload_start_mut(this)) as usize
        );
    }

    pub unsafe fn begin_mut(this: *mut Self) -> NormalPageIteratorImpl<*mut HeapObjectHeader> {
        let lab = NormalPageSpace::linear_allocation_buffer_mut(NormalPageSpace::from_mut(BasePage::space(
            this as *const BasePage,
        ))) as *const LinearAllocationBuffer;
        NormalPageIteratorImpl::<*mut HeapObjectHeader>::new(
            Self::payload_start_mut(this) as *mut HeapObjectHeader,
            (*lab).start(),
            (*lab).size(),
        )
    }

    pub unsafe fn begin(this: *const Self) -> NormalPageIteratorImpl<*const HeapObjectHeader> {
        let lab = NormalPageSpace::linear_allocation_buffer_mut(NormalPageSpace::from_mut(BasePage::space(
            this as *const BasePage,
        ))) as *const LinearAllocationBuffer;
        NormalPageIteratorImpl::<*const HeapObjectHeader>::new(
            Self::payload_start(this) as *const HeapObjectHeader,
            (*lab).start(),
            (*lab).size(),
        )
    }

    pub unsafe fn payload_start_mut(this: *mut Self) -> *mut u8 {
        align_address(this.add(1) as *mut u8, ALLOCATION_GRANULARITY)
    }

    pub unsafe fn payload_start(this: *const Self) -> *const u8 { Self::payload_start_mut(this as *mut Self) }

    pub unsafe fn payload_end_mut(this: *mut Self) -> *mut u8 {
        Self::payload_start_mut(this).add(Self::payload_size())
    }

    pub unsafe fn payload_end(this: *const Self) -> *const u8 { Self::payload_end_mut(this as *mut Self) }
}

impl LargePage {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, space: *mut BaseSpace, size: usize) {
        BasePage::construct(this as *mut BasePage, heap, space, BasePagePageType::Large);
        (*this).payload_size = size;
    }

    /// Returns the allocation size required for a payload of size |size|.
    pub unsafe fn allocation_size(payload_size: usize) -> usize { Self::page_header_size().wrapping_add(payload_size) }

    /// Allocates a new page in the detached state.
    pub unsafe fn try_create(page_backend: *mut PageBackend, space: *mut LargePageSpace, size: usize) -> *mut Self {
        // Ensure that the API-provided alignment guarantees does not violate the
        // internally guaranteed alignment of large page allocations.
        rt::dcheck!(LARGE_OBJECT_SIZE_THRESHOLD <= size);
        let allocation_size = Self::allocation_size(size);
        let heap = RawHeap::heap(BaseSpace::raw_heap(space as *mut BaseSpace));
        let memory = PageBackend::try_allocate_large_page_memory(page_backend, allocation_size) as *mut rt::c_void;
        if memory.is_null() {
            return ptr::null_mut();
        }
        let page = memory as *mut Self;
        Self::construct(page, heap, space as *mut BaseSpace, size);
        BasePage::synchronized_store(page as *mut BasePage);
        StatsCollector::notify_allocated_memory(
            HeapBase::stats_collector(BasePage::heap(page as *const BasePage)),
            allocation_size as isize,
        );
        page
    }

    /// Destroys and frees the page. The page must be detached from the
    /// corresponding space (i.e. be swept when called).
    pub unsafe fn destroy_with_page(page: *mut Self) {
        rt::dcheck!(!page.is_null());
        let heap = BasePage::heap(page as *const BasePage);
        let payload_size = Self::payload_size(page);
        Self::destroy(page);
        let backend = HeapBase::page_backend_mut(heap);
        StatsCollector::notify_freed_memory(
            HeapBase::stats_collector(heap),
            Self::allocation_size(payload_size) as isize,
        );
        PageBackend::free_large_page_memory(backend, page as *mut u8);
    }

    pub unsafe fn object_header_mut(this: *mut Self) -> *mut HeapObjectHeader {
        Self::payload_start_mut(this) as *mut HeapObjectHeader
    }

    pub unsafe fn object_header(this: *const Self) -> *const HeapObjectHeader {
        Self::payload_start(this) as *const HeapObjectHeader
    }

    pub unsafe fn payload_start_mut(this: *mut Self) -> *mut u8 { (this as *mut u8).add(Self::page_header_size()) }

    pub unsafe fn payload_start(this: *const Self) -> *const u8 { Self::payload_start_mut(this as *mut Self) }

    pub unsafe fn payload_end_mut(this: *mut Self) -> *mut u8 {
        Self::payload_start_mut(this).add(Self::payload_size(this))
    }

    pub unsafe fn payload_end(this: *const Self) -> *const u8 { Self::payload_end_mut(this as *mut Self) }
}
