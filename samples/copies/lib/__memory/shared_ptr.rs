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
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::platform::Platform;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::shared_ptr_Platform;
use crate::lib::typeinfo::type_info;
use crate::samples::copies::lib::__memory::allocation_guard::__allocation_guard_5112;
use crate::samples::copies::lib::__memory::allocator::{allocator_51e4, allocator_DefaultPlatform};
use crate::samples::copies::lib::__memory::allocator_traits::{
    allocator_traits_2342, allocator_traits_allocator_DefaultPlatform,
};
use crate::samples::copies::lib::__memory::pointer_traits::{__to_address_6aae, pointer_traits_4e5c};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DefaultPlatform_7fc4 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_DefaultPlatform_7fc4_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_DefaultPlatform_7fc4),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_DefaultPlatform_7fc4),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_DefaultPlatform_7fc4),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_DefaultPlatform_7fc4, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_DefaultPlatform_7fc4),
}

unsafe extern "C" fn __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_0(
    p0: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
) {
    __shared_ptr_emplace_DefaultPlatform_7fc4::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_1(
    p0: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
) {
    __shared_ptr_emplace_DefaultPlatform_7fc4::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_2(
    p0: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
) {
    __shared_ptr_emplace_DefaultPlatform_7fc4::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_3(
    p0: *const __shared_ptr_emplace_DefaultPlatform_7fc4,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_4(
    p0: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
) {
    __shared_ptr_emplace_DefaultPlatform_7fc4::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_DefaultPlatform_7fc4_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_DefaultPlatform_7fc4_vtable {
        destroy: __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_0,
        delete: __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_DefaultPlatform_7fc4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __a: allocator_DefaultPlatform) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_DefaultPlatform_7fc4_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DefaultPlatform::construct_DefaultPlatform_0(
            *(this as *mut allocator_DefaultPlatform),
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DefaultPlatform {
        &raw mut (*this).__buffer_ as *mut DefaultPlatform
    }

    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_DefaultPlatform::destroy_DefaultPlatform_0(
            *(this as *mut allocator_DefaultPlatform),
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_51e4::new_DefaultPlatform(*(this as *mut allocator_DefaultPlatform));
        allocator_traits_2342::deallocate(&raw mut tmp, pointer_traits_4e5c::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DefaultPlatform {
    pub __ptr_: *mut DefaultPlatform,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DefaultPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DefaultPlatform) { shared_ptr_DefaultPlatform::dtor(this) }
}

impl shared_ptr_DefaultPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<DefaultPlatform>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_Platform {
    #[inline]
    pub unsafe fn new_DefaultPlatform_0(__r: shared_ptr_DefaultPlatform) -> Self {
        let this = Self { __ptr_: __r.__ptr_ as *mut Platform, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_DefaultPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut DefaultPlatform { self.__ptr_ }

    #[inline]
    pub unsafe fn __create_with_control_block_DefaultPlatform_66a9(
        __p: *mut DefaultPlatform,
        __cntrl: *mut __shared_ptr_emplace_DefaultPlatform_7fc4,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

pub unsafe fn __allocate_shared_impl_0d52(__alloc: *const allocator_DefaultPlatform) -> shared_ptr_DefaultPlatform {
    let mut guard = rt::room!(__allocation_guard_5112);
    __allocation_guard_5112::ctor_allocator_DefaultPlatform(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_5112::__get(&raw const guard);
    __shared_ptr_emplace_DefaultPlatform_7fc4::ctor(p_1, *__alloc);
    p_1;
    let control_block = __allocation_guard_5112::__release_ptr(&raw mut guard);
    shared_ptr_DefaultPlatform::__create_with_control_block_DefaultPlatform_66a9(
        __shared_ptr_emplace_DefaultPlatform_7fc4::__get_elem(control_block),
        __to_address_6aae(control_block),
    )
}

pub unsafe fn allocate_shared_DefaultPlatform_85d8(__a: allocator_DefaultPlatform) -> shared_ptr_DefaultPlatform {
    __allocate_shared_impl_0d52(&{ __a })
}

pub unsafe fn make_shared_DefaultPlatform_0() -> shared_ptr_DefaultPlatform {
    allocate_shared_DefaultPlatform_85d8(rt::zeroed!(allocator_DefaultPlatform))
}
