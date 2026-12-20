//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_184e, _AllocatorDestroyRangeReverse_allocator_usize_usize_ptr,
};
use crate::lib::__vector::vector::vector_usize___destroy_vector;
use crate::lib::string::{
    string___init_with_sentinel_eccc_Lambda, string___init_with_size_b135_Lambda,
    string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda, string___init_with_size_i8_ptr_i8_ptr_Lambda,
    wstring___init_with_size_i8_ptr_i8_ptr_Lambda,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions_Lambda_2dd36 {
    pub __rollback_: string___init_with_sentinel_eccc_Lambda,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions_Lambda_2dd36 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions_Lambda_2dd36) {
        __Cr___exception_guard_exceptions_Lambda_2dd36::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions_Lambda_966c8 {
    pub __rollback_: wstring___init_with_size_i8_ptr_i8_ptr_Lambda,
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions_Lambda_84fe2 {
    pub __rollback_: string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda,
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions_Lambda_e156b {
    pub __rollback_: string___init_with_size_i8_ptr_i8_ptr_Lambda,
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions_Lambda_59876 {
    pub __rollback_: string___init_with_size_b135_Lambda,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions_Lambda_966c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions_Lambda_966c8) {
        __Cr___exception_guard_exceptions_Lambda_966c8::dtor(this)
    }
}

impl rt::Destroy for __Cr___exception_guard_exceptions_Lambda_e156b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions_Lambda_e156b) {
        __Cr___exception_guard_exceptions_Lambda_e156b::dtor(this)
    }
}

impl rt::Destroy for __Cr___exception_guard_exceptions_Lambda_84fe2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions_Lambda_84fe2) {
        __Cr___exception_guard_exceptions_Lambda_84fe2::dtor(this)
    }
}

impl rt::Destroy for __Cr___exception_guard_exceptions_Lambda_59876 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions_Lambda_59876) {
        __Cr___exception_guard_exceptions_Lambda_59876::dtor(this)
    }
}

impl __Cr___exception_guard_exceptions_Lambda_2dd36 {
    #[inline]
    pub unsafe fn new(__rollback: string___init_with_sentinel_eccc_Lambda) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_966c8 {
    #[inline]
    pub unsafe fn new(__rollback: wstring___init_with_size_i8_ptr_i8_ptr_Lambda) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_84fe2 {
    #[inline]
    pub unsafe fn new(__rollback: string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_e156b {
    #[inline]
    pub unsafe fn new(__rollback: string___init_with_size_i8_ptr_i8_ptr_Lambda) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_59876 {
    #[inline]
    pub unsafe fn new(__rollback: string___init_with_size_b135_Lambda) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_2dd36 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions_Lambda_966c8 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions_Lambda_e156b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions_Lambda_84fe2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions_Lambda_59876 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions_Lambda_2dd36 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            string___init_with_sentinel_eccc_Lambda::call(&raw const (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_966c8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            wstring___init_with_size_i8_ptr_i8_ptr_Lambda::call(&raw const (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_e156b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            string___init_with_size_i8_ptr_i8_ptr_Lambda::call(&raw const (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_84fe2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda::call(&raw const (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions_Lambda_59876 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            string___init_with_size_b135_Lambda::call(&raw const (*this).__rollback_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_19c7 {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions_fcbf {
    pub __completed_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_noexceptions___destroy_vector {
    pub __completed_: bool,
}

impl __exception_guard_noexceptions_19c7 {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_allocator_usize_usize_ptr) -> Self {
        Self { __completed_: false }
    }
}

impl __exception_guard_noexceptions_fcbf {
    #[inline]
    pub unsafe fn new(p1: _AllocatorDestroyRangeReverse_184e) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions___destroy_vector {
    #[inline]
    pub unsafe fn new(p1: vector_usize___destroy_vector) -> Self { Self { __completed_: false } }
}

impl __exception_guard_noexceptions_19c7 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions_fcbf {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_noexceptions___destroy_vector {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_a8394(
    ret: *mut __Cr___exception_guard_exceptions_Lambda_2dd36,
    __rollback: string___init_with_sentinel_eccc_Lambda,
) {
    *ret = __Cr___exception_guard_exceptions_Lambda_2dd36::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_e52f9(
    ret: *mut __Cr___exception_guard_exceptions_Lambda_e156b,
    __rollback: string___init_with_size_i8_ptr_i8_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_exceptions_Lambda_e156b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_d09b4(
    ret: *mut __Cr___exception_guard_exceptions_Lambda_84fe2,
    __rollback: string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_exceptions_Lambda_84fe2::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_bcb91(
    ret: *mut __Cr___exception_guard_exceptions_Lambda_59876,
    __rollback: string___init_with_size_b135_Lambda,
) {
    *ret = __Cr___exception_guard_exceptions_Lambda_59876::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard_Lambda_Lambda_135_79eb4(
    ret: *mut __Cr___exception_guard_exceptions_Lambda_966c8,
    __rollback: wstring___init_with_size_i8_ptr_i8_ptr_Lambda,
) {
    *ret = __Cr___exception_guard_exceptions_Lambda_966c8::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_3732(
    ret: *mut __exception_guard_noexceptions_19c7,
    __rollback: _AllocatorDestroyRangeReverse_allocator_usize_usize_ptr,
) {
    *ret = __exception_guard_noexceptions_19c7::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8a3b(
    ret: *mut __exception_guard_noexceptions_fcbf,
    __rollback: _AllocatorDestroyRangeReverse_184e,
) {
    *ret = __exception_guard_noexceptions_fcbf::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard___destroy_vector(
    ret: *mut __exception_guard_noexceptions___destroy_vector,
    __rollback: vector_usize___destroy_vector,
) {
    *ret = __exception_guard_noexceptions___destroy_vector::new(__rollback);
}
