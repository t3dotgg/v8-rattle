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
use crate::lib::__memory::shared_count::{__shared_weak_count, __shared_weak_count_TYPE_INFO};
use crate::lib::typeinfo::type_info;
use crate::src::torque::copies::lib::__memory::allocation_guard::__allocation_guard_7845;
use crate::src::torque::copies::lib::__memory::allocator::{allocator_LocationReference, allocator_de51};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_133e, allocator_traits_allocator_LocationReference,
};
use crate::src::torque::copies::lib::__memory::pointer_traits::{__to_address_8d33, pointer_traits_67ed};
use crate::src::torque::copies::lib::__utility::swap::{swap___shared_weak_count_ptr, swap_const_LocationReference_ptr};
use crate::src::torque::implementation_visitor::LocationReference;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_ca6a {
    pub base: __shared_weak_count,
    pub __buffer_: [i8; 528],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __shared_ptr_emplace_ca6a_vtable {
    pub destroy: unsafe extern "C" fn(*mut __shared_ptr_emplace_ca6a),
    pub delete: unsafe extern "C" fn(*mut __shared_ptr_emplace_ca6a),
    pub __on_zero_shared: unsafe extern "C" fn(*mut __shared_ptr_emplace_ca6a),
    pub __get_deleter: unsafe extern "C" fn(*const __shared_ptr_emplace_ca6a, *const type_info) -> *const rt::c_void,
    pub __on_zero_shared_weak: unsafe extern "C" fn(*mut __shared_ptr_emplace_ca6a),
}

unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_0(p0: *mut __shared_ptr_emplace_ca6a) {
    __shared_ptr_emplace_ca6a::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_1(p0: *mut __shared_ptr_emplace_ca6a) {
    __shared_ptr_emplace_ca6a::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_2(p0: *mut __shared_ptr_emplace_ca6a) {
    __shared_ptr_emplace_ca6a::__on_zero_shared(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_3(
    p0: *const __shared_ptr_emplace_ca6a,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_4(p0: *mut __shared_ptr_emplace_ca6a) {
    __shared_ptr_emplace_ca6a::__on_zero_shared_weak(p0)
}
pub static __shared_ptr_emplace_ca6a_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_ca6a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: __shared_ptr_emplace_ca6a_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: __shared_ptr_emplace_ca6a_vtable {
            destroy: __shared_ptr_emplace_ca6a_VTABLE_0,
            delete: __shared_ptr_emplace_ca6a_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_ca6a_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_ca6a_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_ca6a_VTABLE_4,
        },
    },));

impl __shared_ptr_emplace_ca6a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_ae4bc(this as *mut __shared_weak_count); }
}

pub static __shared_ptr_emplace_ca6a_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"NSt4__Cr20__shared_ptr_emplaceB9sqe240000IN2v88internal6torque17LocationReferenceENS_9allocatorIS4_EEEE",
        __shared_weak_count_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

impl __shared_ptr_emplace_ca6a {
    #[inline]
    pub unsafe fn ctor_LocationReference_ref(
        this: *mut Self,
        __a: allocator_LocationReference,
        __args: *const LocationReference,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_ca6a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits_allocator_LocationReference::construct_7a63(
            *(this as *mut allocator_LocationReference),
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __get_elem(this: *mut Self) -> *mut LocationReference {
        &raw mut (*this).__buffer_ as *mut LocationReference
    }

    #[inline]
    pub unsafe fn __on_zero_shared(this: *mut Self) {
        allocator_traits_allocator_LocationReference::destroy_LocationReference_0(
            *(this as *mut allocator_LocationReference),
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __on_zero_shared_weak(this: *mut Self) {
        let mut tmp = allocator_de51::new_LocationReference(*(this as *mut allocator_LocationReference));
        allocator_traits_133e::deallocate(&raw mut tmp, pointer_traits_67ed::pointer_to(this), 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_const_LocationReference {
    pub __ptr_: *const LocationReference,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_const_LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_const_LocationReference) { shared_ptr_const_LocationReference::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct shared_ptr_LocationReference {
    pub __ptr_: *mut LocationReference,
    pub __cntrl_: *mut __shared_weak_count,
}

impl rt::Destroy for shared_ptr_LocationReference {
    #[inline(always)]
    unsafe fn destroy(this: *mut shared_ptr_LocationReference) { shared_ptr_LocationReference::dtor(this) }
}

impl shared_ptr_const_LocationReference {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __ptr_: std::ptr::null::<LocationReference>(), __cntrl_: std::ptr::null_mut::<__shared_weak_count>() }
    }
}

impl shared_ptr_LocationReference {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __ptr_: std::ptr::null_mut::<LocationReference>(),
            __cntrl_: std::ptr::null_mut::<__shared_weak_count>(),
        }
    }
}

impl shared_ptr_const_LocationReference {
    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_LocationReference_ref_caf41(__r: Self) -> Self {
        let this = Self { __ptr_: __r.__ptr_, __cntrl_: __r.__cntrl_ };
        if !this.__cntrl_.is_null() {
            __shared_weak_count::__add_shared(this.__cntrl_);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_shared_ptr_const_LocationReference_ref_dcd30(__r: *mut Self) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null::<LocationReference>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }

    #[inline]
    pub unsafe fn new_LocationReference_0(__r: *mut shared_ptr_LocationReference) -> Self {
        let this = Self { __ptr_: (*__r).__ptr_, __cntrl_: (*__r).__cntrl_ };
        (*__r).__ptr_ = std::ptr::null_mut::<LocationReference>();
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

impl shared_ptr_LocationReference {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__cntrl_.is_null() {
            __shared_weak_count::__release_shared((*this).__cntrl_);
        }
    }
}

impl shared_ptr_const_LocationReference {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __r: *mut Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_shared_ptr_const_LocationReference_ref_dcd30(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn op_assign_LocationReference_0(this: *mut Self, __r: *mut shared_ptr_LocationReference) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_LocationReference_0(__r)).0, this);
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __r: *mut Self) {
        swap_const_LocationReference_ptr(&raw mut (*this).__ptr_, &raw mut (*__r).__ptr_);
        swap___shared_weak_count_ptr(&raw mut (*this).__cntrl_, &raw mut (*__r).__cntrl_);
    }

    #[inline]
    pub unsafe fn get(self) -> *const LocationReference { self.__ptr_ }

    #[inline]
    pub unsafe fn op_deref(self) -> *const LocationReference { self.__ptr_ }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { !self.get().is_null() }
}

impl shared_ptr_LocationReference {
    #[inline]
    pub unsafe fn __create_with_control_block_4432(
        __p: *mut LocationReference,
        __cntrl: *mut __shared_ptr_emplace_ca6a,
    ) -> Self {
        let mut r = Self::new();
        let ___r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        ___r.forget();
        r
    }
}

pub unsafe fn __allocate_shared_impl_d86c(
    __alloc: *const allocator_LocationReference,
    __args: *const LocationReference,
) -> shared_ptr_LocationReference {
    let mut guard = rt::room!(__allocation_guard_7845);
    __allocation_guard_7845::ctor_allocator_LocationReference(&raw mut guard, *__alloc, 1);
    let ___guard = rt::guard(&raw mut guard);
    let p_1 = __allocation_guard_7845::__get(&raw const guard);
    __shared_ptr_emplace_ca6a::ctor_LocationReference_ref(p_1, *__alloc, __args);
    p_1;
    let control_block = __allocation_guard_7845::__release_ptr(&raw mut guard);
    shared_ptr_LocationReference::__create_with_control_block_4432(
        __shared_ptr_emplace_ca6a::__get_elem(control_block),
        __to_address_8d33(control_block),
    )
}

pub unsafe fn allocate_shared_5871(
    __a: allocator_LocationReference,
    __args: *const LocationReference,
) -> shared_ptr_LocationReference {
    __allocate_shared_impl_d86c(&{ __a }, __args)
}

pub unsafe fn make_shared_acff(__args: *const LocationReference) -> shared_ptr_LocationReference {
    allocate_shared_5871(rt::zeroed!(allocator_LocationReference), __args)
}

#[inline]
pub unsafe fn op_eq_const_LocationReference(__x: shared_ptr_const_LocationReference, p2: *mut rt::c_void) -> bool {
    !__x.to_bool()
}
