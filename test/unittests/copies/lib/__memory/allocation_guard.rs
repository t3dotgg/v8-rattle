// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h

use crate::include::v8_internal::StrongRootAllocator;
use crate::lib::__memory::allocation_guard::{
    __Cr___allocation_guard_3a6e_13a6e, __Cr___allocation_guard_ca2b_eca2b, __allocation_guard_007f,
    __allocation_guard_02d3, __allocation_guard_0d25, __allocation_guard_1142, __allocation_guard_11cd,
    __allocation_guard_1390, __allocation_guard_165c, __allocation_guard_1b70, __allocation_guard_1e33,
    __allocation_guard_2592, __allocation_guard_2ebe, __allocation_guard_3035, __allocation_guard_3283,
    __allocation_guard_36f1, __allocation_guard_3fd7, __allocation_guard_5102, __allocation_guard_5775,
    __allocation_guard_5a9d, __allocation_guard_5bc4, __allocation_guard_5ef5, __allocation_guard_5fde,
    __allocation_guard_60c0, __allocation_guard_6162, __allocation_guard_629d, __allocation_guard_6426,
    __allocation_guard_67ea, __allocation_guard_6d82, __allocation_guard_6f6c, __allocation_guard_6f9e,
    __allocation_guard_7103, __allocation_guard_721c, __allocation_guard_7230, __allocation_guard_7354,
    __allocation_guard_7665, __allocation_guard_78d4, __allocation_guard_7fe7, __allocation_guard_83c1,
    __allocation_guard_8683, __allocation_guard_8f5b, __allocation_guard_8fba, __allocation_guard_9072,
    __allocation_guard_9742, __allocation_guard_a0ea, __allocation_guard_a1df, __allocation_guard_a792,
    __allocation_guard_a7c7, __allocation_guard_acb5, __allocation_guard_ad58, __allocation_guard_bddf,
    __allocation_guard_bf4b, __allocation_guard_c509, __allocation_guard_c7dc, __allocation_guard_dc65,
    __allocation_guard_dd9d, __allocation_guard_ddb3, __allocation_guard_e588, __allocation_guard_ea28,
    __allocation_guard_ec0e, __allocation_guard_ef5a, __allocation_guard_f3a7, __allocation_guard_f4ef,
    __allocation_guard_f5bb, __allocation_guard_f984, __allocation_guard_fd03,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits_056b, allocator_traits_442b, allocator_traits_8403};
use crate::lib::list::__list_node;
use crate::lib::variant::variant_37e9;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;

/// Helper class to allocate memory using an Allocator in an exception safe
/// manner.
///
/// The intended usage of this class is as follows:
///
/// 0
/// 1     __allocation_guard<SomeAllocator> guard(alloc, 10);
/// 2     do_some_initialization_that_may_throw(guard.__get());
/// 3     save_allocated_pointer_in_a_noexcept_operation(guard.__release_ptr());
/// 4
///
/// If line (2) throws an exception during initialization of the memory, the
/// guard's destructor will be called, and the memory will be released using
/// Allocator deallocation. Otherwise, we release the memory from the guard on
/// line (3) in an operation that can't throw -- after that, the guard is not
/// responsible for the memory anymore.
///
/// This is similar to a unique_ptr, except it's easier to use with a
/// custom allocator.
impl rt::Destroy for __allocation_guard_7230 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7230) { __allocation_guard_7230::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_a7c7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a7c7) { __allocation_guard_a7c7::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_3283 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3283) { __allocation_guard_3283::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_165c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_165c) { __allocation_guard_165c::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_1142 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1142) { __allocation_guard_1142::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_8fba {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8fba) { __allocation_guard_8fba::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_6d82 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6d82) { __allocation_guard_6d82::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_acb5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_acb5) { __allocation_guard_acb5::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_3035 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3035) { __allocation_guard_3035::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_7665 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7665) { __allocation_guard_7665::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_6426 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6426) { __allocation_guard_6426::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_dd9d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_dd9d) { __allocation_guard_dd9d::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_ef5a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ef5a) { __allocation_guard_ef5a::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_ea28 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ea28) { __allocation_guard_ea28::__Cr_dtor_5aaf1(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_guard_700b {
    pub __alloc_: allocator<__list_node<variant_37e9>>,
    pub __n_: usize,
    pub __ptr_: *mut __list_node<variant_37e9>,
}

impl rt::Destroy for __allocation_guard_700b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_700b) { __allocation_guard_700b::dtor(this) }
}

impl rt::Destroy for __allocation_guard_0d25 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_0d25) { __allocation_guard_0d25::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_f4ef {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f4ef) { __allocation_guard_f4ef::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_fd03 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_fd03) { __allocation_guard_fd03::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_2592 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_2592) { __allocation_guard_2592::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_36f1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_36f1) { __allocation_guard_36f1::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_f5bb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f5bb) { __allocation_guard_f5bb::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_60c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_60c0) { __allocation_guard_60c0::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_9742 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_9742) { __allocation_guard_9742::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_6162 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6162) { __allocation_guard_6162::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_67ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_67ea) { __allocation_guard_67ea::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_5ef5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5ef5) { __allocation_guard_5ef5::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_7103 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7103) { __allocation_guard_7103::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_e588 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_e588) { __allocation_guard_e588::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_8f5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8f5b) { __allocation_guard_8f5b::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __Cr___allocation_guard_3a6e_13a6e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___allocation_guard_3a6e_13a6e) {
        __Cr___allocation_guard_3a6e_13a6e::__Cr_dtor_5aaf1(this)
    }
}

impl rt::Destroy for __allocation_guard_1390 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1390) { __allocation_guard_1390::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __Cr___allocation_guard_ca2b_eca2b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___allocation_guard_ca2b_eca2b) {
        __Cr___allocation_guard_ca2b_eca2b::__Cr_dtor_5aaf1(this)
    }
}

impl rt::Destroy for __allocation_guard_dc65 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_dc65) { __allocation_guard_dc65::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_5a9d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5a9d) { __allocation_guard_5a9d::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_2ebe {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_2ebe) { __allocation_guard_2ebe::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_721c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_721c) { __allocation_guard_721c::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_bddf {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_bddf) { __allocation_guard_bddf::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_ad58 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ad58) { __allocation_guard_ad58::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_83c1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_83c1) { __allocation_guard_83c1::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_629d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_629d) { __allocation_guard_629d::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_3fd7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_3fd7) { __allocation_guard_3fd7::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_5775 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5775) { __allocation_guard_5775::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_f3a7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f3a7) { __allocation_guard_f3a7::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_a0ea {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a0ea) { __allocation_guard_a0ea::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_c509 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c509) { __allocation_guard_c509::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_5fde {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5fde) { __allocation_guard_5fde::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_8683 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_8683) { __allocation_guard_8683::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_1e33 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1e33) { __allocation_guard_1e33::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_5102 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5102) { __allocation_guard_5102::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_1b70 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_1b70) { __allocation_guard_1b70::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_02d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_02d3) { __allocation_guard_02d3::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_ddb3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ddb3) { __allocation_guard_ddb3::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_f984 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_f984) { __allocation_guard_f984::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_6f6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6f6c) { __allocation_guard_6f6c::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_9072 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_9072) { __allocation_guard_9072::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_007f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_007f) { __allocation_guard_007f::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_7354 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7354) { __allocation_guard_7354::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_a1df {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a1df) { __allocation_guard_a1df::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_78d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_78d4) { __allocation_guard_78d4::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_c7dc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_c7dc) { __allocation_guard_c7dc::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_6f9e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_6f9e) { __allocation_guard_6f9e::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_bf4b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_bf4b) { __allocation_guard_bf4b::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_7fe7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_7fe7) { __allocation_guard_7fe7::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_a792 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_a792) { __allocation_guard_a792::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_11cd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_11cd) { __allocation_guard_11cd::__Cr_dtor_5aaf1(this) }
}

impl rt::Destroy for __allocation_guard_ec0e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_ec0e) { __allocation_guard_ec0e::__Cr_dtor_a594f(this) }
}

impl rt::Destroy for __allocation_guard_5bc4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __allocation_guard_5bc4) { __allocation_guard_5bc4::__Cr_dtor_8ea27(this) }
}

impl __allocation_guard_700b {
    #[inline]
    pub unsafe fn ctor_89de(this: *mut Self, __alloc: allocator<__list_node<variant_37e9>>, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_8403::__Cr_allocate_T_usize_1ae15(&raw mut (*this).__alloc_, (*this).__n_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::__destroy(this); }

    #[inline]
    pub unsafe fn __release_ptr(this: *mut Self) -> *mut __list_node<variant_37e9> {
        // not called __release() because it's a keyword in objective-c++
        let tmp = (*this).__ptr_;
        (*this).__ptr_ = std::ptr::null_mut::<__list_node<variant_37e9>>();
        tmp
    }

    #[inline]
    pub unsafe fn __get(this: *const Self) -> *mut __list_node<variant_37e9> { (*this).__ptr_ }

    #[inline]
    pub unsafe fn __destroy(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_8403::__Cr_deallocate_T_T_usize_3a201(
                &raw mut (*this).__alloc_,
                (*this).__ptr_,
                (*this).__n_,
            );
        }
    }
}

impl __allocation_guard_ec0e {
    #[inline]
    pub unsafe fn ctor_91b8(this: *mut Self, __alloc: RecyclingZoneAllocator<__list_node<i32>>, __n: usize) {
        (*this).__alloc_ = __alloc;
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_442b::__Cr_allocate_T_usize_5cf85(&raw mut (*this).__alloc_, (*this).__n_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a594f(this: *mut Self) { Self::__Cr___destroy_3ad7c(this); }

    #[inline]
    pub unsafe fn __Cr___destroy_3ad7c(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_442b::__Cr_deallocate_T_T_usize_8f731(
                &raw mut (*this).__alloc_,
                (*this).__ptr_,
                (*this).__n_,
            );
        }
    }
}

impl __allocation_guard_5bc4 {
    #[inline]
    pub unsafe fn ctor_80b1(this: *mut Self, __alloc: StrongRootAllocator<__list_node<usize>>, __n: usize) {
        (*this).__n_ = __n;
        (*this).__ptr_ = allocator_traits_056b::__Cr_allocate_T_usize_b01f5(&raw mut (*this).__alloc_, (*this).__n_);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8ea27(this: *mut Self) { Self::__Cr___destroy_ad293(this); }

    #[inline]
    pub unsafe fn __Cr___destroy_ad293(this: *mut Self) {
        if !(*this).__ptr_.is_null() {
            allocator_traits_056b::__Cr_deallocate_T_T_usize_64ce3(
                &raw mut (*this).__alloc_,
                (*this).__ptr_,
                (*this).__n_,
            );
        }
    }
}
