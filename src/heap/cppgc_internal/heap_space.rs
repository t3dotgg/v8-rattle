// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-space.cc, src/heap/cppgc-internal/heap-space.h

use crate::lib::algorithm::find_wrap_iter;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{Delete, allocator};
use crate::lib::vector::vector;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::cppgc_internal::free_list::FreeList;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;

/// BaseSpace is responsible for page management.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpace {
    pub vptr: *const rt::Table,
    pub heap: *mut RawHeap,
    pub pages: vector<*mut BasePage, allocator<*mut BasePage>>,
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
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BaseSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> __wrap_iter<*mut *mut BasePage> {
        vector::<*mut BasePage, allocator<*mut BasePage>>::begin_mut(&raw mut (*this).pages)
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter<*const *mut BasePage> {
        vector::<*mut BasePage, allocator<*mut BasePage>>::begin(&raw const (*this).pages)
    }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> __wrap_iter<*mut *mut BasePage> {
        vector::<*mut BasePage, allocator<*mut BasePage>>::end_mut(&raw mut (*this).pages)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> __wrap_iter<*const *mut BasePage> {
        vector::<*mut BasePage, allocator<*mut BasePage>>::end(&raw const (*this).pages)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        vector::<*mut BasePage, allocator<*mut BasePage>>::size(&raw const (*this).pages)
    }

    #[inline]
    pub unsafe fn is_large(this: *const Self) -> bool { matches!((*this).type_, BaseSpacePageType::Large) }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize { (*this).index }

    #[inline]
    pub unsafe fn raw_heap(this: *mut Self) -> *mut RawHeap { (*this).heap }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { (*this).is_compactable }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpaceVtable {
    pub destroy: unsafe fn(*mut BaseSpace),
    pub delete: unsafe fn(*mut BaseSpace),
}

pub static BASE_SPACE_VTABLE: rt::Const<(rt::VTable<BaseSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseSpaceVtable {
        destroy: BaseSpace::destroy,
        delete: |p0| unsafe {
            BaseSpace::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(BaseSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageSpace {
    pub base: BaseSpace,
    pub current_lab: LinearAllocationBuffer,
    pub free_list: FreeList,
}

impl NormalPageSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const NormalPageSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BaseSpace::destroy(this as *mut BaseSpace); }
}

rt::forward!(NormalPageSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinearAllocationBuffer {
    pub start: *mut u8,
    pub limit: *mut u8,
}

impl LinearAllocationBuffer {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, alloc_size: usize) -> *mut u8 {
        let result = (*this).start;
        (*this).start = (*this).start.add(alloc_size);
        result
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, ptr: *mut u8, size: usize) {
        (*this).start = ptr;
        (*this).limit = ptr.add(size);
    }

    #[inline]
    pub unsafe fn start(self) -> *mut u8 { self.start }

    #[inline]
    pub unsafe fn size(self) -> usize { rt::ptr_diff(self.limit, self.start) as usize }

    #[inline]
    pub unsafe fn new() -> Self { Self { start: std::ptr::null_mut::<u8>(), limit: std::ptr::null_mut::<u8>() } }
}

impl NormalPageSpace {
    #[inline]
    pub unsafe fn from_mut(space: *mut BaseSpace) -> *mut Self { space as *mut Self }

    #[inline]
    pub unsafe fn from(space: *const BaseSpace) -> *const Self { Self::from_mut(space as *mut BaseSpace) }

    #[inline]
    pub unsafe fn linear_allocation_buffer_mut(this: *mut Self) -> *mut LinearAllocationBuffer {
        &raw mut (*this).current_lab
    }

    #[inline]
    pub unsafe fn linear_allocation_buffer(this: *const Self) -> *const LinearAllocationBuffer {
        &raw const (*this).current_lab
    }

    #[inline]
    pub unsafe fn free_list_mut(this: *mut Self) -> *mut FreeList { &raw mut (*this).free_list }

    #[inline]
    pub unsafe fn free_list(this: *const Self) -> *const FreeList { &raw const (*this).free_list }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageSpaceVtable {
    pub destroy: unsafe fn(*mut NormalPageSpace),
    pub delete: unsafe fn(*mut NormalPageSpace),
}

pub static NORMAL_PAGE_SPACE_VTABLE: rt::Const<(rt::VTable<NormalPageSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NormalPageSpaceVtable {
        destroy: NormalPageSpace::destroy,
        delete: |p0| unsafe {
            NormalPageSpace::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePageSpace {
    pub base: BaseSpace,
}

impl LargePageSpace {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const LargePageSpaceVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BaseSpace::destroy(this as *mut BaseSpace); }
}

rt::forward!(LargePageSpace as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LargePageSpace {
    #[inline]
    pub unsafe fn from(space: *mut BaseSpace) -> *mut Self { space as *mut Self }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePageSpaceVtable {
    pub destroy: unsafe fn(*mut LargePageSpace),
    pub delete: unsafe fn(*mut LargePageSpace),
}

pub static LARGE_PAGE_SPACE_VTABLE: rt::Const<(rt::VTable<LargePageSpaceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LargePageSpaceVtable {
        destroy: LargePageSpace::destroy,
        delete: |p0| unsafe {
            LargePageSpace::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BaseSpace {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut RawHeap,
        index: usize,
        type_: BaseSpacePageType,
        is_compactable: bool,
    ) {
        (*this).vptr = rt::table!(BASE_SPACE_VTABLE);
        (*this).heap = heap;
        (*this).pages = vector::<*mut BasePage, allocator<*mut BasePage>>::new();
        Mutex::construct(&raw mut (*this).pages_mutex);
        (*this).index = index;
        (*this).type_ = type_;
        (*this).is_compactable = is_compactable;
    }

    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(BASE_SPACE_VTABLE);
        Mutex::destroy(&raw mut (*this).pages_mutex);
        vector::<*mut BasePage, allocator<*mut BasePage>>::destroy(&raw mut (*this).pages);
    }

    /// Page manipulation functions.
    pub unsafe fn add_page(this: *mut Self, page: *mut BasePage) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).pages_mutex));
        vector::<*mut BasePage, allocator<*mut BasePage>>::push_back_copy(&raw mut (*this).pages, page);
    }

    pub unsafe fn remove_page(this: *mut Self, page: *mut BasePage) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).pages_mutex));
        let it = find_wrap_iter::<*const *mut BasePage, *mut BasePage>(
            vector::<*mut BasePage, allocator<*mut BasePage>>::cbegin(&raw const (*this).pages),
            vector::<*mut BasePage, allocator<*mut BasePage>>::cend(&raw const (*this).pages),
            &raw const page,
        );
        vector::<*mut BasePage, allocator<*mut BasePage>>::erase_ptr(&raw mut (*this).pages, it);
    }

    pub unsafe fn remove_all_pages(ret: *mut vector<*mut BasePage, allocator<*mut BasePage>>, this: *mut Self) {
        *ret = vector::<*mut BasePage, allocator<*mut BasePage>>::new_move(&raw mut (*this).pages);
        let _pages = rt::guard(ret);
        vector::<*mut BasePage, allocator<*mut BasePage>>::clear(&raw mut (*this).pages);
        core::mem::forget(_pages);
    }
}

impl NormalPageSpace {
    pub unsafe fn construct(this: *mut Self, heap: *mut RawHeap, index: usize, is_compactable: bool) {
        BaseSpace::construct(this as *mut BaseSpace, heap, index, BaseSpacePageType::Normal, is_compactable);
        (*this).base.vptr = rt::table!(NORMAL_PAGE_SPACE_VTABLE);
        (*this).current_lab = LinearAllocationBuffer::new();
        FreeList::construct(&raw mut (*this).free_list);
    }
}

impl LargePageSpace {
    pub unsafe fn construct(this: *mut Self, heap: *mut RawHeap, index: usize) {
        BaseSpace::construct(this as *mut BaseSpace, heap, index, BaseSpacePageType::Large, false);
        (*this).base.vptr = rt::table!(LARGE_PAGE_SPACE_VTABLE);
    }
}
