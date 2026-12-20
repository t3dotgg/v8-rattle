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
use crate::lib::__memory::allocation_guard::{__allocation_guard_a78a, __allocation_guard_edcf};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__memory::shared_ptr::{
    __shared_ptr_emplace, __shared_ptr_emplace_TestResolver_7f9d_vtable, __shared_ptr_emplace_f0f1_vtable, shared_ptr,
};
use crate::lib::typeinfo::type_info;
use crate::src::execution::isolate::Isolate;
use crate::test_::fuzzer::wasm::async_::AsyncFuzzerResolver;
use crate::test_::fuzzer::wasm::streaming::TestResolver;

unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_0(p0: *mut __shared_ptr_emplace<AsyncFuzzerResolver, 32>) {
    __shared_ptr_emplace::<AsyncFuzzerResolver, 32>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_1(p0: *mut __shared_ptr_emplace<AsyncFuzzerResolver, 32>) {
    __shared_ptr_emplace::<AsyncFuzzerResolver, 32>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_2(p0: *mut __shared_ptr_emplace<AsyncFuzzerResolver, 32>) {
    __shared_ptr_emplace::<AsyncFuzzerResolver, 32>::__Cr___on_zero_shared_dfb6c(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_3(
    p0: *const __shared_ptr_emplace<AsyncFuzzerResolver, 32>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_f0f1_VTABLE_4(p0: *mut __shared_ptr_emplace<AsyncFuzzerResolver, 32>) {
    __shared_ptr_emplace::<AsyncFuzzerResolver, 32>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_f0f1_VTABLE: rt::Const<(rt::VTable<__shared_ptr_emplace_f0f1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __shared_ptr_emplace_f0f1_vtable {
            destroy: __shared_ptr_emplace_f0f1_VTABLE_0,
            delete: __shared_ptr_emplace_f0f1_VTABLE_1,
            __on_zero_shared: __shared_ptr_emplace_f0f1_VTABLE_2,
            __get_deleter: __shared_ptr_emplace_f0f1_VTABLE_3,
            __on_zero_shared_weak: __shared_ptr_emplace_f0f1_VTABLE_4,
            _of: std::marker::PhantomData,
        },
    },));

unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_0(p0: *mut __shared_ptr_emplace<TestResolver, 64>) {
    __shared_ptr_emplace::<TestResolver, 64>::dtor(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_1(p0: *mut __shared_ptr_emplace<TestResolver, 64>) {
    __shared_ptr_emplace::<TestResolver, 64>::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_2(p0: *mut __shared_ptr_emplace<TestResolver, 64>) {
    __shared_ptr_emplace::<TestResolver, 64>::__Cr___on_zero_shared_20ba9(p0)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_3(
    p0: *const __shared_ptr_emplace<TestResolver, 64>,
    p1: *const type_info,
) -> *const rt::c_void {
    __get_deleter(p0 as *const __shared_weak_count, p1)
}
unsafe extern "C" fn __shared_ptr_emplace_TestResolver_7f9d_VTABLE_4(p0: *mut __shared_ptr_emplace<TestResolver, 64>) {
    __shared_ptr_emplace::<TestResolver, 64>::__Cr___on_zero_shared_weak_336c3(p0)
}
pub static __shared_ptr_emplace_TestResolver_7f9d_VTABLE: rt::Const<(
    rt::VTable<__shared_ptr_emplace_TestResolver_7f9d_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __shared_ptr_emplace_TestResolver_7f9d_vtable {
        destroy: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_0,
        delete: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_1,
        __on_zero_shared: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_2,
        __get_deleter: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_3,
        __on_zero_shared_weak: __shared_ptr_emplace_TestResolver_7f9d_VTABLE_4,
        _of: std::marker::PhantomData,
    },
},));

impl __shared_ptr_emplace<AsyncFuzzerResolver, 32> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref_bool_ptr(
        this: *mut Self,
        __a: allocator<AsyncFuzzerResolver>,
        __args: *mut Isolate,
        __args_3: *mut bool,
    ) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_f0f1_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<AsyncFuzzerResolver>>::construct_51a3(
            allocator::<AsyncFuzzerResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
            __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_dfb6c(this: *mut Self) {
        allocator_traits::<allocator<AsyncFuzzerResolver>>::destroy_AsyncFuzzerResolver_0(
            allocator::<AsyncFuzzerResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
        );
    }
}

impl __shared_ptr_emplace<TestResolver, 64> {
    #[inline]
    pub unsafe fn ctor_Isolate_ptr_ref(this: *mut Self, __a: allocator<TestResolver>, __args: *mut Isolate) {
        *(this as *mut __shared_weak_count) = __shared_weak_count::new(0);
        (*this).base.base.vptr = &raw const __shared_ptr_emplace_TestResolver_7f9d_VTABLE.0.0.slots as *const rt::Table;
        allocator_traits::<allocator<TestResolver>>::construct_TestResolver_Isolate_ptr_ref_0(
            allocator::<TestResolver> { _empty: 0, _of: std::marker::PhantomData },
            Self::__get_elem(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr___on_zero_shared_20ba9(this: *mut Self) {
        allocator_traits::<allocator<TestResolver>>::__Cr_destroy_TestResolver_0_allocator_TestResolver_ref_TestResolver_ptr_372_d933d(allocator::<TestResolver> { _empty: 0, _of: std::marker::PhantomData }, Self::__get_elem(this));
    }
}

//
// std::allocate_shared and std::make_shared
//

pub unsafe fn __allocate_shared_impl_704e(
    __alloc: allocator<AsyncFuzzerResolver>,
    __args: *mut Isolate,
    __args_3: *mut bool,
) -> shared_ptr<AsyncFuzzerResolver, *mut AsyncFuzzerResolver> {
    rt::local!(guard, __allocation_guard_a78a);
    __allocation_guard_a78a::__Cr_ctor_T_usize_52_dbd29::<AsyncFuzzerResolver>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<AsyncFuzzerResolver, 32>::ctor_Isolate_ptr_ref_bool_ptr(
        __allocation_guard_a78a::__get(guard),
        __alloc,
        __args,
        __args_3,
    );
    let control_block = __allocation_guard_a78a::__release_ptr(guard);
    shared_ptr::<AsyncFuzzerResolver, *mut AsyncFuzzerResolver>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<AsyncFuzzerResolver, 32>,
    >(__shared_ptr_emplace::<AsyncFuzzerResolver, 32>::__get_elem(control_block), control_block)
}

pub unsafe fn __allocate_shared_impl_b4c8(
    __alloc: allocator<TestResolver>,
    __args: *mut Isolate,
) -> shared_ptr<TestResolver, *mut TestResolver> {
    rt::local!(guard, __allocation_guard_edcf);
    __allocation_guard_edcf::__Cr_ctor_T_usize_52_dbd29::<TestResolver>(guard, __alloc, 1);
    let _guard = rt::guard(guard);
    __shared_ptr_emplace::<TestResolver, 64>::ctor_Isolate_ptr_ref(
        __allocation_guard_edcf::__get(guard),
        __alloc,
        __args,
    );
    let control_block = __allocation_guard_edcf::__release_ptr(guard);
    shared_ptr::<TestResolver, *mut TestResolver>::__Cr___create_with_control_block_T_T_590_d1c05::<
        __shared_ptr_emplace<TestResolver, 64>,
    >(__shared_ptr_emplace::<TestResolver, 64>::__get_elem(control_block), control_block)
}

pub unsafe fn allocate_shared_bc75(
    __a: allocator<AsyncFuzzerResolver>,
    __args: *mut Isolate,
    __args_3: *mut bool,
) -> shared_ptr<AsyncFuzzerResolver, *mut AsyncFuzzerResolver> {
    __allocate_shared_impl_704e(__a, __args, __args_3)
}

pub unsafe fn allocate_shared_TestResolver_0b32(
    __a: allocator<TestResolver>,
    __args: *mut Isolate,
) -> shared_ptr<TestResolver, *mut TestResolver> {
    __allocate_shared_impl_b4c8(__a, __args)
}

pub unsafe fn make_shared_0845(
    __args: *mut Isolate,
    __args_2: *mut bool,
) -> shared_ptr<AsyncFuzzerResolver, *mut AsyncFuzzerResolver> {
    allocate_shared_bc75(rt::zeroed!(allocator<AsyncFuzzerResolver>), __args, __args_2)
}

pub unsafe fn make_shared_TestResolver_Isolate_ptr_ref_0(
    __args: *mut Isolate,
) -> shared_ptr<TestResolver, *mut TestResolver> {
    allocate_shared_TestResolver_0b32(rt::zeroed!(allocator<TestResolver>), __args)
}
