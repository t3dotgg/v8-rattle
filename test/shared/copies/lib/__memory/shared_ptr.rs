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
use crate::include::cppgc::platform::Platform;
use crate::lib::__memory::allocation_guard::__allocation_guard_f11e;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{__shared_ptr_emplace, __shared_ptr_emplace_TestPlatform_38ed_vtable, shared_ptr};
use crate::lib::typeinfo::type_info;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;

unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_0(p0: *mut __shared_ptr_emplace<TestPlatform, 24>) {
    __shared_ptr_emplace::<TestPlatform, 24>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_1(p0: *mut __shared_ptr_emplace<TestPlatform, 24>) {
    __shared_ptr_emplace::<TestPlatform, 24>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_2(p0: *mut __shared_ptr_emplace<TestPlatform, 24>) {
    __shared_ptr_emplace::<TestPlatform, 24>::__Cr___on_zero_shared_566f7(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_3(
    p0: *const __shared_ptr_emplace<TestPlatform, 24>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestPlatform_38ed_VTABLE_4(p0: *mut __shared_ptr_emplace<TestPlatform, 24>) {
    __shared_ptr_emplace::<TestPlatform, 24>::__Cr___on_zero_shared_weak_336c3(p0)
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
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<TestPlatform, 24> {
    #[inline]
    pub unsafe fn ctor_allocator_TestPlatform(this: *mut Self, __a: allocator<TestPlatform>) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestPlatform_38ed_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<TestPlatform>>::construct_TestPlatform_0(
            allocator::<TestPlatform> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_566f7(this: *mut Self) {
        allocator_traits::<allocator<TestPlatform>>::destroy_TestPlatform_0(
            allocator::<TestPlatform> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl shared_ptr<Platform, *mut Platform> {
    #[inline]
    pub unsafe fn new_TestPlatform_0_418(__r: *mut shared_ptr<TestPlatform, *mut TestPlatform>) -> Self {
        let this = Self {
            __ptr_: &raw mut (*(*__r).__ptr_).base.base,
            __cntrl_: (*__r).__cntrl_,
            _of: std::marker::PhantomData,
        };
        (*__r).__ptr_ = std::ptr::null_mut::<TestPlatform>();
        (*__r).__cntrl_ = std::ptr::null_mut::<__shared_weak_count>();
        this
    }
}

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_ebb8(
    __alloc: allocator<TestPlatform>,
) -> shared_ptr<TestPlatform, *mut TestPlatform> {
    rt::local!(guard, __allocation_guard_f11e);
    __allocation_guard_f11e::__Cr_ctor_T_usize_52_dbd29::<TestPlatform>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<TestPlatform, 24>::ctor_allocator_TestPlatform(
        __allocation_guard_f11e::__get(guard),
        __alloc,
    );
    let control_block = __allocation_guard_f11e::__release_ptr(guard);
    shared_ptr::<TestPlatform, *mut TestPlatform>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<TestPlatform, 24>,
    >(__shared_ptr_emplace::<TestPlatform, 24>::__get_elem(control_block), control_block)
}

pub unsafe fn allocate_shared_TestPlatform_474d(
    __a: allocator<TestPlatform>,
) -> shared_ptr<TestPlatform, *mut TestPlatform> {
    __allocate_shared_impl_ebb8(__a)
}

pub unsafe fn make_shared_TestPlatform_0() -> shared_ptr<TestPlatform, *mut TestPlatform> {
    allocate_shared_TestPlatform_474d(rt::zeroed!(allocator<TestPlatform>))
}
