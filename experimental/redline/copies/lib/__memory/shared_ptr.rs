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

use crate::experimental::redline::copies::lib::__memory::allocation_guard::__allocation_guard_cfb1;
use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_44b7, allocator_8d23, allocator_Program, allocator_RarityState,
};
use crate::experimental::redline::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_RarityState, allocator_traits_ca09,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    __to_address_8d84, pointer_traits_24f2, pointer_traits_a5e7,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{default_delete_Program, unique_ptr_Program};
use crate::experimental::redline::copies::lib::__utility::swap::{
    swap_Program_ptr, swap_RarityState_ptr, swap_const_Program_ptr,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::corpus::corpus::{RarityState, RarityState_Params};
use crate::imports::{__Cr_dtor_ae4bc, __get_deleter};
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::typeinfo::type_info;
use crate::src::copies::lib::__utility::swap::swap___shared_weak_count_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Program_ptr_214f {
    pub base: __shared_weak_count,
    pub __ptr_: *mut Program,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_pointer_Program_ptr_214f_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_pointer_Program_ptr_214f),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_pointer_Program_ptr_214f),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_pointer_Program_ptr_214f),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_pointer_Program_ptr_214f, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_pointer_Program_ptr_214f),
}

unsafe extern "C" fn __shared_ptr_pointer_Program_ptr_214f_VTABLE_0(p0: *mut __shared_ptr_pointer_Program_ptr_214f) {
    __shared_ptr_pointer_Program_ptr_214f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Program_ptr_214f_VTABLE_1(p0: *mut __shared_ptr_pointer_Program_ptr_214f) {
    __shared_ptr_pointer_Program_ptr_214f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Program_ptr_214f_VTABLE_2(p0: *mut __shared_ptr_pointer_Program_ptr_214f) {
    __shared_ptr_pointer_Program_ptr_214f::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Program_ptr_214f_VTABLE_3(
    p0: *const __shared_ptr_pointer_Program_ptr_214f,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Program_ptr_214f_VTABLE_4(p0: *mut __shared_ptr_pointer_Program_ptr_214f) {
    __shared_ptr_pointer_Program_ptr_214f::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Program_ptr_214f_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Program_ptr_214f_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Program_ptr_214f_vtable {
        destroy: __shared_ptr_pointer_Program_ptr_214f_VTABLE_0,
        delete: __shared_ptr_pointer_Program_ptr_214f_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Program_ptr_214f_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Program_ptr_214f_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Program_ptr_214f_VTABLE_4,
    },
},));

impl __shared_ptr_pointer_Program_ptr_214f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }

    #[inline]
    pub unsafe fn new(
        __p: *mut Program,
        __d: shared_ptr_Program___shared_ptr_default_delete_Program_Program,
        __a: allocator_Program,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Program_ptr_214f_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) { (*(this as *const default_delete_Program)).call((*this).__ptr_); }

    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut a = allocator_8d23::new_Program(*(this as *mut allocator_Program));
        allocator_8d23::deallocate(&raw mut a, pointer_traits_24f2::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_RarityState_a663 {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 288],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_RarityState_a663_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_RarityState_a663),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_RarityState_a663),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_RarityState_a663),
    pub __get_deleter:
        unsafe extern "C" fn(*const __shared_ptr_emplace_RarityState_a663, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_RarityState_a663),
}

unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_0(p0: *mut __shared_ptr_emplace_RarityState_a663) {
    __shared_ptr_emplace_RarityState_a663::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_1(p0: *mut __shared_ptr_emplace_RarityState_a663) {
    __shared_ptr_emplace_RarityState_a663::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_2(p0: *mut __shared_ptr_emplace_RarityState_a663) {
    __shared_ptr_emplace_RarityState_a663::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_3(
    p0: *const __shared_ptr_emplace_RarityState_a663,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_4(p0: *mut __shared_ptr_emplace_RarityState_a663) {
    __shared_ptr_emplace_RarityState_a663::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_RarityState_a663_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_RarityState_a663_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_RarityState_a663_vtable {
        destroy: __shared_ptr_emplace_RarityState_a663_VTABLE_0,
        delete: __shared_ptr_emplace_RarityState_a663_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_RarityState_a663_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_RarityState_a663_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_RarityState_a663_VTABLE_4,
    },
},));

impl __shared_ptr_emplace_RarityState_a663 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }

    #[inline]
    pub unsafe fn ctor_Params_ref(this: *mut Self, __a: allocator_RarityState, __args: *const RarityState_Params) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_RarityState_a663_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_RarityState::construct_RarityState_Params_ref_0(
            *(this as *mut allocator_RarityState),
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut RarityState { &raw mut (*this).__buffer_ as *mut RarityState }

    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_RarityState::destroy_RarityState_0(
            *(this as *mut allocator_RarityState),
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_44b7::new_RarityState(*(this as *mut allocator_RarityState));
        allocator_traits_ca09::deallocate(&raw mut tmp, pointer_traits_a5e7::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProgramPtr {
    pub __ptr_: *const Program,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for ProgramPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProgramPtr) { ProgramPtr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_RarityState {
    pub __ptr_: *mut RarityState,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_RarityState {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_RarityState) { shared_ptr_RarityState::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Program {
    pub __ptr_: *mut Program,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_Program {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_Program) { shared_ptr_Program::dtor(this) }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null::<Program>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null_mut::<RarityState>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null::<Program>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self {
        Self { __ptr_: std::ptr::null_mut::<Program>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }

    #[inline]
    pub unsafe fn new_Program_0(__p: *mut Program) -> Self {
        let mut hold = unique_ptr_Program::new_default_delete_Program_0(__p);
        let ___hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Program_ptr_214f>())
                    as *mut __shared_ptr_pointer_Program_ptr_214f,
                __shared_ptr_pointer_Program_ptr_214f::new(
                    __p,
                    rt::zeroed!(shared_ptr_Program___shared_ptr_default_delete_Program_Program),
                    rt::zeroed!(allocator_Program),
                ),
            ) as *mut __shared_weak_count,
        };
        unique_ptr_Program::release(&raw mut hold);
        this
    }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn __Cr_new_ProgramPtr_ref_06f42(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_RarityState_ref_62f78(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn new_shared_ptr_Program_ref(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn new_Program_0(__r: shared_ptr_Program) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_ProgramPtr_ref_92b62(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<Program>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_RarityState_ref_4a8fa(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<RarityState>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn new_Program_0_418(__r: *mut shared_ptr_Program) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<Program>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn __Cr_op_assign_ProgramPtr_ref_e8c9e(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_ProgramPtr_ref_06f42(__r)).0, this);
        this
    }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_RarityState_ref_0d805(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_RarityState_ref_62f78(__r)).0, this);
        this
    }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_shared_ptr_Program_ref(__r)).0, this);
        this
    }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn op_assign_Program_0(this: *mut Self, __r: shared_ptr_Program) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_Program_0(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_ProgramPtr_ref_194b8(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_ProgramPtr_ref_92b62(__r)).0, this);
        this
    }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn __Cr_op_assign_shared_ptr_RarityState_ref_52a75(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_RarityState_ref_4a8fa(__r)).0, this);
        this
    }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn op_assign_Program_0_477(this: *mut Self, __r: *mut shared_ptr_Program) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_Program_0_418(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_const_Program_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_RarityState_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_Program_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn get(self) -> *const Program { self.__ptr_ }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn get(self) -> *mut RarityState { self.__ptr_ }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn get(self) -> *mut Program { self.__ptr_ }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Program { self.__ptr_ }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Program { self.__ptr_ }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const Program { self.__ptr_ }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut RarityState { self.__ptr_ }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Program { self.__ptr_ }
}

impl ProgramPtr {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_Program {
    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_RarityState {
    #[inline]
    pub unsafe fn __create_with_control_block_RarityState_5346(
        __p: *mut RarityState,
        __cntrl: *mut __shared_ptr_emplace_RarityState_a663,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_Program___shared_ptr_default_delete_Program_Program {
    pub _empty: u8,
}

pub unsafe fn __allocate_shared_impl_b5d5(
    __alloc: *const allocator_RarityState,
    __args: *const RarityState_Params,
) -> shared_ptr_RarityState {
    let mut guard = rt::room!(__allocation_guard_cfb1);
    __allocation_guard_cfb1::ctor_allocator_RarityState(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_cfb1::__get(&raw const guard);
    __shared_ptr_emplace_RarityState_a663::ctor_Params_ref(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_cfb1::__release_ptr(&raw mut guard);
    shared_ptr_RarityState::__create_with_control_block_RarityState_5346(
        __shared_ptr_emplace_RarityState_a663::__get_elem(control_block),
        __to_address_8d84(control_block),
    )
}

pub unsafe fn allocate_shared_RarityState_6c4a(
    __a: allocator_RarityState,
    __args: *const RarityState_Params,
) -> shared_ptr_RarityState {
    __allocate_shared_impl_b5d5(&{ __a }, __args)
}

pub unsafe fn make_shared_RarityState_Params_ref_0(__args: *const RarityState_Params) -> shared_ptr_RarityState {
    allocate_shared_RarityState_6c4a(rt::zeroed!(allocator_RarityState), __args)
}

#[inline]
pub unsafe fn op_eq_const_Program_const_Program(__x: ProgramPtr, __y: ProgramPtr) -> bool { __x.get() == __y.get() }

#[inline]
pub unsafe fn op_eq_const_Program(__x: ProgramPtr, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_RarityState(__x: shared_ptr_RarityState, p2: *mut rt::c_void) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn op_eq_Program(__x: shared_ptr_Program, p2: *mut rt::c_void) -> bool { !__x.to_bool() }
