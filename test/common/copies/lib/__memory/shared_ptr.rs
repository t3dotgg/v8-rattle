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

use crate::imports::__get_deleter;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::lib::__memory::allocation_guard::{__allocation_guard_8f39, __allocation_guard_92ce, __allocation_guard_abbc};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __shared_ptr_emplace, __shared_ptr_emplace_FuncData_allocator_FuncData_vtable,
    __shared_ptr_emplace_ManagedData_b81a_vtable, __shared_ptr_emplace_ddb2_vtable,
    __shared_ptr_pointer_Expectation_ptr_f419, __shared_ptr_pointer_Expectation_ptr_f419_vtable,
    __shared_ptr_pointer_f09c, __shared_ptr_pointer_f09c_vtable, enable_shared_from_this, shared_ptr,
    shared_ptr___shared_ptr_default_delete,
};
use crate::lib::__memory::unique_ptr::{__Cr_default_delete_b7b17, __Cr_unique_ptr_b9cf3, unique_ptr_Expectation};
use crate::lib::typeinfo::type_info;
use crate::src::wasm::c_api::{FuncData, FuncData_Kind, ManagedData};
use crate::test_::inspector::frontend_channel::FrontendChannelImpl;
use crate::test_::inspector::task_runner::TaskRunner;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_cardinalities::CardinalityInterface;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Expectation;
use crate::third_party::wasm_api::wasm::{FuncType, Store};

unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_0(p0: *mut __shared_ptr_pointer_f09c) {
    __shared_ptr_pointer_f09c::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_1(p0: *mut __shared_ptr_pointer_f09c) {
    __shared_ptr_pointer_f09c::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_2(p0: *mut __shared_ptr_pointer_f09c) {
    __shared_ptr_pointer_f09c::__Cr___on_zero_shared_a139a(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_3(
    p0: *const __shared_ptr_pointer_f09c,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_f09c_VTABLE_4(p0: *mut __shared_ptr_pointer_f09c) {
    __shared_ptr_pointer_f09c::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_f09c_VTABLE: rt::Const<(rt::VTable<__shared_ptr_pointer_f09c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_pointer_f09c_vtable {
            destroy: __shared_ptr_pointer_f09c_VTABLE_0,
            delete: __shared_ptr_pointer_f09c_VTABLE_1,
            __on_zero_shared: __shared_ptr_pointer_f09c_VTABLE_2,
            __get_deleter: __shared_ptr_pointer_f09c_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_pointer_f09c_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_0(
    p0: *mut __shared_ptr_pointer_Expectation_ptr_f419,
) {
    __shared_ptr_pointer_Expectation_ptr_f419::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_1(
    p0: *mut __shared_ptr_pointer_Expectation_ptr_f419,
) {
    __shared_ptr_pointer_Expectation_ptr_f419::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_2(
    p0: *mut __shared_ptr_pointer_Expectation_ptr_f419,
) {
    __shared_ptr_pointer_Expectation_ptr_f419::__Cr___on_zero_shared_97546(p0)
}
unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_3(
    p0: *const __shared_ptr_pointer_Expectation_ptr_f419,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_4(
    p0: *mut __shared_ptr_pointer_Expectation_ptr_f419,
) {
    __shared_ptr_pointer_Expectation_ptr_f419::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_pointer_Expectation_ptr_f419_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_pointer_Expectation_ptr_f419_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_pointer_Expectation_ptr_f419_vtable {
        destroy: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_0,
        delete: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_1,
        __on_zero_shared: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_2,
        __get_deleter: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_pointer_Expectation_ptr_f419_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_pointer_f09c {
    #[inline]
    pub unsafe fn new_CardinalityInterface_ptr(
        __p: *const CardinalityInterface,
        __d: shared_ptr___shared_ptr_default_delete<CardinalityInterface, CardinalityInterface>,
        __a: allocator<CardinalityInterface>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_f09c_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_a139a(this: *mut Self) {
        __Cr_default_delete_b7b17::<CardinalityInterface> { _empty: 0, _of: std::marker::PhantomData }
            .call_CardinalityInterface_ptr((*this).__ptr_);
    }
}

impl __shared_ptr_pointer_Expectation_ptr_f419 {
    #[inline]
    pub unsafe fn new_Expectation_ptr(
        __p: *mut Expectation,
        __d: shared_ptr___shared_ptr_default_delete<Expectation, Expectation>,
        __a: allocator<Expectation>,
    ) -> Self {
        let mut this = Self { base: __shared_weak_count::new(0), __ptr_: __p, _of: std::marker::PhantomData };
        this.base.base.vptr = &raw const __shared_ptr_pointer_Expectation_ptr_f419_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_97546(this: *mut Self) {
        __Cr_default_delete_b7b17::<Expectation> { _empty: 0, _of: std::marker::PhantomData }
            .call_Expectation_ptr((*this).__ptr_);
    }
}

unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_0(p0: *mut __shared_ptr_emplace<FrontendChannelImpl, 48>) {
    __shared_ptr_emplace::<FrontendChannelImpl, 48>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_1(p0: *mut __shared_ptr_emplace<FrontendChannelImpl, 48>) {
    __shared_ptr_emplace::<FrontendChannelImpl, 48>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_2(p0: *mut __shared_ptr_emplace<FrontendChannelImpl, 48>) {
    __shared_ptr_emplace::<FrontendChannelImpl, 48>::__Cr___on_zero_shared_16701(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_3(
    p0: *const __shared_ptr_emplace<FrontendChannelImpl, 48>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_ddb2_VTABLE_4(p0: *mut __shared_ptr_emplace<FrontendChannelImpl, 48>) {
    __shared_ptr_emplace::<FrontendChannelImpl, 48>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_ddb2_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_ddb2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_ddb2_vtable {
            destroy: __shared_ptr_emplace_ddb2_VTABLE_0,
            delete: __shared_ptr_emplace_ddb2_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_ddb2_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_ddb2_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_ddb2_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_0(
    p0: *mut __shared_ptr_emplace<FuncData, 48>,
) {
    __shared_ptr_emplace::<FuncData, 48>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_1(
    p0: *mut __shared_ptr_emplace<FuncData, 48>,
) {
    __shared_ptr_emplace::<FuncData, 48>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_2(
    p0: *mut __shared_ptr_emplace<FuncData, 48>,
) {
    __shared_ptr_emplace::<FuncData, 48>::__Cr___on_zero_shared_1a3f6(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_3(
    p0: *const __shared_ptr_emplace<FuncData, 48>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_4(
    p0: *mut __shared_ptr_emplace<FuncData, 48>,
) {
    __shared_ptr_emplace::<FuncData, 48>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_FuncData_allocator_FuncData_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_FuncData_allocator_FuncData_vtable {
        destroy: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_0,
        delete: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_0(p0: *mut __shared_ptr_emplace<ManagedData, 16>) {
    __shared_ptr_emplace::<ManagedData, 16>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_1(p0: *mut __shared_ptr_emplace<ManagedData, 16>) {
    __shared_ptr_emplace::<ManagedData, 16>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_2(p0: *mut __shared_ptr_emplace<ManagedData, 16>) {
    __shared_ptr_emplace::<ManagedData, 16>::__Cr___on_zero_shared_971ec(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_3(
    p0: *const __shared_ptr_emplace<ManagedData, 16>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_ManagedData_b81a_VTABLE_4(p0: *mut __shared_ptr_emplace<ManagedData, 16>) {
    __shared_ptr_emplace::<ManagedData, 16>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_ManagedData_b81a_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_ManagedData_b81a_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_ManagedData_b81a_vtable {
        destroy: __shared_ptr_emplace_ManagedData_b81a_VTABLE_0,
        delete: __shared_ptr_emplace_ManagedData_b81a_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_ManagedData_b81a_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_ManagedData_b81a_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_ManagedData_b81a_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<FrontendChannelImpl, 48> {
    #[inline]
    pub unsafe fn ctor_TaskRunner_ptr_3f4e(
        this: *mut Self,
        __a: allocator<FrontendChannelImpl>,
        __args: *mut TaskRunner,
        __args_3: i32,
        __args_4: *mut Isolate,
        __args_5: Local<Function>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_ddb2_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<FrontendChannelImpl>>::construct_d74e(
            allocator::<FrontendChannelImpl> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
            __args_5,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_16701(this: *mut Self) {
        allocator_traits::<allocator<FrontendChannelImpl>>::destroy_FrontendChannelImpl_0(
            allocator::<FrontendChannelImpl> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<FuncData, 48> {
    #[inline]
    pub unsafe fn ctor_Store_ptr_ref_ef33(
        this: *mut Self,
        __a: allocator<FuncData>,
        __args: *mut Store,
        __args_3: *const FuncType,
        __args_4: FuncData_Kind,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_FuncData_allocator_FuncData_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<FuncData>>::construct_FuncData_6498(
            allocator::<FuncData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
            __args_4,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_1a3f6(this: *mut Self) {
        allocator_traits::<allocator<FuncData>>::destroy_FuncData_0(
            allocator::<FuncData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<ManagedData, 16> {
    #[inline]
    pub unsafe fn ctor_void_ptr_ref_fn_ref(
        this: *mut Self,
        __a: allocator<ManagedData>,
        __args: *mut rt::c_void,
        __args_3: Option<unsafe fn(*mut rt::c_void)>,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_ManagedData_b81a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ManagedData>>::construct_ManagedData_c52d(
            allocator::<ManagedData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_971ec(this: *mut Self) {
        allocator_traits::<allocator<ManagedData>>::destroy_ManagedData_0(
            allocator::<ManagedData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl shared_ptr<CardinalityInterface, *const CardinalityInterface> {
    #[inline]
    pub unsafe fn new_const_CardinalityInterface_0(__p: *const CardinalityInterface) -> Self {
        let mut hold = __Cr_unique_ptr_b9cf3::<CardinalityInterface>::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_f09c>()) as *mut __shared_ptr_pointer_f09c,
                __shared_ptr_pointer_f09c::new_CardinalityInterface_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<CardinalityInterface, CardinalityInterface>),
                    rt::zeroed!(allocator<CardinalityInterface>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        __Cr_unique_ptr_b9cf3::<CardinalityInterface>::release(&raw mut hold);
        this
    }
}

impl shared_ptr<Expectation, *mut Expectation> {
    #[inline]
    pub unsafe fn new_Expectation_0(__p: *mut Expectation) -> Self {
        let mut hold = unique_ptr_Expectation::new_165(__p);
        let _hold = rt::guard(&raw mut hold);
        let this = Self {
            __ptr_: __p,
            __cntrl_: rt::new_at(
                rt::operator_new(size_of::<__shared_ptr_pointer_Expectation_ptr_f419>())
                    as *mut __shared_ptr_pointer_Expectation_ptr_f419,
                __shared_ptr_pointer_Expectation_ptr_f419::new_Expectation_ptr(
                    __p,
                    rt::zeroed!(shared_ptr___shared_ptr_default_delete<Expectation, Expectation>),
                    rt::zeroed!(allocator<Expectation>),
                ),
            ) as *mut __shared_weak_count,
            _of: std::marker::PhantomData,
        };
        unique_ptr_Expectation::release(&raw mut hold);
        this
    }
}

impl shared_ptr<FrontendChannelImpl, *mut FrontendChannelImpl> {
    #[inline]
    pub unsafe fn __create_with_control_block_6ae3(
        __p: *mut FrontendChannelImpl,
        __cntrl: *mut __shared_ptr_emplace<FrontendChannelImpl, 48>,
    ) -> Self {
        let mut r = Self::__Cr_new_2f63b();
        let _r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        Self::__enable_weak_this(
            &raw mut r,
            if r.__ptr_.is_null() {
                std::ptr::null_mut::<enable_shared_from_this<FrontendChannelImpl>>()
            } else {
                &raw mut (*r.__ptr_).base_enable_shared_from_this_FrontendChannelImpl
            },
            r.__ptr_,
        );
        core::mem::forget(_r);
        r
    }
}

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_3fb8(
    __alloc: allocator<FrontendChannelImpl>,
    __args: *mut TaskRunner,
    __args_3: i32,
    __args_4: *mut Isolate,
    __args_5: Local<Function>,
) -> shared_ptr<FrontendChannelImpl, *mut FrontendChannelImpl> {
    rt::local!(guard, __allocation_guard_92ce);
    __allocation_guard_92ce::__Cr_ctor_T_usize_52_dbd29::<FrontendChannelImpl>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<FrontendChannelImpl, 48>::ctor_TaskRunner_ptr_3f4e(
        __allocation_guard_92ce::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
        __args_5,
    );
    let control_block = __allocation_guard_92ce::__release_ptr(guard);
    shared_ptr::<FrontendChannelImpl, *mut FrontendChannelImpl>::__create_with_control_block_6ae3(
        __shared_ptr_emplace::<FrontendChannelImpl, 48>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn __allocate_shared_impl_8998(
    __alloc: allocator<FuncData>,
    __args: *mut Store,
    __args_3: *const FuncType,
    __args_4: FuncData_Kind,
) -> shared_ptr<FuncData, *mut FuncData> {
    rt::local!(guard, __allocation_guard_abbc);
    __allocation_guard_abbc::__Cr_ctor_T_usize_52_dbd29::<FuncData>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<FuncData, 48>::ctor_Store_ptr_ref_ef33(
        __allocation_guard_abbc::__get(guard),
        __alloc,
        __args,
        __args_3,
        __args_4,
    );
    let control_block = __allocation_guard_abbc::__release_ptr(guard);
    shared_ptr::<FuncData, *mut FuncData>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<FuncData, 48>,
    >(__shared_ptr_emplace::<FuncData, 48>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_5c6f(
    __alloc: allocator<ManagedData>,
    __args: *mut rt::c_void,
    __args_3: Option<unsafe fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData, *mut ManagedData> {
    rt::local!(guard, __allocation_guard_8f39);
    __allocation_guard_8f39::__Cr_ctor_T_usize_52_dbd29::<ManagedData>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<ManagedData, 16>::ctor_void_ptr_ref_fn_ref(
        __allocation_guard_8f39::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_8f39::__release_ptr(guard);
    shared_ptr::<ManagedData, *mut ManagedData>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<ManagedData, 16>,
    >(__shared_ptr_emplace::<ManagedData, 16>::__get_elem(control_block), control_block)
}

pub unsafe fn allocate_shared_acee(
    __a: allocator<FrontendChannelImpl>,
    __args: *mut TaskRunner,
    __args_3: i32,
    __args_4: *mut Isolate,
    __args_5: Local<Function>,
) -> shared_ptr<FrontendChannelImpl, *mut FrontendChannelImpl> {
    __allocate_shared_impl_3fb8(__a, __args, __args_3, __args_4, __args_5)
}

pub unsafe fn allocate_shared_FuncData_a6fe(
    __a: allocator<FuncData>,
    __args: *mut Store,
    __args_3: *const FuncType,
    __args_4: FuncData_Kind,
) -> shared_ptr<FuncData, *mut FuncData> {
    __allocate_shared_impl_8998(__a, __args, __args_3, __args_4)
}

pub unsafe fn allocate_shared_ManagedData_e02a(
    __a: allocator<ManagedData>,
    __args: *mut rt::c_void,
    __args_3: Option<unsafe fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData, *mut ManagedData> {
    __allocate_shared_impl_5c6f(__a, __args, __args_3)
}

pub unsafe fn make_shared_e741(
    __args: *mut TaskRunner,
    __args_2: i32,
    __args_3: *mut Isolate,
    __args_4: Local<Function>,
) -> shared_ptr<FrontendChannelImpl, *mut FrontendChannelImpl> {
    allocate_shared_acee(rt::zeroed!(allocator<FrontendChannelImpl>), __args, __args_2, __args_3, __args_4)
}

pub unsafe fn make_shared_FuncData_2bcc(
    __args: *mut Store,
    __args_2: *const FuncType,
    __args_3: FuncData_Kind,
) -> shared_ptr<FuncData, *mut FuncData> {
    allocate_shared_FuncData_a6fe(rt::zeroed!(allocator<FuncData>), __args, __args_2, __args_3)
}

pub unsafe fn make_shared_ManagedData_6e50(
    __args: *mut rt::c_void,
    __args_2: Option<unsafe fn(*mut rt::c_void)>,
) -> shared_ptr<ManagedData, *mut ManagedData> {
    allocate_shared_ManagedData_e02a(rt::zeroed!(allocator<ManagedData>), __args, __args_2)
}
