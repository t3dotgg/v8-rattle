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
use crate::lib::__memory::allocation_guard::__allocation_guard_7845;
use crate::lib::__memory::allocator::{allocator, allocator_de51};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::pointer_traits_67ed;
use crate::lib::__memory::shared_count::{__shared_weak_count, __shared_weak_count_TYPE_INFO};
use crate::lib::__memory::shared_ptr::{__shared_ptr_emplace, __shared_ptr_emplace_ca6a_vtable, shared_ptr};
use crate::lib::typeinfo::type_info;
use crate::src::torque::implementation_visitor::LocationReference;

unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_0(p0: *mut __shared_ptr_emplace<LocationReference, 528>) {
    __shared_ptr_emplace::<LocationReference, 528>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_1(p0: *mut __shared_ptr_emplace<LocationReference, 528>) {
    __shared_ptr_emplace::<LocationReference, 528>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_2(p0: *mut __shared_ptr_emplace<LocationReference, 528>) {
    __shared_ptr_emplace::<LocationReference, 528>::__Cr___on_zero_shared_16006(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_3(
    p0: *const __shared_ptr_emplace<LocationReference, 528>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_ca6a_VTABLE_4(p0: *mut __shared_ptr_emplace<LocationReference, 528>) {
    __shared_ptr_emplace::<LocationReference, 528>::__Cr___on_zero_shared_weak_2853e(p0)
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
            _of: std::marker::PhantomData,
        },
    },));

pub static __shared_ptr_emplace_ca6a_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"NSt4__Cr20__shared_ptr_emplaceB9sqe240000IN2v88internal6torque17LocationReferenceENS_9allocatorIS4_EEEE",
        __shared_weak_count_TYPE_INFO.p() as *const rt::TypeInfo,
    ));

impl __shared_ptr_emplace<LocationReference, 528> {
    #[inline]
    pub unsafe fn ctor_LocationReference_ref(
        this: *mut Self,
        __a: allocator<LocationReference>,
        __args: *const LocationReference,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);

        (*this).base.base.vptr = &raw const __shared_ptr_emplace_ca6a_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<LocationReference>>::construct_7a63(
            allocator::<LocationReference> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_16006(this: *mut Self) {
        allocator_traits::<allocator<LocationReference>>::destroy_LocationReference_0(
            allocator::<LocationReference> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_weak_2853e(this: *mut Self) {
        let mut tmp: allocator_de51 = allocator_de51::new::<LocationReference>(allocator::<LocationReference> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        allocator_traits::<allocator_de51>::__Cr_deallocate_T_T_usize_80f13(
            &raw mut tmp,
            pointer_traits_67ed::pointer_to(this),
            1,
        );
    }
}

impl shared_ptr<LocationReference, *mut LocationReference> {
    #[inline]
    pub unsafe fn __create_with_control_block_4432(
        __p: *mut LocationReference,
        __cntrl: *mut __shared_ptr_emplace<LocationReference, 528>,
    ) -> Self {
        let mut r: Self = Self::__Cr_new_2f63b();
        let _r = rt::guard(&raw mut r);
        r.__ptr_ = __p;
        r.__cntrl_ = __cntrl as *mut __shared_weak_count;
        core::mem::forget(_r);
        r
    }
}

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_d86c(
    __alloc: allocator<LocationReference>,
    __args: *const LocationReference,
) -> shared_ptr<LocationReference, *mut LocationReference> {
    rt::local!(guard, __allocation_guard_7845);
    __allocation_guard_7845::ctor_allocator_LocationReference(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    let p_1 = __allocation_guard_7845::__get(guard);
    __shared_ptr_emplace::<LocationReference, 528>::ctor_LocationReference_ref(p_1, __alloc, __args);
    let control_block: *mut __shared_ptr_emplace<LocationReference, 528> =
        __allocation_guard_7845::__release_ptr(guard);
    shared_ptr::<LocationReference, *mut LocationReference>::__create_with_control_block_4432(
        __shared_ptr_emplace::<LocationReference, 528>::__get_elem(control_block),
        control_block,
    )
}

pub unsafe fn allocate_shared_5871(
    __a: allocator<LocationReference>,
    __args: *const LocationReference,
) -> shared_ptr<LocationReference, *mut LocationReference> {
    __allocate_shared_impl_d86c(__a, __args)
}

pub unsafe fn make_shared_acff(
    __args: *const LocationReference,
) -> shared_ptr<LocationReference, *mut LocationReference> {
    allocate_shared_5871(rt::zeroed!(allocator<LocationReference>), __args)
}
