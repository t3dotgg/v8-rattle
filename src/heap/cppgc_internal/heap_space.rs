// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-space.cc, src/heap/cppgc-internal/heap-space.h

use std::ptr;
use crate::lib::algorithm::find_ptr_ptr;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::cppgc_internal::free_list::FreeList;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use rt::{Place as _, Ptr, Text as _};

/// BaseSpace is responsible for page management.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpace {
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<RawHeap>,
    pub pages: vector<Ptr<BasePage>, allocator<Ptr<BasePage>>>,
    pub pages_mutex: Mutex,
    pub index: usize,
    pub type_: BaseSpacePageType,
    pub is_compactable: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BaseSpacePageType {
    Normal,
    Large,
}

impl BaseSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BaseSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __wrap_iter<Ptr<Ptr<BasePage>>> { self.pages.begin_mut() }

    #[inline]
    pub unsafe fn begin(&self) -> __wrap_iter<Ptr<Ptr<BasePage>>> { self.pages.begin() }

    #[inline]
    pub unsafe fn end_mut(&self) -> __wrap_iter<Ptr<Ptr<BasePage>>> { self.pages.end_mut() }

    #[inline]
    pub unsafe fn end(&self) -> __wrap_iter<Ptr<Ptr<BasePage>>> { self.pages.end() }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.pages.size() }

    #[inline]
    pub unsafe fn is_large(&self) -> bool { matches!(self.type_, BaseSpacePageType::Large) }

    #[inline]
    pub unsafe fn index(&self) -> usize { self.index }

    #[inline]
    pub unsafe fn raw_heap(&self) -> Ptr<RawHeap> { self.heap }

    #[inline]
    pub unsafe fn is_compactable(&self) -> bool { self.is_compactable }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpaceVtable {
    pub destroy: unsafe fn(*mut BaseSpace),
    pub delete: unsafe fn(*mut BaseSpace),
}

pub static BASE_SPACE_VTABLE: rt::Const<(rt::VTable<BaseSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BaseSpaceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageSpace {
    pub base: BaseSpace,
    pub current_lab: LinearAllocationBuffer,
    pub free_list: FreeList,
}

rt::derives!(NormalPageSpace, base: BaseSpace);

impl NormalPageSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<NormalPageSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BaseSpace::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearAllocationBuffer {
    pub start: Ptr<u8>,
    pub limit: Ptr<u8>,
}

impl LinearAllocationBuffer {
    #[inline]
    pub unsafe fn allocate(&self, alloc_size: usize) -> Ptr<u8> {
        rt::dcheck!(self.size() >= alloc_size);
        let result = self.start;
        self.m().start = self.start.add(alloc_size);
        result
    }

    #[inline]
    pub unsafe fn set(&self, ptr: Ptr<u8>, size: usize) {
        self.m().start = ptr;
        self.m().limit = ptr.add(size);
    }

    #[inline]
    pub unsafe fn start(self) -> Ptr<u8> { self.start }

    #[inline]
    pub unsafe fn size(self) -> usize { rt::ptr_diff(self.limit, self.start) as usize }

    #[inline]
    pub unsafe fn new() -> Self { Self { start: Ptr::null(), limit: Ptr::null() } }
}

impl NormalPageSpace {
    #[inline]
    // DCHECK(!space.is_large());
    pub unsafe fn from_mut(space: Ptr<BaseSpace>) -> Ptr<Self> { space.cast() }

    #[inline]
    pub unsafe fn from(space: Ptr<BaseSpace>) -> Ptr<Self> { Self::from_mut(space) }

    #[inline]
    pub unsafe fn linear_allocation_buffer_mut(&self) -> Ptr<LinearAllocationBuffer> { self.current_lab.p() }

    #[inline]
    pub unsafe fn linear_allocation_buffer(&self) -> Ptr<LinearAllocationBuffer> { self.current_lab.p() }

    #[inline]
    pub unsafe fn free_list_mut(&self) -> Ptr<FreeList> { self.free_list.p() }

    #[inline]
    pub unsafe fn free_list(&self) -> Ptr<FreeList> { self.free_list.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageSpaceVtable {
    pub destroy: unsafe fn(*mut NormalPageSpace),
    pub delete: unsafe fn(*mut NormalPageSpace),
}

pub static NORMAL_PAGE_SPACE_VTABLE: rt::Const<(rt::VTable<NormalPageSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NormalPageSpaceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePageSpace {
    pub base: BaseSpace,
}

rt::derives!(LargePageSpace, base: BaseSpace);

impl LargePageSpace {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<LargePageSpaceVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BaseSpace::destroy(self); }

    #[inline]
    // DCHECK(space.is_large());
    pub unsafe fn from(space: Ptr<BaseSpace>) -> Ptr<Self> { space.cast() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePageSpaceVtable {
    pub destroy: unsafe fn(*mut LargePageSpace),
    pub delete: unsafe fn(*mut LargePageSpace),
}

pub static LARGE_PAGE_SPACE_VTABLE: rt::Const<(rt::VTable<LargePageSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LargePageSpaceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl BaseSpace {
    pub unsafe fn construct(&self, heap: Ptr<RawHeap>, index: usize, type_: BaseSpacePageType, is_compactable: bool) {
        self.m().vptr = Ptr::new(rt::table!(BASE_SPACE_VTABLE));
        self.m().heap = heap;
        self.m().pages = vector::<Ptr<BasePage>, allocator<Ptr<BasePage>>>::new();
        self.pages_mutex.construct();
        self.m().index = index;
        self.m().type_ = type_;
        self.m().is_compactable = is_compactable;
    }

    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(BASE_SPACE_VTABLE));
        self.pages_mutex.destroy();
        self.pages.destroy();
    }

    /// Page manipulation functions.
    pub unsafe fn add_page(&self, page: Ptr<BasePage>) {
        let _lock = rt::scoped(MutexGuard::new(self.pages_mutex.p()));
        // DCHECK_EQ(pages.cend(), std::find(pages.cbegin(), pages.cend(), page));
        self.pages.push_back_copy(page);
    }

    pub unsafe fn remove_page(&self, page: Ptr<BasePage>) {
        let _lock = rt::scoped(MutexGuard::new(self.pages_mutex.p()));
        let it = find_ptr_ptr::<_, *mut BasePage>(self.pages.cbegin(), self.pages.cend(), page.p());
        // DCHECK_NE(pages.cend(), it);
        self.pages.erase_ptr(it);
    }

    pub unsafe fn remove_all_pages(&self, ret: Ptr<vector<Ptr<BasePage>, allocator<Ptr<BasePage>>>>) {
        *ret.m() = vector::new_move(self.pages.p());
        let _pages = rt::guard(ret);
        self.pages.clear();
        core::mem::forget(_pages);
    }
}

impl NormalPageSpace {
    pub unsafe fn construct(&self, heap: Ptr<RawHeap>, index: usize, is_compactable: bool) {
        BaseSpace::construct(self, heap, index, BaseSpacePageType::Normal, is_compactable);
        self.m().vptr = Ptr::new(rt::table!(NORMAL_PAGE_SPACE_VTABLE));
        self.m().current_lab = LinearAllocationBuffer::new();
        self.free_list.construct();
    }
}

impl LargePageSpace {
    pub unsafe fn construct(&self, heap: Ptr<RawHeap>, index: usize) {
        BaseSpace::construct(self, heap, index, BaseSpacePageType::Large, false);
        self.m().vptr = Ptr::new(rt::table!(LARGE_PAGE_SPACE_VTABLE));
    }
}
