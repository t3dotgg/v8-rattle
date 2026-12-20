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
use crate::include::v8_isolate::Isolate;
use crate::include::v8_platform::TaskRunner;
use crate::lib::__memory::allocation_guard::{
    __allocation_guard_0420, __allocation_guard_3527, __allocation_guard_5d59, __allocation_guard_7c30,
    __allocation_guard_b117,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::pointer_traits;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __shared_ptr_emplace, __shared_ptr_emplace_53f5_vtable, __shared_ptr_emplace_9352_vtable,
    __shared_ptr_emplace_AsyncHooksWrap_2d72_vtable, __shared_ptr_emplace_Worker_allocator_Worker_vtable,
    __shared_ptr_emplace_vtable, shared_ptr,
};
use crate::lib::typeinfo::type_info;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{ModuleEmbedderData, PAInSandboxAllocator, Worker};
use crate::src::d8::d8_platforms::{DelayedTasksPlatform, DelayedTasksPlatform_DelayedTaskRunner};
use crate::src::sandbox::sandbox::Sandbox;

unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_0(p0: *mut __shared_ptr_emplace<ModuleEmbedderData, 176>) {
    __shared_ptr_emplace::<ModuleEmbedderData, 176>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_1(p0: *mut __shared_ptr_emplace<ModuleEmbedderData, 176>) {
    __shared_ptr_emplace::<ModuleEmbedderData, 176>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_2(p0: *mut __shared_ptr_emplace<ModuleEmbedderData, 176>) {
    __shared_ptr_emplace::<ModuleEmbedderData, 176>::__Cr___on_zero_shared_5f639(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_3(
    p0: *const __shared_ptr_emplace<ModuleEmbedderData, 176>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_53f5_VTABLE_4(p0: *mut __shared_ptr_emplace<ModuleEmbedderData, 176>) {
    __shared_ptr_emplace::<ModuleEmbedderData, 176>::__Cr___on_zero_shared_weak_336c3(p0)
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
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_0(
    p0: *mut __shared_ptr_emplace<AsyncHooksWrap, 48>,
) {
    __shared_ptr_emplace::<AsyncHooksWrap, 48>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_1(
    p0: *mut __shared_ptr_emplace<AsyncHooksWrap, 48>,
) {
    __shared_ptr_emplace::<AsyncHooksWrap, 48>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_2(
    p0: *mut __shared_ptr_emplace<AsyncHooksWrap, 48>,
) {
    __shared_ptr_emplace::<AsyncHooksWrap, 48>::__Cr___on_zero_shared_2ceea(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_3(
    p0: *const __shared_ptr_emplace<AsyncHooksWrap, 48>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE_4(
    p0: *mut __shared_ptr_emplace<AsyncHooksWrap, 48>,
) {
    __shared_ptr_emplace::<AsyncHooksWrap, 48>::__Cr___on_zero_shared_weak_336c3(p0)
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
        _of: std::marker::PhantomData,
    },
},));

unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_0(
    p0: *mut __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>,
) {
    __shared_ptr_emplace::<DelayedTasksPlatform_DelayedTaskRunner, 32>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_1(
    p0: *mut __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>,
) {
    __shared_ptr_emplace::<DelayedTasksPlatform_DelayedTaskRunner, 32>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_2(
    p0: *mut __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>,
) {
    __shared_ptr_emplace::<DelayedTasksPlatform_DelayedTaskRunner, 32>::__Cr___on_zero_shared_c4362(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_3(
    p0: *const __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_9352_VTABLE_4(
    p0: *mut __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>,
) {
    __shared_ptr_emplace::<DelayedTasksPlatform_DelayedTaskRunner, 32>::__Cr___on_zero_shared_weak_336c3(p0)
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
            _of: std::marker::PhantomData,
        },
    },));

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
pub static __shared_ptr_emplace_1142_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_vtable<PAInSandboxAllocator, __shared_ptr_emplace_1142>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_vtable::<PAInSandboxAllocator, __shared_ptr_emplace_1142> {
        destroy: __shared_ptr_emplace_1142_VTABLE_0,
        delete: __shared_ptr_emplace_1142_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_1142_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_1142_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_1142_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace_1142 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }

    #[inline]
    pub unsafe fn ctor_Sandbox_ptr(this: *mut Self, __a: allocator<PAInSandboxAllocator>, __args: *mut Sandbox) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_1142_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<PAInSandboxAllocator>>::construct_aca4(
            allocator::<PAInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut PAInSandboxAllocator {
        &raw mut (*this).__buffer_ as *mut PAInSandboxAllocator
    }

    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits::<allocator<PAInSandboxAllocator>>::destroy_PAInSandboxAllocator_0(
            allocator::<PAInSandboxAllocator> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator::<Self>::new::<PAInSandboxAllocator>(allocator::<PAInSandboxAllocator> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        allocator_traits::<allocator<Self>>::__Cr_deallocate_T_T_usize_3a201(
            &raw mut tmp,
            pointer_traits::<*mut Self>::pointer_to(this),
            1,
        );
    }
}

unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_0(p0: *mut __shared_ptr_emplace<Worker, 208>) {
    __shared_ptr_emplace::<Worker, 208>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_1(p0: *mut __shared_ptr_emplace<Worker, 208>) {
    __shared_ptr_emplace::<Worker, 208>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_2(p0: *mut __shared_ptr_emplace<Worker, 208>) {
    __shared_ptr_emplace::<Worker, 208>::__Cr___on_zero_shared_d7f07(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_3(
    p0: *const __shared_ptr_emplace<Worker, 208>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_Worker_allocator_Worker_VTABLE_4(p0: *mut __shared_ptr_emplace<Worker, 208>) {
    __shared_ptr_emplace::<Worker, 208>::__Cr___on_zero_shared_weak_336c3(p0)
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
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<ModuleEmbedderData, 176> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_allocator_ModuleEmbedderData(
        this: *mut Self,
        __a: allocator<ModuleEmbedderData>,
        __args: *mut Isolate,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_53f5_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<ModuleEmbedderData>>::construct_ModuleEmbedderData_Isolate_ptr_0(
            allocator::<ModuleEmbedderData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_5f639(this: *mut Self) {
        allocator_traits::<allocator<ModuleEmbedderData>>::destroy_ModuleEmbedderData_0(
            allocator::<ModuleEmbedderData> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<AsyncHooksWrap, 48> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_allocator_AsyncHooksWrap(
        this: *mut Self,
        __a: allocator<AsyncHooksWrap>,
        __args: *mut Isolate,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_AsyncHooksWrap_2d72_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<AsyncHooksWrap>>::construct_AsyncHooksWrap_Isolate_ptr_ref_0(
            allocator::<AsyncHooksWrap> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_2ceea(this: *mut Self) {
        allocator_traits::<allocator<AsyncHooksWrap>>::destroy_AsyncHooksWrap_0(
            allocator::<AsyncHooksWrap> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32> {
    #[inline]
    pub unsafe fn ctor_49b0(
        this: *mut Self,
        __a: allocator<DelayedTasksPlatform_DelayedTaskRunner>,
        __args: shared_ptr<TaskRunner, *mut TaskRunner>,
        __args_3: *mut *mut DelayedTasksPlatform,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_9352_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<DelayedTasksPlatform_DelayedTaskRunner>>::construct_424a(
            allocator::<DelayedTasksPlatform_DelayedTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_c4362(this: *mut Self) {
        allocator_traits::<allocator<DelayedTasksPlatform_DelayedTaskRunner>>::destroy_DelayedTaskRunner_0(
            allocator::<DelayedTasksPlatform_DelayedTaskRunner> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<Worker, 208> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_i8_ptr(
        this: *mut Self,
        __a: allocator<Worker>,
        __args: *mut Isolate,
        __args_3: *mut i8,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr =
            &raw const __shared_ptr_emplace_Worker_allocator_Worker_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<Worker>>::construct_Worker_Isolate_ptr_ref_i8_ptr_0(
            allocator::<Worker> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_d7f07(this: *mut Self) {
        allocator_traits::<allocator<Worker>>::destroy_Worker_0(
            allocator::<Worker> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_d551(
    __alloc: allocator<ModuleEmbedderData>,
    __args: *mut Isolate,
) -> shared_ptr<ModuleEmbedderData, *mut ModuleEmbedderData> {
    rt::local!(guard, __allocation_guard_5d59);
    __allocation_guard_5d59::__Cr_ctor_T_usize_52_dbd29::<ModuleEmbedderData>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<ModuleEmbedderData, 176>::ctor_Isolate_ptr_allocator_ModuleEmbedderData(
        __allocation_guard_5d59::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_5d59::__release_ptr(guard);
    shared_ptr::<ModuleEmbedderData, *mut ModuleEmbedderData>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<ModuleEmbedderData, 176>,
    >(__shared_ptr_emplace::<ModuleEmbedderData, 176>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_e44d(
    __alloc: allocator<AsyncHooksWrap>,
    __args: *mut Isolate,
) -> shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap> {
    rt::local!(guard, __allocation_guard_b117);
    __allocation_guard_b117::__Cr_ctor_T_usize_52_dbd29::<AsyncHooksWrap>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<AsyncHooksWrap, 48>::ctor_Isolate_ptr_ref_allocator_AsyncHooksWrap(
        __allocation_guard_b117::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_b117::__release_ptr(guard);
    shared_ptr::<AsyncHooksWrap, *mut AsyncHooksWrap>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<AsyncHooksWrap, 48>,
    >(__shared_ptr_emplace::<AsyncHooksWrap, 48>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_9b54(
    __alloc: allocator<DelayedTasksPlatform_DelayedTaskRunner>,
    __args: shared_ptr<TaskRunner, *mut TaskRunner>,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> shared_ptr<DelayedTasksPlatform_DelayedTaskRunner, *mut DelayedTasksPlatform_DelayedTaskRunner> {
    rt::local!(guard, __allocation_guard_7c30);
    __allocation_guard_7c30::__Cr_ctor_T_usize_52_dbd29::<DelayedTasksPlatform_DelayedTaskRunner>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<DelayedTasksPlatform_DelayedTaskRunner, 32>::ctor_49b0(
        __allocation_guard_7c30::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_7c30::__release_ptr(guard);
    shared_ptr::<DelayedTasksPlatform_DelayedTaskRunner, *mut DelayedTasksPlatform_DelayedTaskRunner>::__Cr___create_with_control_block_T_T_590_d1c05::<__shared_ptr_emplace<DelayedTasksPlatform_DelayedTaskRunner, 32>>(__shared_ptr_emplace::<DelayedTasksPlatform_DelayedTaskRunner, 32>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_214c(
    __alloc: allocator<PAInSandboxAllocator>,
    __args: *mut Sandbox,
) -> shared_ptr<PAInSandboxAllocator, *mut PAInSandboxAllocator> {
    rt::local!(guard, __allocation_guard_0420);
    __allocation_guard_0420::__Cr_ctor_T_usize_52_dbd29::<PAInSandboxAllocator>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace_1142::ctor_Sandbox_ptr(__allocation_guard_0420::__get(guard), __alloc, __args);
    let control_block = __allocation_guard_0420::__release_ptr(guard);
    shared_ptr::<PAInSandboxAllocator, *mut PAInSandboxAllocator>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace_1142,
    >(__shared_ptr_emplace_1142::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_0429(
    __alloc: allocator<Worker>,
    __args: *mut Isolate,
    __args_3: *mut i8,
) -> shared_ptr<Worker, *mut Worker> {
    rt::local!(guard, __allocation_guard_3527);
    __allocation_guard_3527::__Cr_ctor_T_usize_52_dbd29::<Worker>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<Worker, 208>::ctor_Isolate_ptr_ref_i8_ptr(
        __allocation_guard_3527::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_3527::__release_ptr(guard);
    shared_ptr::<Worker, *mut Worker>::__Cr___create_with_control_block_T_T_590_df481::<208>(
        __shared_ptr_emplace::<Worker, 208>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared_abbb(
    __a: allocator<ModuleEmbedderData>,
    __args: *mut Isolate,
) -> shared_ptr<ModuleEmbedderData, *mut ModuleEmbedderData> {
    __allocate_shared_impl_d551(__a, __args)
}

pub unsafe fn allocate_shared_AsyncHooksWrap_e0eb(
    __a: allocator<AsyncHooksWrap>,
    __args: *mut Isolate,
) -> shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap> {
    __allocate_shared_impl_e44d(__a, __args)
}

pub unsafe fn allocate_shared_5975(
    __a: allocator<DelayedTasksPlatform_DelayedTaskRunner>,
    __args: shared_ptr<TaskRunner, *mut TaskRunner>,
    __args_3: *mut *mut DelayedTasksPlatform,
) -> shared_ptr<DelayedTasksPlatform_DelayedTaskRunner, *mut DelayedTasksPlatform_DelayedTaskRunner> {
    __allocate_shared_impl_9b54(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_66b5(
    __a: allocator<PAInSandboxAllocator>,
    __args: *mut Sandbox,
) -> shared_ptr<PAInSandboxAllocator, *mut PAInSandboxAllocator> {
    __allocate_shared_impl_214c(__a, __args)
}

pub unsafe fn allocate_shared_Worker_c156(
    __a: allocator<Worker>,
    __args: *mut Isolate,
    __args_3: *mut i8,
) -> shared_ptr<Worker, *mut Worker> {
    __allocate_shared_impl_0429(__a, __args, __args_3)
}

pub unsafe fn make_shared_ModuleEmbedderData_Isolate_ptr_0(
    __args: *mut Isolate,
) -> shared_ptr<ModuleEmbedderData, *mut ModuleEmbedderData> {
    allocate_shared_abbb(rt::zeroed!(allocator<ModuleEmbedderData>), __args)
}

pub unsafe fn make_shared_AsyncHooksWrap_Isolate_ptr_ref_0(
    __args: *mut Isolate,
) -> shared_ptr<AsyncHooksWrap, *mut AsyncHooksWrap> {
    allocate_shared_AsyncHooksWrap_e0eb(rt::zeroed!(allocator<AsyncHooksWrap>), __args)
}

pub unsafe fn make_shared_9017(
    __args: shared_ptr<TaskRunner, *mut TaskRunner>,
    __args_2: *mut *mut DelayedTasksPlatform,
) -> shared_ptr<DelayedTasksPlatform_DelayedTaskRunner, *mut DelayedTasksPlatform_DelayedTaskRunner> {
    allocate_shared_5975(rt::zeroed!(allocator<DelayedTasksPlatform_DelayedTaskRunner>), __args, __args_2)
}

pub unsafe fn make_shared_ca0d(__args: *mut Sandbox) -> shared_ptr<PAInSandboxAllocator, *mut PAInSandboxAllocator> {
    allocate_shared_66b5(rt::zeroed!(allocator<PAInSandboxAllocator>), __args)
}

pub unsafe fn make_shared_Worker_Isolate_ptr_ref_i8_ptr_0(
    __args: *mut Isolate,
    __args_2: *mut i8,
) -> shared_ptr<Worker, *mut Worker> {
    allocate_shared_Worker_c156(rt::zeroed!(allocator<Worker>), __args, __args_2)
}
