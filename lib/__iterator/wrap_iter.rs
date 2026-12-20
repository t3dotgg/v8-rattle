// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::__memory::pointer_traits::{__Cr___to_address_const_i8_i8_ptr_141_8dbbd, __to_address_i8};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_i8_ptr {
    pub __i_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_i8_ptr {
    pub __i_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_pair_string_string_ptr {
    pub __i_: *const pair_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_string_ptr {
    pub __i_: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_i32_ptr {
    pub __i_: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_string_string_ptr {
    pub __i_: *mut pair_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_string_ptr {
    pub __i_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_usize_ptr {
    pub __i_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MemoryRegion_ptr {
    pub __i_: *mut MemoryRegion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SharedLibraryAddress_ptr {
    pub __i_: *mut OS_SharedLibraryAddress,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_i32_ptr {
    pub __i_: *mut i32,
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_ec9da(self) -> *const i8 { self.__i_ }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_74620(self) -> *mut usize { self.__i_ }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_db353(self) -> *mut i8 { __to_address_i8(self.__i_) }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_c5814(self) -> *const i8 {
        __Cr___to_address_const_i8_i8_ptr_141_8dbbd(self.__i_)
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_3af31(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_53a73(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_isize_const_1e180(self, __n: isize) -> Self {
        let mut w = self;
        Self::__Cr_op_add_assign_isize_0e364(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_assign_isize_0e364(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_op_index_isize_const_2c629(self, __n: isize) -> *mut usize { self.__i_.offset(__n) }
}

impl __wrap_iter_MemoryRegion_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut MemoryRegion { self.__i_.offset(__n) }
}

impl __wrap_iter_SharedLibraryAddress_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut OS_SharedLibraryAddress { self.__i_.offset(__n) }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_219a2(__x: *mut i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_703d8(__x: *const i8) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_new_usize_ptr_d20ed(__x: *mut usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MemoryRegion_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MemoryRegion) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SharedLibraryAddress_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut OS_SharedLibraryAddress) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut i32) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_i8_ptr_ref(p1: __wrap_iter_const_i8_ptr, p2: __wrap_iter_const_i8_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_usize_ptr, p2: __wrap_iter_usize_ptr) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_sub_i8_ptr(__x: __wrap_iter_i8_ptr, __y: __wrap_iter_i8_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(
    __x: __wrap_iter_const_i8_ptr,
    __y: __wrap_iter_i8_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_i32_ptr(__x: __wrap_iter_const_i32_ptr, __y: __wrap_iter_i32_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}
