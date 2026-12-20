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

use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::corpus::corpus::{RarityState, RarityState_Params};
use crate::imports::__get_deleter;
use crate::lib::__memory::allocation_guard::__allocation_guard_cfb1;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __shared_ptr_emplace, __shared_ptr_emplace_RarityState_a663_vtable, __shared_ptr_pointer_Program_ptr_214f,
    __shared_ptr_pointer_Program_ptr_214f_vtable, shared_ptr, shared_ptr___shared_ptr_default_delete,
};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, unique_ptr_Program};
use crate::lib::typeinfo::type_info;

unsafe extern "C" fn __shared_ptr_pointer_Program_ptr_214f_VTABLE_0(p0: *mut __shared_ptr_pointer_Program_ptr_214f) {
    __shared_ptr_pointer_Program_ptr_214f::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Program_ptr_214f_VTABLE_1(p0: *mut __shared_ptr_pointer_Program_ptr_214f) {
    __shared_ptr_pointer_Program_ptr_214f::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Program_ptr_214f_VTABLE_2(p0: *mut __shared_ptr_pointer_Program_ptr_214f) {
    __shared_ptr_pointer_Program_ptr_214f::__Cr___on_zero_shared_a8296(p0)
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
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_pointer_Program_ptr_214f {
    #[inline]
    pub unsafe fn new_Program_ptr(
        __p: *mut Program,
        __d: shared_ptr___shared_ptr_default_delete<Program, Program>,
        __a: allocator<Program>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Program_ptr_214f_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_a8296(this: *mut Self) {
        __Cr_default_delete_b7b17::<Program> { _empty: 0, _of: std::marker::PhantomData }
            .call_Program_ptr((*this).__ptr_);
    }
}

unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_0(p0: *mut __shared_ptr_emplace<RarityState, 288>) {
    __shared_ptr_emplace::<RarityState, 288>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_1(p0: *mut __shared_ptr_emplace<RarityState, 288>) {
    __shared_ptr_emplace::<RarityState, 288>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_2(p0: *mut __shared_ptr_emplace<RarityState, 288>) {
    __shared_ptr_emplace::<RarityState, 288>::__Cr___on_zero_shared_effff(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_3(
    p0: *const __shared_ptr_emplace<RarityState, 288>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_RarityState_a663_VTABLE_4(p0: *mut __shared_ptr_emplace<RarityState, 288>) {
    __shared_ptr_emplace::<RarityState, 288>::__Cr___on_zero_shared_weak_336c3(p0)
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
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<RarityState, 288> {
    #[inline]
    pub unsafe fn ctor_Params_ref(this: *mut Self, __a: allocator<RarityState>, __args: *const RarityState_Params) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_RarityState_a663_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<RarityState>>::construct_RarityState_Params_ref_0(
            allocator::<RarityState> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_effff(this: *mut Self) {
        allocator_traits::<allocator<RarityState>>::destroy_RarityState_0(
            allocator::<RarityState> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl shared_ptr<Program, *mut Program> {
    #[inline]
    pub unsafe fn new_Program_0(__p: *mut Program) -> Self {
        let mut hold = unique_ptr_Program::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Program_ptr_214f>())
                    as *mut __shared_ptr_pointer_Program_ptr_214f,
                __shared_ptr_pointer_Program_ptr_214f::new_Program_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<Program, Program>),
                    rt::zeroed!(allocator<Program>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_Program::release(&raw mut hold);
        this
    }
}

impl shared_ptr<Program, *const Program> {
    #[inline]
    pub unsafe fn op_assign_Program_0(this: *mut Self, __r: shared_ptr<Program, *mut Program>) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_T_407_63fd7(__r)).0, this);
        this
    }
}

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_b5d5(
    __alloc: allocator<RarityState>,
    __args: *const RarityState_Params,
) -> shared_ptr<RarityState, *mut RarityState> {
    rt::local!(guard, __allocation_guard_cfb1);
    __allocation_guard_cfb1::__Cr_ctor_T_usize_52_dbd29::<RarityState>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<RarityState, 288>::ctor_Params_ref(__allocation_guard_cfb1::__get(guard), __alloc, __args);
    let control_block = __allocation_guard_cfb1::__release_ptr(guard);
    shared_ptr::<RarityState, *mut RarityState>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<RarityState, 288>,
    >(__shared_ptr_emplace::<RarityState, 288>::__get_elem(control_block), control_block)
}

pub unsafe fn allocate_shared_RarityState_6c4a(
    __a: allocator<RarityState>,
    __args: *const RarityState_Params,
) -> shared_ptr<RarityState, *mut RarityState> {
    __allocate_shared_impl_b5d5(__a, __args)
}

pub unsafe fn make_shared_RarityState_Params_ref_0(
    __args: *const RarityState_Params,
) -> shared_ptr<RarityState, *mut RarityState> {
    allocate_shared_RarityState_6c4a(rt::zeroed!(allocator<RarityState>), __args)
}

#[inline]
pub unsafe fn op_eq_const_Program_const_Program(
    __x: shared_ptr<Program, *const Program>,
    __y: shared_ptr<Program, *const Program>,
) -> bool {
    __x.get() == __y.get()
}
