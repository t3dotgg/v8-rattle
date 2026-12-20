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

use crate::imports::{__Cr_dtor_ae4bc, __Cr_lock_ee4ed, __get_deleter, __release_weak};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::{Allocator, TaskRunner};
use crate::lib::__compare::compare_three_way::compare_three_way;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_Allocator_aebb4, __throw_bad_weak_ptr, shared_ptr_TaskRunner};
use crate::lib::typeinfo::type_info;
use crate::src::copies::lib::__utility::swap::swap___shared_weak_count_ptr;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::copies::lib::__functional::hash::hash_Worker_ptr;
use crate::src::d8::copies::lib::__memory::allocation_guard::{
    __allocation_guard_0420, __allocation_guard_3527, __allocation_guard_5d59, __allocation_guard_7c30,
    __allocation_guard_b117,
};
use crate::src::d8::copies::lib::__memory::allocator::{
    allocator_15ed, allocator_18a9, allocator_44cb, allocator_985a, allocator_AsyncHooksWrap,
    allocator_DelayedTaskRunner, allocator_ModuleEmbedderData, allocator_PAInSandboxAllocator, allocator_Worker,
    allocator_c19e,
};
use crate::src::d8::copies::lib::__memory::allocator_traits::{
    allocator_traits_21f0, allocator_traits_514f, allocator_traits_937a, allocator_traits_allocator_AsyncHooksWrap,
    allocator_traits_allocator_DelayedTaskRunner, allocator_traits_allocator_ModuleEmbedderData,
    allocator_traits_allocator_PAInSandboxAllocator, allocator_traits_allocator_Worker, allocator_traits_cfd5,
    allocator_traits_f876,
};
use crate::src::d8::copies::lib::__memory::pointer_traits::{
    __to_address_51f8, __to_address_a492, __to_address_a5d1, __to_address_ab25, __to_address_f652, pointer_traits_448c,
    pointer_traits_8055, pointer_traits_a391, pointer_traits_ac65, pointer_traits_b316,
};
use crate::src::d8::copies::lib::__utility::swap::{swap_DelayedTaskRunner_ptr, swap_Worker_ptr};
use crate::src::d8::d8::{ModuleEmbedderData, PAInSandboxAllocator, Worker};
use crate::src::d8::d8_platforms::{DelayedTasksPlatform, DelayedTasksPlatform_DelayedTaskRunner};
use crate::src::sandbox::sandbox::Sandbox;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_53f5 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 176],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_53f5_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_53f5),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_53f5),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_53f5),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_53f5, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_53f5),
}

unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_0(p0: *mut __shared_ptr_emplace_53f5) {
    __shared_ptr_emplace_53f5::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_1(p0: *mut __shared_ptr_emplace_53f5) {
    __shared_ptr_emplace_53f5::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_2(p0: *mut __shared_ptr_emplace_53f5) {
    __shared_ptr_emplace_53f5::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_3(
    p0: *const __shared_ptr_emplace_53f5,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_4(p0: *mut __shared_ptr_emplace_53f5) {
    __shared_ptr_emplace_53f5::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_53f5_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_53f5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_53f5_vtable {
            destroy: __shared_ptr_emplace_53f5_VTABLE_0,
            delete: __shared_ptr_emplace_53f5_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_53f5_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_53f5_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_53f5_VTABLE_4,
        },
    },));

impl __shared_ptr_emplace_53f5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_AsyncHooksWrap_2d72 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_AsyncHooksWrap_2d72_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_AsyncHooksWrap_2d72),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_AsyncHooksWrap_2d72),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_AsyncHooksWrap_2d72),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_AsyncHooksWrap_2d72, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_AsyncHooksWrap_2d72),
}

unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_0(
    p0: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
) {
    __shared_ptr_emplace_AsyncHooksWrap_2d72::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_1(
    p0: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
) {
    __shared_ptr_emplace_AsyncHooksWrap_2d72::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_2(
    p0: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
) {
    __shared_ptr_emplace_AsyncHooksWrap_2d72::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_3(
    p0: *const __shared_ptr_emplace_AsyncHooksWrap_2d72,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_4(
    p0: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
) {
    __shared_ptr_emplace_AsyncHooksWrap_2d72::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_AsyncHooksWrap_2d72_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_AsyncHooksWrap_2d72_vtable {
        destroy: __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_0,
        delete: __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_AsyncHooksWrap_2d72 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_9352 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_9352_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_9352),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_9352),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_9352),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_9352, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_9352),
}

unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_0(p0: *mut __shared_ptr_emplace_9352) {
    __shared_ptr_emplace_9352::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_1(p0: *mut __shared_ptr_emplace_9352) {
    __shared_ptr_emplace_9352::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_2(p0: *mut __shared_ptr_emplace_9352) {
    __shared_ptr_emplace_9352::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_3(
    p0: *const __shared_ptr_emplace_9352,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_4(p0: *mut __shared_ptr_emplace_9352) {
    __shared_ptr_emplace_9352::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_9352_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_9352_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_9352_vtable {
            destroy: __shared_ptr_emplace_9352_VTABLE_0,
            delete: __shared_ptr_emplace_9352_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_9352_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_9352_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_9352_VTABLE_4,
        },
    },));

impl __shared_ptr_emplace_9352 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_1142_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_1142),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_1142),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_1142),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_1142, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_1142),
}

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_1142 {
    pub base: __shared_weak_count,
    pub pad_24: [u8; 40],
    pub __buffer_: [i8; 15360],
}

unsafe extern "C" fn __shared_ptr_emplace_1142_VTABLE_0(p0: *mut __shared_ptr_emplace_1142) {
    __shared_ptr_emplace_1142::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_1142_VTABLE_1(p0: *mut __shared_ptr_emplace_1142) {
    __shared_ptr_emplace_1142::dtor(p0);
    rt::operator_delete_aligned(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_1142_VTABLE_2(p0: *mut __shared_ptr_emplace_1142) {
    __shared_ptr_emplace_1142::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_1142_VTABLE_3(
    p0: *const __shared_ptr_emplace_1142,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_1142_VTABLE_4(p0: *mut __shared_ptr_emplace_1142) {
    __shared_ptr_emplace_1142::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_1142_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_1142_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_1142_vtable {
            destroy: __shared_ptr_emplace_1142_VTABLE_0,
            delete: __shared_ptr_emplace_1142_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_1142_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_1142_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_1142_VTABLE_4,
        },
    },));

impl __shared_ptr_emplace_1142 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Worker_allocator_Worker {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 208],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_Worker_allocator_Worker_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_Worker_allocator_Worker),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_Worker_allocator_Worker),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_Worker_allocator_Worker),
    pub __get_deleter: unsafe extern "C" fn(
        *const __shared_ptr_emplace_Worker_allocator_Worker,
        *const type_info,
    ) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_Worker_allocator_Worker),
}

unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_0(
    p0: *mut __shared_ptr_emplace_Worker_allocator_Worker,
) {
    __shared_ptr_emplace_Worker_allocator_Worker::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_1(
    p0: *mut __shared_ptr_emplace_Worker_allocator_Worker,
) {
    __shared_ptr_emplace_Worker_allocator_Worker::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_2(
    p0: *mut __shared_ptr_emplace_Worker_allocator_Worker,
) {
    __shared_ptr_emplace_Worker_allocator_Worker::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_3(
    p0: *const __shared_ptr_emplace_Worker_allocator_Worker,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_4(
    p0: *mut __shared_ptr_emplace_Worker_allocator_Worker,
) {
    __shared_ptr_emplace_Worker_allocator_Worker::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_Worker_allocator_Worker_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_Worker_allocator_Worker_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_Worker_allocator_Worker_vtable {
        destroy: __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_0,
        delete: __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_Worker_allocator_Worker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

impl __shared_ptr_emplace_53f5 {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr(this: *mut Self, __a: allocator_ModuleEmbedderData, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_53f5_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_ModuleEmbedderData::construct_ModuleEmbedderData_Isolate_ptr_0(
            *(this as *mut allocator_ModuleEmbedderData),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_AsyncHooksWrap_2d72 {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref(this: *mut Self, __a: allocator_AsyncHooksWrap, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_AsyncHooksWrap::construct_AsyncHooksWrap_Isolate_ptr_ref_0(
            *(this as *mut allocator_AsyncHooksWrap),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_9352 {
    #[inline]
    pub unsafe fn ctor_49b0(
        this: *mut Self,
        __a: allocator_DelayedTaskRunner,
        __args: shared_ptr_TaskRunner,
        __args_3: *mut *mut DelayedTasksPlatform,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_9352_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_DelayedTaskRunner::construct_424a(
            *(this as *mut allocator_DelayedTaskRunner),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_1142 {
    #[inline]
    pub unsafe fn ctor_Sandbox_ptr(this: *mut Self, __a: allocator_PAInSandboxAllocator, __args: *mut Sandbox) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_1142_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_PAInSandboxAllocator::construct_aca4(
            *(this as *mut allocator_PAInSandboxAllocator),
            Self::__get_elem(this),
            __args,
        );
    }
}

impl __shared_ptr_emplace_Worker_allocator_Worker {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_i8_ptr(
        this: *mut Self,
        __a: allocator_Worker,
        __args: *mut Isolate,
        __args_3: *mut i8,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Worker_allocator_Worker_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_Worker::construct_Worker_Isolate_ptr_ref_i8_ptr_0(
            *(this as *mut allocator_Worker),
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }
}

impl __shared_ptr_emplace_53f5 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut ModuleEmbedderData {
        &raw mut (*this).__buffer_ as *mut ModuleEmbedderData
    }
}

impl __shared_ptr_emplace_AsyncHooksWrap_2d72 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut AsyncHooksWrap {
        &raw mut (*this).__buffer_ as *mut AsyncHooksWrap
    }
}

impl __shared_ptr_emplace_9352 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut DelayedTasksPlatform_DelayedTaskRunner {
        &raw mut (*this).__buffer_ as *mut DelayedTasksPlatform_DelayedTaskRunner
    }
}

impl __shared_ptr_emplace_1142 {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut PAInSandboxAllocator {
        &raw mut (*this).__buffer_ as *mut PAInSandboxAllocator
    }
}

impl __shared_ptr_emplace_Worker_allocator_Worker {
    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut Worker { &raw mut (*this).__buffer_ as *mut Worker }
}

impl __shared_ptr_emplace_53f5 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_ModuleEmbedderData::destroy_ModuleEmbedderData_0(
            *(this as *mut allocator_ModuleEmbedderData),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_AsyncHooksWrap_2d72 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_AsyncHooksWrap::destroy_AsyncHooksWrap_0(
            *(this as *mut allocator_AsyncHooksWrap),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_9352 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_DelayedTaskRunner::destroy_DelayedTaskRunner_0(
            *(this as *mut allocator_DelayedTaskRunner),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_1142 {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_PAInSandboxAllocator::destroy_PAInSandboxAllocator_0(
            *(this as *mut allocator_PAInSandboxAllocator),
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace_Worker_allocator_Worker {
    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_Worker::destroy_Worker_0(*(this as *mut allocator_Worker), Self::__get_elem(this));
    }
}

impl __shared_ptr_emplace_53f5 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_44cb::new_ModuleEmbedderData(*(this as *mut allocator_ModuleEmbedderData));
        allocator_traits_937a::deallocate(&raw mut tmp, pointer_traits_8055::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_AsyncHooksWrap_2d72 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_c19e::new_AsyncHooksWrap(*(this as *mut allocator_AsyncHooksWrap));
        allocator_traits_514f::deallocate(&raw mut tmp, pointer_traits_ac65::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_9352 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_15ed::new_DelayedTaskRunner(*(this as *mut allocator_DelayedTaskRunner));
        allocator_traits_f876::deallocate(&raw mut tmp, pointer_traits_b316::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_1142 {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_18a9::new_PAInSandboxAllocator(*(this as *mut allocator_PAInSandboxAllocator));
        allocator_traits_cfd5::deallocate(&raw mut tmp, pointer_traits_448c::pointer_to(this), 1);
    }
}

impl __shared_ptr_emplace_Worker_allocator_Worker {
    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_985a::new_Worker(*(this as *mut allocator_Worker));
        allocator_traits_21f0::deallocate(&raw mut tmp, pointer_traits_a391::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_ModuleEmbedderData {
    pub __ptr_: *mut ModuleEmbedderData,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_ModuleEmbedderData {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_ModuleEmbedderData) { shared_ptr_ModuleEmbedderData::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_AsyncHooksWrap {
    pub __ptr_: *mut AsyncHooksWrap,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_AsyncHooksWrap {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_AsyncHooksWrap) { shared_ptr_AsyncHooksWrap::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_DelayedTaskRunner {
    pub __ptr_: *mut DelayedTasksPlatform_DelayedTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_DelayedTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_DelayedTaskRunner) { shared_ptr_DelayedTaskRunner::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_PAInSandboxAllocator {
    pub __ptr_: *mut PAInSandboxAllocator,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_PAInSandboxAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_PAInSandboxAllocator) { shared_ptr_PAInSandboxAllocator::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Worker {
    pub __ptr_: *mut Worker,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Worker {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Worker) { shared_ptr_Worker::dtor(this) }
}

impl shared_ptr_ModuleEmbedderData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<ModuleEmbedderData>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<AsyncHooksWrap>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<DelayedTasksPlatform_DelayedTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_PAInSandboxAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<PAInSandboxAllocator>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<Worker>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }

    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Worker>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }

    #[inline]
    pub unsafe fn new_Worker(__r: Self, __p: *mut Worker) -> Self {
        let this = Self { __ptr_: __p, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_ModuleEmbedderData {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_ModuleEmbedderData_ref_0c616(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_AsyncHooksWrap_ref_1a02a(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Worker_ref_a6a9a(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_ModuleEmbedderData {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_ModuleEmbedderData_ref_65e5e(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<ModuleEmbedderData>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_AsyncHooksWrap_ref_6ee0d(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<AsyncHooksWrap>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn new_shared_ptr_DelayedTaskRunner_ref(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DelayedTasksPlatform_DelayedTaskRunner>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_Worker_ref_850fd(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Worker>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl __Cr_shared_ptr_Allocator_aebb4 {
    #[inline]
    pub unsafe fn new_PAInSandboxAllocator_0(__r: *mut shared_ptr_PAInSandboxAllocator) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut Allocator, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<PAInSandboxAllocator>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_TaskRunner {
    #[inline]
    pub unsafe fn new_DelayedTaskRunner_0(__r: *mut shared_ptr_DelayedTaskRunner) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_ as *mut TaskRunner, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<DelayedTasksPlatform_DelayedTaskRunner>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn new_Worker_0(__r: weak_ptr_Worker) -> Self {
        let this = Self {
            __ptr_: __r.__ptr_,
            __cntrl_: if !__r.__cntrl_.is_null() { __Cr_lock_ee4ed(__r.__cntrl_) } else { __r.__cntrl_ },
        };
        if this.__cntrl_.is_null() {
            __throw_bad_weak_ptr();
        }
        this
    }
}

impl shared_ptr_ModuleEmbedderData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_PAInSandboxAllocator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_DelayedTaskRunner_ref(__r)).0, this);
        this
    }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_Worker_ref_850fd(__r)).0, this);
        this
    }
}

impl shared_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_DelayedTaskRunner_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_Worker_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) { Self::swap(&mut rt::scoped(Self::new()).0, this); }
}

impl shared_ptr_ModuleEmbedderData {
    #[inline]
    pub unsafe fn get(self) -> *mut ModuleEmbedderData { self.__ptr_ }
}

impl shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn get(self) -> *mut AsyncHooksWrap { self.__ptr_ }
}

impl shared_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn get(self) -> *mut DelayedTasksPlatform_DelayedTaskRunner { self.__ptr_ }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn get(self) -> *mut Worker { self.__ptr_ }
}

impl shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut AsyncHooksWrap { self.__ptr_ }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut AsyncHooksWrap { self.__ptr_ }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Worker { self.__ptr_ }
}

impl shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_ModuleEmbedderData {
    #[inline]
    pub unsafe fn __create_with_control_block_1d46(
        __p: *mut ModuleEmbedderData,
        __cntrl: *mut __shared_ptr_emplace_53f5,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_AsyncHooksWrap {
    #[inline]
    pub unsafe fn __create_with_control_block_AsyncHooksWrap_70f2(
        __p: *mut AsyncHooksWrap,
        __cntrl: *mut __shared_ptr_emplace_AsyncHooksWrap_2d72,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn __create_with_control_block_1d94(
        __p: *mut DelayedTasksPlatform_DelayedTaskRunner,
        __cntrl: *mut __shared_ptr_emplace_9352,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_PAInSandboxAllocator {
    #[inline]
    pub unsafe fn __create_with_control_block_f757(
        __p: *mut PAInSandboxAllocator,
        __cntrl: *mut __shared_ptr_emplace_1142,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

impl shared_ptr_Worker {
    #[inline]
    pub unsafe fn __create_with_control_block_Worker_9327(
        __p: *mut Worker,
        __cntrl: *mut __shared_ptr_emplace_Worker_allocator_Worker,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this_Worker_Worker_0(
            &raw mut r,
            r.__ptr_ as *const enable_shared_from_this_Worker,
            r.__ptr_,
        );
        ___r.forget();
        r
    }

    #[inline]
    pub unsafe fn __enable_weak_this_Worker_Worker_0(
        this: *mut Self,
        __e: *const enable_shared_from_this_Worker,
        __ptr: *mut Worker,
    ) {
        if !__e.is_null() && (*(__e as *mut enable_shared_from_this_Worker)).__weak_this_.expired() {
            weak_ptr_Worker::op_assign_Worker_0(
                &raw mut (*(__e as *mut enable_shared_from_this_Worker)).__weak_this_,
                rt::scoped(Self::new_Worker(*this, __ptr)).0,
            );
        }
    }
}

pub unsafe fn __allocate_shared_impl_d551(
    __alloc: *const allocator_ModuleEmbedderData,
    __args: *mut *mut Isolate,
) -> shared_ptr_ModuleEmbedderData {
    let mut guard = rt::room!(__allocation_guard_5d59);
    __allocation_guard_5d59::ctor_allocator_ModuleEmbedderData(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_5d59::__get(&raw const guard);
    __shared_ptr_emplace_53f5::ctor_Isolate_ptr(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_5d59::__release_ptr(&raw mut guard);
    shared_ptr_ModuleEmbedderData::__create_with_control_block_1d46(
        __shared_ptr_emplace_53f5::__get_elem(control_block),
        __to_address_ab25(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_e44d(
    __alloc: *const allocator_AsyncHooksWrap,
    __args: *mut *mut Isolate,
) -> shared_ptr_AsyncHooksWrap {
    let mut guard = rt::room!(__allocation_guard_b117);
    __allocation_guard_b117::ctor_allocator_AsyncHooksWrap(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_b117::__get(&raw const guard);
    __shared_ptr_emplace_AsyncHooksWrap_2d72::ctor_Isolate_ptr_ref(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_b117::__release_ptr(&raw mut guard);
    shared_ptr_AsyncHooksWrap::__create_with_control_block_AsyncHooksWrap_70f2(
        __shared_ptr_emplace_AsyncHooksWrap_2d72::__get_elem(control_block),
        __to_address_51f8(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_9b54(
    __alloc: *const allocator_DelayedTaskRunner,
    __args: *mut shared_ptr_TaskRunner,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> shared_ptr_DelayedTaskRunner {
    let mut guard = rt::room!(__allocation_guard_7c30);
    __allocation_guard_7c30::ctor_allocator_DelayedTaskRunner(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_7c30::__get(&raw const guard);
    __shared_ptr_emplace_9352::ctor_49b0(p_1, *__alloc, *__args, __args_3);
    p_1;
    let control_block = __allocation_guard_7c30::__release_ptr(&raw mut guard);
    shared_ptr_DelayedTaskRunner::__create_with_control_block_1d94(
        __shared_ptr_emplace_9352::__get_elem(control_block),
        __to_address_f652(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_214c(
    __alloc: *const allocator_PAInSandboxAllocator,
    __args: *mut *mut Sandbox,
) -> shared_ptr_PAInSandboxAllocator {
    let mut guard = rt::room!(__allocation_guard_0420);
    __allocation_guard_0420::ctor_allocator_PAInSandboxAllocator(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_0420::__get(&raw const guard);
    __shared_ptr_emplace_1142::ctor_Sandbox_ptr(p_1, *__alloc, *__args);
    p_1;
    let control_block = __allocation_guard_0420::__release_ptr(&raw mut guard);
    shared_ptr_PAInSandboxAllocator::__create_with_control_block_f757(
        __shared_ptr_emplace_1142::__get_elem(control_block),
        __to_address_a492(control_block),
    )
}

pub unsafe fn __allocate_shared_impl_0429(
    __alloc: *const allocator_Worker,
    __args: *mut *mut Isolate,
    __args_3: *mut *mut i8,
) -> shared_ptr_Worker {
    let mut guard = rt::room!(__allocation_guard_3527);
    __allocation_guard_3527::ctor_allocator_Worker(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_3527::__get(&raw const guard);
    __shared_ptr_emplace_Worker_allocator_Worker::ctor_Isolate_ptr_ref_i8_ptr(p_1, *__alloc, *__args, *__args_3);
    p_1;
    let control_block = __allocation_guard_3527::__release_ptr(&raw mut guard);
    shared_ptr_Worker::__create_with_control_block_Worker_9327(
        __shared_ptr_emplace_Worker_allocator_Worker::__get_elem(control_block),
        __to_address_a5d1(control_block),
    )
}

pub unsafe fn allocate_shared_abbb(
    __a: allocator_ModuleEmbedderData,
    __args: *mut *mut Isolate,
) -> shared_ptr_ModuleEmbedderData {
    __allocate_shared_impl_d551(&{ __a }, __args)
}

pub unsafe fn allocate_shared_AsyncHooksWrap_e0eb(
    __a: allocator_AsyncHooksWrap,
    __args: *mut *mut Isolate,
) -> shared_ptr_AsyncHooksWrap {
    __allocate_shared_impl_e44d(&{ __a }, __args)
}

pub unsafe fn allocate_shared_5975(
    __a: allocator_DelayedTaskRunner,
    __args: *mut shared_ptr_TaskRunner,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> shared_ptr_DelayedTaskRunner {
    __allocate_shared_impl_9b54(&{ __a }, __args, __args_3)
}

pub unsafe fn allocate_shared_66b5(
    __a: allocator_PAInSandboxAllocator,
    __args: *mut *mut Sandbox,
) -> shared_ptr_PAInSandboxAllocator {
    __allocate_shared_impl_214c(&{ __a }, __args)
}

pub unsafe fn allocate_shared_Worker_c156(
    __a: allocator_Worker,
    __args: *mut *mut Isolate,
    __args_3: *mut *mut i8,
) -> shared_ptr_Worker {
    __allocate_shared_impl_0429(&{ __a }, __args, __args_3)
}

pub unsafe fn make_shared_ModuleEmbedderData_Isolate_ptr_0(__args: *mut *mut Isolate) -> shared_ptr_ModuleEmbedderData {
    allocate_shared_abbb(rt::zeroed!(allocator_ModuleEmbedderData), __args)
}

pub unsafe fn make_shared_AsyncHooksWrap_Isolate_ptr_ref_0(__args: *mut *mut Isolate) -> shared_ptr_AsyncHooksWrap {
    allocate_shared_AsyncHooksWrap_e0eb(rt::zeroed!(allocator_AsyncHooksWrap), __args)
}

pub unsafe fn make_shared_9017(
    __args: *mut shared_ptr_TaskRunner,
    __args_2: *mut *mut DelayedTasksPlatform,
) -> shared_ptr_DelayedTaskRunner {
    allocate_shared_5975(rt::zeroed!(allocator_DelayedTaskRunner), __args, __args_2)
}

pub unsafe fn make_shared_ca0d(__args: *mut *mut Sandbox) -> shared_ptr_PAInSandboxAllocator {
    allocate_shared_66b5(rt::zeroed!(allocator_PAInSandboxAllocator), __args)
}

pub unsafe fn make_shared_Worker_Isolate_ptr_ref_i8_ptr_0(
    __args: *mut *mut Isolate,
    __args_2: *mut *mut i8,
) -> shared_ptr_Worker {
    allocate_shared_Worker_c156(rt::zeroed!(allocator_Worker), __args, __args_2)
}

#[inline]
pub unsafe fn op_eq_Worker_Worker(__x: shared_ptr_Worker, __y: shared_ptr_Worker) -> bool { __x.get() == __y.get() }

pub unsafe fn op_cmp_Worker_Worker(__x: shared_ptr_Worker, __y: shared_ptr_Worker) -> strong_ordering {
    rt::zeroed!(compare_three_way).call_Worker_ptr_Worker_ptr(__x.get(), __y.get())
}

#[inline]
pub unsafe fn op_eq_AsyncHooksWrap(__x: shared_ptr_AsyncHooksWrap, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Worker(__x: shared_ptr_Worker, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_DelayedTaskRunner {
    pub __ptr_: *mut DelayedTasksPlatform_DelayedTaskRunner,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_DelayedTaskRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_DelayedTaskRunner) { weak_ptr_DelayedTaskRunner::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct weak_ptr_Worker {
    pub __ptr_: *mut Worker,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for weak_ptr_Worker {
    #[inline(always)]
    unsafe fn destroy(this: *mut weak_ptr_Worker) { weak_ptr_Worker::dtor(this) }
}

impl weak_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<DelayedTasksPlatform_DelayedTaskRunner>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl weak_ptr_Worker {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<Worker>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl weak_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn new_DelayedTaskRunner_0(__r: shared_ptr_DelayedTaskRunner) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_Worker {
    #[inline]
    pub unsafe fn new_Worker_0(__r: shared_ptr_Worker) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_weak(this.__cntrl_);
        }
        this
    }
}

impl weak_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_Worker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __release_weak((*this).__cntrl_);
        }
    }
}

impl weak_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn op_assign_DelayedTaskRunner_0(this: *mut Self, __r: shared_ptr_DelayedTaskRunner) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_DelayedTaskRunner_0(__r)).0, this);
        this
    }
}

impl weak_ptr_Worker {
    #[inline]
    pub unsafe fn op_assign_Worker_0(this: *mut Self, __r: shared_ptr_Worker) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_Worker_0(__r)).0, this);
        this
    }
}

impl weak_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_DelayedTaskRunner_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_Worker {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_Worker_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl weak_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_Worker {
    #[inline]
    pub unsafe fn expired(self) -> bool {
        self.__cntrl_.is_null() || __shared_weak_count::use_count(self.__cntrl_) == 0
    }
}

impl weak_ptr_DelayedTaskRunner {
    #[inline]
    pub unsafe fn lock(this: *const Self) -> shared_ptr_DelayedTaskRunner {
        let mut r = shared_ptr_DelayedTaskRunner::new();
        let ___r = rt::guard(&raw mut r);
        r.__cntrl_ = if !(*this).__cntrl_.is_null() { __Cr_lock_ee4ed((*this).__cntrl_) } else { (*this).__cntrl_ };
        if !r.__cntrl_.is_null() {
            r.__ptr_ = (*this).__ptr_;
        }
        ___r.forget();
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct enable_shared_from_this_Worker {
    pub __weak_this_: weak_ptr_Worker,
}

impl enable_shared_from_this_Worker {
    #[inline]
    pub unsafe fn new() -> Self { Self { __weak_this_: weak_ptr_Worker::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { weak_ptr_Worker::dtor(&raw mut (*this).__weak_this_); }

    #[inline]
    pub unsafe fn shared_from_this(this: *mut Self) -> shared_ptr_Worker {
        shared_ptr_Worker::new_Worker_0((*this).__weak_this_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_shared_ptr_Worker {
    pub _empty: u8,
}

impl hash_shared_ptr_Worker {
    #[inline]
    pub unsafe fn call(self, __ptr: shared_ptr_Worker) -> usize { rt::zeroed!(hash_Worker_ptr).call(__ptr.get()) }
}
