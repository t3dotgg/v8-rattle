// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-space.cc, src/heap/cppgc-internal/heap-space.h

use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::__algorithm::find::find_cf8d;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_BasePage_ptr_ptr, __wrap_iter_const_BasePage_ptr_ptr};
use crate::src::copies::lib::__vector::vector::vector_BasePage_ptr;
use crate::src::heap::cppgc_internal::free_list::FreeList;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;

impl BaseSpace {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut RawHeap,
        index: usize,
        type_: BaseSpace_PageType,
        is_compactable: bool,
    ) {
        (*this).vptr = &raw const BaseSpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).pages_ = vector_BasePage_ptr::new();
        Mutex::ctor(&raw mut (*this).pages_mutex_);
        (*this).index_ = index;
        (*this).type_ = type_;
        (*this).is_compactable_ = is_compactable;
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const BaseSpace_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).pages_mutex_);
        vector_BasePage_ptr::dtor(&raw mut (*this).pages_);
    }

    pub unsafe fn AddPage(this: *mut Self, page: *mut BasePage) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).pages_mutex_));
        vector_BasePage_ptr::__Cr_push_back_BasePage_ptr_ref_b64c4(&raw mut (*this).pages_, &raw const page);
    }

    pub unsafe fn RemovePage(this: *mut Self, page: *mut BasePage) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).pages_mutex_));
        let it = find_cf8d(
            vector_BasePage_ptr::cbegin(&raw const (*this).pages_),
            vector_BasePage_ptr::cend(&raw const (*this).pages_),
            &raw const page,
        );
        vector_BasePage_ptr::erase(&raw mut (*this).pages_, it);
    }

    pub unsafe fn RemoveAllPages(ret: *mut vector_BasePage_ptr, this: *mut Self) {
        *ret = vector_BasePage_ptr::new_vector_BasePage_ptr_ref(&raw mut (*this).pages_);
        let _pages = rt::guard(ret);
        vector_BasePage_ptr::clear(&raw mut (*this).pages_);
        _pages.forget();
    }
}

impl NormalPageSpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut RawHeap, index: usize, is_compactable: bool) {
        BaseSpace::ctor(this as *mut BaseSpace, heap, index, base_space_page_type::kNormal, is_compactable);
        (*this).base.vptr = &raw const NormalPageSpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).current_lab_ = NormalPageSpace_LinearAllocationBuffer::new();
        FreeList::ctor(&raw mut (*this).free_list_);
    }
}

impl LargePageSpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut RawHeap, index: usize) {
        BaseSpace::ctor(this as *mut BaseSpace, heap, index, base_space_page_type::kLarge, false);
        (*this).base.vptr = &raw const LargePageSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

// BaseSpace is responsible for page management.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpace_vtable {
    pub destroy: unsafe fn(*mut BaseSpace),
    pub delete: unsafe fn(*mut BaseSpace),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseSpace {
    pub vptr: *const rt::Table,
    pub heap_: *mut RawHeap,
    pub pages_: vector_BasePage_ptr,
    pub pages_mutex_: Mutex,
    pub index_: usize,
    pub type_: BaseSpace_PageType,
    pub is_compactable_: bool,
}

pub static BaseSpace_VTABLE: rt::Const<(rt::VTable<BaseSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BaseSpace_vtable {
        destroy: BaseSpace::dtor,
        delete: |p0| unsafe {
            BaseSpace::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl BaseSpace {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_BasePage_ptr_ptr {
        vector_BasePage_ptr::begin(&raw mut (*this).pages_)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_BasePage_ptr_ptr {
        vector_BasePage_ptr::begin_const(&raw const (*this).pages_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_BasePage_ptr_ptr {
        vector_BasePage_ptr::end(&raw mut (*this).pages_)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_BasePage_ptr_ptr {
        vector_BasePage_ptr::end_const(&raw const (*this).pages_)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { vector_BasePage_ptr::size(&raw const (*this).pages_) }

    #[inline]
    pub unsafe fn is_large(this: *const Self) -> bool { (*this).type_ == base_space_page_type::kLarge }

    #[inline]
    pub unsafe fn index(this: *const Self) -> usize { (*this).index_ }

    #[inline]
    pub unsafe fn raw_heap(this: *mut Self) -> *mut RawHeap { (*this).heap_ }

    #[inline]
    pub unsafe fn is_compactable(this: *const Self) -> bool { (*this).is_compactable_ }
}

pub type BaseSpace_PageType = i32;
pub mod base_space_page_type {
    pub const kNormal: i32 = 0;
    pub const kLarge: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageSpace {
    pub base: BaseSpace,
    pub current_lab_: NormalPageSpace_LinearAllocationBuffer,
    pub free_list_: FreeList,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageSpace_vtable {
    pub destroy: unsafe fn(*mut NormalPageSpace),
    pub delete: unsafe fn(*mut NormalPageSpace),
}

pub static NormalPageSpace_VTABLE: rt::Const<(rt::VTable<NormalPageSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NormalPageSpace_vtable {
        destroy: NormalPageSpace::dtor,
        delete: |p0| unsafe {
            NormalPageSpace::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl NormalPageSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BaseSpace::dtor(this as *mut BaseSpace); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPageSpace_LinearAllocationBuffer {
    pub start_: *mut u8,
    pub limit_: *mut u8,
}

impl NormalPageSpace_LinearAllocationBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { start_: std::ptr::null_mut::<u8>(), limit_: std::ptr::null_mut::<u8>() } }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, alloc_size: usize) -> *mut u8 {
        let result = (*this).start_;
        (*this).start_ = (*this).start_.add(alloc_size);
        result
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, ptr: *mut u8, size: usize) {
        (*this).start_ = ptr;
        (*this).limit_ = ptr.add(size);
    }

    #[inline]
    pub unsafe fn start(self) -> *mut u8 { self.start_ }

    #[inline]
    pub unsafe fn size(self) -> usize { rt::ptr_diff(self.limit_, self.start_) as usize }
}

impl NormalPageSpace {
    #[inline]
    pub unsafe fn internal_From_BaseSpace_ref_23387(space: *mut BaseSpace) -> *mut Self { space as *mut Self }

    #[inline]
    pub unsafe fn internal_From_BaseSpace_ref_d7161(space: *const BaseSpace) -> *const Self {
        Self::internal_From_BaseSpace_ref_23387(space as *mut BaseSpace)
    }

    #[inline]
    pub unsafe fn linear_allocation_buffer(this: *mut Self) -> *mut NormalPageSpace_LinearAllocationBuffer {
        &raw mut (*this).current_lab_
    }

    #[inline]
    pub unsafe fn linear_allocation_buffer_const(this: *const Self) -> *const NormalPageSpace_LinearAllocationBuffer {
        &raw const (*this).current_lab_
    }

    #[inline]
    pub unsafe fn free_list(this: *mut Self) -> *mut FreeList { &raw mut (*this).free_list_ }

    #[inline]
    pub unsafe fn free_list_const(this: *const Self) -> *const FreeList { &raw const (*this).free_list_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePageSpace {
    pub base: BaseSpace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePageSpace_vtable {
    pub destroy: unsafe fn(*mut LargePageSpace),
    pub delete: unsafe fn(*mut LargePageSpace),
}

pub static LargePageSpace_VTABLE: rt::Const<(rt::VTable<LargePageSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LargePageSpace_vtable {
        destroy: LargePageSpace::dtor,
        delete: |p0| unsafe {
            LargePageSpace::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl LargePageSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BaseSpace::dtor(this as *mut BaseSpace); }

    #[inline]
    pub unsafe fn From(space: *mut BaseSpace) -> *mut Self { space as *mut Self }
}
