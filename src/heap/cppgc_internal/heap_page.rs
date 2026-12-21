// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-page.cc, src/heap/cppgc-internal/heap-page.h

use crate::include::cppgc::internal::base_page_handle::BasePageHandle;
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_SEQ_CST, __atomic_base, atomic, atomic_thread_fence};
use crate::lib::memory::unique_ptr_2;
use crate::src::base::logging::v8_fatal;
use crate::src::base::macros::{round_up, round_up_usize};
use crate::src::heap::base::basic_slot_set::BasicSlotSet;
use crate::src::heap::cppgc_internal::globals::{ALLOCATION_GRANULARITY, AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use crate::src::heap::cppgc_internal::remembered_set::SlotSet;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::heap::cppgc_internal::globals::LARGE_OBJECT_SIZE_THRESHOLD,
    src::heap::cppgc_internal::globals::PAGE_OFFSET_MASK,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePage {
    pub base: BasePageHandle,
    pub space: Ptr<BaseSpace>,
    pub type_: BasePagePageType,
    pub contains_young_objects: bool,
    pub slot_set: unique_ptr_2<SlotSet, SlotSetDeleter>,
    pub discarded_memory: usize,
    pub marked_bytes: atomic<usize, __atomic_base<usize>>,
}

rt::derives!(BasePage, base: BasePageHandle);

impl BasePage {
    #[inline]
    pub unsafe fn destroy(&self) { self.slot_set.destroy(); }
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
    pub unsafe fn space(&self) -> Ptr<BaseSpace> { self.space }

    #[inline]
    pub unsafe fn is_large(&self) -> bool { matches!(self.type_, BasePagePageType::Large) }

    #[inline]
    pub unsafe fn synchronized_store(&self) { atomic_thread_fence(MEMORY_ORDER_SEQ_CST); }

    #[inline]
    pub unsafe fn increment_discarded_memory(&self, value: usize) {
        rt::dcheck!(self.discarded_memory.wrapping_add(value) >= self.discarded_memory);
        self.m().discarded_memory = self.discarded_memory.wrapping_add(value);
    }

    #[inline]
    pub unsafe fn reset_discarded_memory(&self) { self.m().discarded_memory = 0; }

    #[inline]
    pub unsafe fn discarded_memory(&self) -> usize { self.discarded_memory }

    #[inline]
    pub unsafe fn increment_marked_bytes(&self, value: usize) {
        self.marked_bytes.fetch_add(value, MEMORY_ORDER_RELAXED);
        // DCHECK_GE(old_marked_bytes + value, old_marked_bytes);
    }

    #[inline]
    pub unsafe fn decrement_marked_bytes(&self, value: usize) {
        self.marked_bytes.fetch_sub(value, MEMORY_ORDER_RELAXED);
        // DCHECK_LE(old_marked_bytes - value, old_marked_bytes);
    }

    #[inline]
    pub unsafe fn reset_marked_bytes(&self, new_value: usize) {
        self.marked_bytes.store(new_value, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn marked_bytes(&self) -> usize { self.marked_bytes.load(MEMORY_ORDER_RELAXED) }

    #[inline]
    pub unsafe fn contains_young_objects(&self) -> bool { self.contains_young_objects }

    #[inline]
    pub unsafe fn set_as_containing_young_objects(&self, value: bool) { self.m().contains_young_objects = value; }

    #[inline(always)]
    pub unsafe fn slot_set(&self) -> Ptr<SlotSet> { self.slot_set.get_2() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage {
    pub base: BasePage,
    pub allocated_bytes_at_last_gc: usize,
    pub object_start_bitmap: ObjectStartBitmap,
}

rt::derives!(NormalPage, base: BasePage);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageIteratorImpl {
    pub p: Ptr<HeapObjectHeader>,
    pub lab_start: Ptr<u8>,
    pub lab_size: usize,
}

impl NormalPageIteratorImpl {
    #[inline]
    pub unsafe fn new(p: Ptr<HeapObjectHeader>, lab_start: Ptr<u8>, lab_size: usize) -> Self {
        let mut this = Self { p, lab_start, lab_size };
        // DCHECK(p);
        // DCHECK_EQ(0, (lab_size & (sizeof(T) - 1)));
        if this.p.cast() == this.lab_start {
            this.p = this.p.add(this.lab_size / size_of::<HeapObjectHeader>());
        }
        this
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<HeapObjectHeader> { self.p }

    #[inline]
    pub unsafe fn eq(&self, other: Self) -> bool { self.p == other.p }

    #[inline]
    pub unsafe fn ne(&self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        let size = self.p.allocated_size::<{ AccessMode::NonAtomic as u8 }>();
        // DCHECK_EQ(0, (size & (sizeof(T) - 1)));
        self.m().p = self.p.add(size / size_of::<HeapObjectHeader>());
        if self.p.cast() == self.lab_start {
            self.m().p = self.p.add(self.lab_size / size_of::<HeapObjectHeader>());
        }
        self.p()
    }
}

impl NormalPage {
    #[inline]
    // DCHECK(!page->is_large());
    pub unsafe fn from_mut(page: Ptr<BasePage>) -> Ptr<Self> { page.cast() }

    #[inline]
    pub unsafe fn from(page: Ptr<BasePage>) -> Ptr<Self> { Self::from_mut(page) }

    #[inline]
    pub unsafe fn end_mut(&self) -> NormalPageIteratorImpl {
        NormalPageIteratorImpl::new(self.payload_end_mut().cast(), Ptr::null(), 0)
    }

    #[inline]
    pub unsafe fn end(&self) -> NormalPageIteratorImpl {
        NormalPageIteratorImpl::new(self.payload_end().cast(), Ptr::null(), 0)
    }

    #[inline]
    pub unsafe fn payload_contains(&self, address: Ptr<u8>) -> bool {
        self.payload_start() <= address && address < self.payload_end()
    }

    #[inline]
    pub unsafe fn allocated_bytes_at_last_gc(&self) -> usize { self.allocated_bytes_at_last_gc }

    #[inline]
    pub unsafe fn set_allocated_bytes_at_last_gc(&self, bytes: usize) { self.m().allocated_bytes_at_last_gc = bytes; }

    #[inline]
    pub unsafe fn object_start_bitmap(&self) -> Ptr<ObjectStartBitmap> { self.object_start_bitmap.p() }

    #[inline]
    pub unsafe fn destroy(&self) { BasePage::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePage {
    pub base: BasePage,
    pub payload_size: usize,
}

rt::derives!(LargePage, base: BasePage);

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
    pub unsafe fn from_mut(page: Ptr<BasePage>) -> Ptr<Self> { page.cast() }

    #[inline]
    pub unsafe fn from(page: Ptr<BasePage>) -> Ptr<Self> { Self::from_mut(page) }

    #[inline]
    pub unsafe fn payload_size(&self) -> usize { self.payload_size }

    #[inline]
    // DCHECK_GT(payload_size, sizeof(HeapObjectHeader));
    pub unsafe fn object_size(&self) -> usize { self.payload_size.wrapping_sub(size_of::<HeapObjectHeader>()) }

    #[inline]
    pub unsafe fn allocated_bytes_at_last_gc(&self) -> usize { self.object_size() }

    #[inline]
    pub unsafe fn payload_contains(&self, address: Ptr<u8>) -> bool {
        self.payload_start() <= address && address < self.payload_end()
    }

    #[inline]
    pub unsafe fn destroy(&self) { BasePage::destroy(self); }
}

impl BasePage {
    #[inline]
    pub unsafe fn from_payload_mut(payload: Ptr<rt::c_void>) -> Ptr<Self> {
        BasePageHandle::from_payload_mut(payload).cast()
    }

    #[inline]
    pub unsafe fn from_payload(payload: Ptr<rt::c_void>) -> Ptr<Self> { BasePageHandle::from_payload(payload).cast() }

    /// |address| must refer to real object.
    /// These methods must run on the main thread as they may fix up object start
    /// bits.
    pub unsafe fn object_header_from_inner_address_mut<const MODE: u8>(
        &self,
        address: Ptr<rt::c_void>,
    ) -> Ptr<HeapObjectHeader> {
        self.object_header_from_inner_address::<MODE>(address)
    }

    pub unsafe fn object_header_from_inner_address<const MODE: u8>(
        &self,
        address: Ptr<rt::c_void>,
    ) -> Ptr<HeapObjectHeader> {
        // This method might be called for |address| found via a Trace method of
        // another object. If |address| is on a newly allocated page , there will
        // be no sync between the page allocation and a concurrent marking thread,
        // resulting in a race with page initialization (specifically with writing
        // the page |type_| field). This can occur when tracing a Member holding a
        // reference to a mixin type
        if self.is_large() {
            return LargePage::from(self.p()).object_header();
        }
        // We may find other headers (before this object) because not all object start
        // bits are initially set. The fixup then makes sure that we indeed find the
        // right one.
        let bitmap = NormalPage::from(self.p()).object_start_bitmap();
        let mut header = bitmap.find_header::<MODE>(address.cast());
        let mut object_end: Ptr<u8> = if header.is_null() || header.cast::<rt::c_void>() < self.payload_start().cast() {
            self.payload_start()
        } else {
            header.cast::<u8>().add(header.allocated_size::<{ AccessMode::Atomic as u8 }>())
        };
        self.payload_end();
        let lab = NormalPageSpace::from_mut(self.space()).linear_allocation_buffer_mut();
        let lab_start: Ptr<u8> = if lab.size() != 0 { lab.start() } else { Ptr::null() };
        let lab_size = lab.size();
        while object_end.cast() <= address {
            // Assuming no past-the-end pointers, object_end may not refer to the
            // payload end.
            // DCHECK_NE(object_end, page_end);
            if !lab_start.is_null() && object_end == lab_start {
                // Jump over current lab.
                object_end = lab_start.add(lab_size);
                continue;
            }
            bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(object_end);
            header = object_end.cast();
            object_end = object_end.add(header.allocated_size::<{ AccessMode::Atomic as u8 }>());
        }
        // DCHECK_LT(address, object_end);
        // Make sure that the pointer is within the object bounds.
        let _cmp = address < header.cast::<u8>().add(header.allocated_size::<{ AccessMode::Atomic as u8 }>()).cast();
        rt::check!(
            _cmp,
            v8_fatal,
            c"address < reinterpret_cast<ConstAddress>(header) + header->AllocatedSize<AccessMode::kAtomic>()"
        );
        // DCHECK_NE(FREE_LIST_GC_INFO_INDEX, header->get_gc_info_index<mode>());
        header
    }

    pub unsafe fn object_header_from_inner_address_concurrent(
        &self,
        address: Ptr<rt::c_void>,
    ) -> Ptr<HeapObjectHeader> {
        if self.is_large() {
            return LargePage::from(self.p()).object_header();
        }
        let bitmap = NormalPage::from(self.p()).object_start_bitmap();
        let header = bitmap.find_header::<{ AccessMode::Atomic as u8 }>(address.cast());
        // Make sure that the pointer is within the object bounds.
        let _cmp = address < header.cast::<u8>().add(header.allocated_size::<{ AccessMode::Atomic as u8 }>()).cast();
        rt::check!(
            _cmp,
            v8_fatal,
            c"address < reinterpret_cast<ConstAddress>(header) + header->AllocatedSize<AccessMode::kAtomic>()"
        );
        // DCHECK_NE(FREE_LIST_GC_INFO_INDEX, header->get_gc_info_index<mode>());
        header
    }

    #[inline(always)]
    pub unsafe fn get_or_allocate_slot_set(&self) -> Ptr<SlotSet> {
        if !self.slot_set.to_bool() {
            self.allocate_slot_set();
        }
        self.slot_set.deref_slot_set()
    }
}

impl NormalPage {
    #[inline]
    pub unsafe fn payload_size() -> usize {
        PAGE_SIZE.wrapping_sub(round_up_usize(size_of::<Self>(), ALLOCATION_GRANULARITY as isize))
    }
}

pub unsafe fn align_address(address: Ptr<u8>, alignment: usize) -> Ptr<u8> {
    Ptr::new(round_up_usize(address.raw() as usize, alignment as isize) as *mut u8)
}

impl BasePage {
    pub unsafe fn heap(&self) -> Ptr<HeapBase> {
        self.heap_handle.cast::<u8>().sub(offset_of!(HeapBase, base_heap_handle)).cast()
    }

    pub unsafe fn from_inner_address_mut(heap: Ptr<HeapBase>, address: Ptr<rt::c_void>) -> Ptr<Self> {
        Self::from_inner_address(heap, address)
    }

    pub unsafe fn from_inner_address(heap: Ptr<HeapBase>, address: Ptr<rt::c_void>) -> Ptr<Self> {
        heap.page_backend().lookup(address.cast()).cast()
    }

    pub unsafe fn destroy_with_page(page: Ptr<Self>) {
        if page.discarded_memory() != 0 {
            page.space().raw_heap().heap().stats_collector().decrement_discarded_memory(page.discarded_memory());
        }
        if page.is_large() {
            LargePage::destroy_with_page(LargePage::from_mut(page));
        } else {
            NormalPage::destroy_with_page(NormalPage::from_mut(page));
        }
    }

    pub unsafe fn payload_start_mut(&self) -> Ptr<u8> {
        if self.is_large() {
            LargePage::from_mut(self.p()).payload_start_mut()
        } else {
            NormalPage::from_mut(self.p()).payload_start_mut()
        }
    }

    pub unsafe fn payload_start(&self) -> Ptr<u8> { self.payload_start_mut() }

    pub unsafe fn payload_end_mut(&self) -> Ptr<u8> {
        if self.is_large() {
            LargePage::from_mut(self.p()).payload_end_mut()
        } else {
            NormalPage::from_mut(self.p()).payload_end_mut()
        }
    }

    pub unsafe fn payload_end(&self) -> Ptr<u8> { self.payload_end_mut() }

    /// Size of the payload with the page header.
    pub unsafe fn allocated_size(&self) -> usize {
        if self.is_large() {
            LargePage::page_header_size().wrapping_add(LargePage::from(self.p()).payload_size())
        } else {
            NormalPage::payload_size()
                .wrapping_add(round_up_usize(size_of::<NormalPage>(), ALLOCATION_GRANULARITY as isize))
        }
    }

    /// Returns the size of live objects on the page at the last GC.
    /// The counter is update after sweeping.
    pub unsafe fn allocated_bytes_at_last_gc(&self) -> usize {
        if self.is_large() {
            LargePage::from(self.p()).allocated_bytes_at_last_gc()
        } else {
            NormalPage::from(self.p()).allocated_bytes_at_last_gc()
        }
    }

    /// |address| is guaranteed to point into the page but not payload. Returns
    /// nullptr when pointing into free list entries and the valid header
    /// otherwise. The function is not thread-safe and cannot be called when
    /// e.g. sweeping is in progress.
    pub unsafe fn try_object_header_from_inner_address_mut(&self, address: Ptr<rt::c_void>) -> Ptr<HeapObjectHeader> {
        self.try_object_header_from_inner_address(address)
    }

    pub unsafe fn try_object_header_from_inner_address(&self, address: Ptr<rt::c_void>) -> Ptr<HeapObjectHeader> {
        if self.is_large() {
            if !LargePage::from(self.p()).payload_contains(address.cast()) {
                return Ptr::null();
            }
            LargePage::from(self.p()).object_header()
        } else {
            let normal_page = NormalPage::from(self.p());
            if !normal_page.payload_contains(address.cast()) {
                return Ptr::null();
            }
            // Check that the space has no linear allocation buffer.
            rt::dcheck!(
                NormalPageSpace::from_mut(Self::space(&*normal_page)).linear_allocation_buffer_mut().size() == 0
            );
            let bitmap = NormalPage::from(self.p()).object_start_bitmap();
            let mut header = bitmap.find_header::<{ AccessMode::NonAtomic as u8 }>(address.cast());
            // We may find other headers (before this object) because not all object
            // start bits are initially set. The fixup then makes sure that we indeed
            // find the right one.
            let mut object_end: Ptr<u8> =
                if header.is_null() || header.cast::<rt::c_void>() < self.payload_start().cast() {
                    self.payload_start()
                } else {
                    header.cast::<u8>().add(header.allocated_size::<{ AccessMode::Atomic as u8 }>())
                };
            self.payload_end();
            while object_end.cast() <= address {
                // DCHECK_NE(object_end, page_end);
                bitmap.set_bit::<{ AccessMode::Atomic as u8 }>(object_end);
                header = object_end.cast();
                object_end = object_end.add(header.allocated_size::<{ AccessMode::Atomic as u8 }>());
            }
            if header.is_null() {
                return Ptr::null();
            }
            // Boundary check.
            if address >= header.cast::<u8>().add(header.allocated_size::<{ AccessMode::Atomic as u8 }>()).cast() {
                // Found an object below the current address.
                return Ptr::null();
            }
            if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
                return Ptr::null();
            }
            // DCHECK_NE(FREE_LIST_GC_INFO_INDEX, header->get_gc_info_index());
            header
        }
    }

    pub unsafe fn allocate_slot_set(&self) {
        // DCHECK_NULL(slot_set);
        self.slot_set.assign_move(Ptr::to(
            &mut rt::scoped(<unique_ptr_2<SlotSet, SlotSetDeleter>>::with_ptr_move(
                BasicSlotSet::<4>::allocate(BasicSlotSet::<4>::buckets_for_size(self.allocated_size())).cast(),
                SlotSetDeleter { page_size: self.allocated_size() },
            ))
            .0,
        ));
    }
}

impl SlotSetDeleter {
    pub unsafe fn call(&self, slot_set: Ptr<SlotSet>) {
        rt::dcheck!(!slot_set.is_null());
        BasicSlotSet::<4>::delete(slot_set.cast());
    }
}

impl BasePage {
    pub unsafe fn reset_slot_set(&self) { self.slot_set.reset_slot_set(Ptr::null()); }

    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, space: Ptr<BaseSpace>, type_: BasePagePageType) {
        *self.p().cast::<BasePageHandle>().m() = BasePageHandle::new(heap.base_heap_handle.p());
        self.m().space = space;
        self.m().type_ = type_;
        self.m().contains_young_objects = false;
        self.m().slot_set =
            <unique_ptr_2<SlotSet, SlotSetDeleter>>::with_ptr_move(Ptr::null(), SlotSetDeleter { page_size: 0 });
        self.m().discarded_memory = 0;
        self.m().marked_bytes = atomic::<usize, __atomic_base<usize>>::from_value(0);
        rt::dcheck!(0 == (self.p().raw() as usize & PAGE_OFFSET_MASK));
        rt::dcheck!(heap.raw_heap_mut() == self.space.raw_heap());
    }

    pub unsafe fn change_owner(&self, space: Ptr<BaseSpace>) {
        rt::dcheck!(self.space.raw_heap() == space.raw_heap());
        self.m().space = space;
    }
}

impl NormalPage {
    /// Allocates a new page in the detached state.
    pub unsafe fn try_create(page_backend: Ptr<PageBackend>, space: Ptr<NormalPageSpace>) -> Ptr<Self> {
        let memory = page_backend.try_allocate_normal_page_memory().cast::<rt::c_void>();
        if memory.is_null() {
            return Ptr::null();
        }
        let normal_page = memory.cast::<Self>();
        normal_page.construct(space.raw_heap().heap(), space.cast());
        normal_page.synchronized_store();
        normal_page.heap().stats_collector().notify_allocated_memory(PAGE_SIZE as isize);
        // Memory is zero initialized as
        // a) memory retrieved from the OS is zeroed;
        // b) memory retrieved from the page pool was swept and thus is zeroed except
        //    for the first header which will anyways serve as header again.
        //
        // The following is a subset of set_memory_inaccessible() to establish the
        // invariant that memory is in the same state as it would be after sweeping.
        // This allows to return newly allocated pages to go into that LAB and back
        // into the free list.
        normal_page.payload_start_mut().add(size_of::<HeapObjectHeader>());
        Self::payload_size().wrapping_sub(size_of::<HeapObjectHeader>());
        normal_page
    }

    /// Destroys and frees the page. The page must be detached from the
    /// corresponding space (i.e. be swept when called).
    pub unsafe fn destroy_with_page(page: Ptr<Self>) {
        rt::dcheck!(!page.is_null());
        let heap = page.heap();
        // DCHECK_EQ(space.end(), std::find(space.begin(), space.end(), page));
        page.destroy();
        let backend = heap.page_backend_mut();
        heap.stats_collector().notify_freed_memory(PAGE_SIZE as isize);
        backend.free_normal_page_memory(page.cast());
    }

    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, space: Ptr<BaseSpace>) {
        BasePage::construct(self, heap, space, BasePagePageType::Normal);
        self.m().allocated_bytes_at_last_gc = 0;
        self.object_start_bitmap.construct();
        rt::dcheck!(
            LARGE_OBJECT_SIZE_THRESHOLD < rt::ptr_diff(self.payload_end_mut(), self.payload_start_mut()) as usize
        );
    }

    pub unsafe fn begin_mut(&self) -> NormalPageIteratorImpl {
        let lab = NormalPageSpace::from_mut(self.space()).linear_allocation_buffer_mut();
        NormalPageIteratorImpl::new(self.payload_start_mut().cast(), lab.start(), lab.size())
    }

    pub unsafe fn begin(&self) -> NormalPageIteratorImpl {
        let lab = NormalPageSpace::from_mut(self.space()).linear_allocation_buffer_mut();
        NormalPageIteratorImpl::new(self.payload_start().cast(), lab.start(), lab.size())
    }

    pub unsafe fn payload_start_mut(&self) -> Ptr<u8> { align_address(self.p().add(1).cast(), ALLOCATION_GRANULARITY) }

    pub unsafe fn payload_start(&self) -> Ptr<u8> { self.payload_start_mut() }

    pub unsafe fn payload_end_mut(&self) -> Ptr<u8> { self.payload_start_mut().add(Self::payload_size()) }

    pub unsafe fn payload_end(&self) -> Ptr<u8> { self.payload_end_mut() }
}

impl LargePage {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, space: Ptr<BaseSpace>, size: usize) {
        BasePage::construct(self, heap, space, BasePagePageType::Large);
        self.m().payload_size = size;
    }

    /// Returns the allocation size required for a payload of size |size|.
    pub unsafe fn allocation_size(payload_size: usize) -> usize { Self::page_header_size().wrapping_add(payload_size) }

    /// Allocates a new page in the detached state.
    pub unsafe fn try_create(page_backend: Ptr<PageBackend>, space: Ptr<LargePageSpace>, size: usize) -> Ptr<Self> {
        // Ensure that the API-provided alignment guarantees does not violate the
        // internally guaranteed alignment of large page allocations.
        rt::dcheck!(LARGE_OBJECT_SIZE_THRESHOLD <= size);
        let allocation_size = Self::allocation_size(size);
        let heap = space.raw_heap().heap();
        let memory = page_backend.try_allocate_large_page_memory(allocation_size).cast::<rt::c_void>();
        if memory.is_null() {
            return Ptr::null();
        }
        let page = memory.cast::<Self>();
        page.construct(heap, space.cast(), size);
        page.synchronized_store();
        page.heap().stats_collector().notify_allocated_memory(allocation_size as isize);
        page
    }

    /// Destroys and frees the page. The page must be detached from the
    /// corresponding space (i.e. be swept when called).
    pub unsafe fn destroy_with_page(page: Ptr<Self>) {
        rt::dcheck!(!page.is_null());
        let heap = page.heap();
        let payload_size = page.payload_size();
        page.destroy();
        let backend = heap.page_backend_mut();
        heap.stats_collector().notify_freed_memory(Self::allocation_size(payload_size) as isize);
        backend.free_large_page_memory(page.cast());
    }

    pub unsafe fn object_header_mut(&self) -> Ptr<HeapObjectHeader> { self.payload_start_mut().cast() }

    pub unsafe fn object_header(&self) -> Ptr<HeapObjectHeader> { self.payload_start().cast() }

    pub unsafe fn payload_start_mut(&self) -> Ptr<u8> { self.p().cast::<u8>().add(Self::page_header_size()) }

    pub unsafe fn payload_start(&self) -> Ptr<u8> { self.payload_start_mut() }

    pub unsafe fn payload_end_mut(&self) -> Ptr<u8> { self.payload_start_mut().add(self.payload_size()) }

    pub unsafe fn payload_end(&self) -> Ptr<u8> { self.payload_end_mut() }
}
