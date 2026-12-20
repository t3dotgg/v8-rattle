// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/shared_ptr.h

use crate::imports::{__Cr_dtor_ae4bc, __get_deleter};
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::shared_ptr_Platform;
use crate::lib::typeinfo::type_info;
use crate::src::copies::lib::__utility::swap::swap___shared_weak_count_ptr;
use crate::test_::shared::copies::lib::__memory::allocation_guard::__allocation_guard_f11e;
use crate::test_::shared::copies::lib::__memory::allocator::{allocator_9b4c, allocator_TestPlatform};
use crate::test_::shared::copies::lib::__memory::allocator_traits::{
    allocator_traits_6395, allocator_traits_allocator_TestPlatform,
};
use crate::test_::shared::copies::lib::__memory::pointer_traits::{__to_address_fee9, pointer_traits_ae17};
use crate::test_::shared::copies::lib::__utility::swap::swap_TestPlatform_ptr;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestPlatform_38ed {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_TestPlatform_38ed_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestPlatform_38ed),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestPlatform_38ed),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestPlatform_38ed),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_TestPlatform_38ed, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_TestPlatform_38ed),
}

unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_0(p0: *mut __shared_ptr_emplace_TestPlatform_38ed) {
    __shared_ptr_emplace_TestPlatform_38ed::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_1(p0: *mut __shared_ptr_emplace_TestPlatform_38ed) {
    __shared_ptr_emplace_TestPlatform_38ed::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_2(p0: *mut __shared_ptr_emplace_TestPlatform_38ed) {
    __shared_ptr_emplace_TestPlatform_38ed::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_3(
    p0: *const __shared_ptr_emplace_TestPlatform_38ed,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_4(p0: *mut __shared_ptr_emplace_TestPlatform_38ed) {
    __shared_ptr_emplace_TestPlatform_38ed::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_TestPlatform_38ed_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_TestPlatform_38ed_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_TestPlatform_38ed_vtable {
        destroy: __shared_ptr_emplace_TestPlatform_38ed_VTABLE_0,
        delete: __shared_ptr_emplace_TestPlatform_38ed_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_TestPlatform_38ed_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_TestPlatform_38ed_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_TestPlatform_38ed_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_TestPlatform_38ed {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_TestPlatform) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestPlatform_38ed_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_TestPlatform::construct_TestPlatform_0(
            *(this as *mut allocator_TestPlatform),
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut TestPlatform { &raw mut (*this).__buffer_ as *mut TestPlatform }

    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_TestPlatform::destroy_TestPlatform_0(
            *(this as *mut allocator_TestPlatform),
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_9b4c::new_TestPlatform(*(this as *mut allocator_TestPlatform));
        allocator_traits_6395::deallocate(&raw mut tmp, pointer_traits_ae17::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_TestPlatform {
    pub __ptr_: *mut TestPlatform,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_TestPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_TestPlatform) { shared_ptr_TestPlatform::dtor(this) }
}

impl shared_ptr_TestPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<TestPlatform>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }

    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_TestPlatform_ref_46218(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_TestPlatform_ref_3d351(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<TestPlatform>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn new_TestPlatform_0_418(__r: *mut shared_ptr_TestPlatform) -> Self {
        let this = Self { __ptr_: &raw mut (*(*__r).__ptr_).base.base, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<TestPlatform>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_TestPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_TestPlatform_ref_3d351(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_TestPlatform_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TestPlatform { self.__ptr_ }

    #[inline]
    pub unsafe fn __create_with_control_block_TestPlatform_896b(
        __p: *mut TestPlatform,
        __cntrl: *mut __shared_ptr_emplace_TestPlatform_38ed,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

pub unsafe fn __allocate_shared_impl_ebb8(__alloc: *const allocator_TestPlatform) -> shared_ptr_TestPlatform {
    let mut guard = rt::room!(__allocation_guard_f11e);
    __allocation_guard_f11e::ctor_allocator_TestPlatform(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_f11e::__get(&raw const guard);
    __shared_ptr_emplace_TestPlatform_38ed::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_f11e::__release_ptr(&raw mut guard);
    shared_ptr_TestPlatform::__create_with_control_block_TestPlatform_896b(
        __shared_ptr_emplace_TestPlatform_38ed::__get_elem(control_block),
        __to_address_fee9(control_block),
    )
}

pub unsafe fn allocate_shared_TestPlatform_474d(__a: allocator_TestPlatform) -> shared_ptr_TestPlatform {
    __allocate_shared_impl_ebb8(&{ __a })
}

pub unsafe fn make_shared_TestPlatform_0() -> shared_ptr_TestPlatform {
    allocate_shared_TestPlatform_474d(rt::zeroed!(allocator_TestPlatform))
}
