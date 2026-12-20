// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::distance::distance___wrap_iter_i8_ptr;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::__memory::allocator::{allocator_i32, allocator_i8};
use crate::lib::__string::char_traits::{char_traits_i32, char_traits_i8};
use crate::lib::string::{__string_hash_i8_allocator_i8, hash_string, string, wstring};
use crate::src::copies::lib::__iterator::wrap_iter::op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref;
use crate::test_::common::copies::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_const_i8_ptr;
use crate::test_::common::copies::lib::__iterator::wrap_iter::op_eq_i8_ptr;

impl wstring {
    #[inline]
    pub unsafe fn ctor_0(this: *mut Self, __s: *const i32, __a: allocator_i32) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init_i32_ptr(this, __s, char_traits_i32::__Cr_length_i32_ptr_47f49(__s));
    }
}

impl string {
    #[inline]
    pub unsafe fn rbegin_const(this: *const Self) -> reverse_iterator___wrap_iter_const_i8_ptr {
        reverse_iterator___wrap_iter_const_i8_ptr::new(Self::end_const(this))
    }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter_const_i8_ptr { Self::begin_const(this) }
}

impl wstring {
    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { Self::size(this) }
}

impl string {
    #[inline]
    pub unsafe fn append___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
    ) -> *mut Self {
        let sz = Self::size(this);
        let cap = Self::capacity(this);
        let n = distance___wrap_iter_i8_ptr(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first.__Cr_op_deref_const_31ed8()) {
            if cap.wrapping_sub(sz) < n {
                Self::__grow_by_without_replace(this, cap, sz.wrapping_add(n).wrapping_sub(cap), sz, sz, 0, 0);
            }
            Self::__annotate_increase(this, n);
            let end = Self::__copy_non_overlapping_range_ba2e(__first, __last, Self::__data(this).add(sz));
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
            Self::__set_size(this, sz.wrapping_add(n));
            this
        } else {
            let mut temp = rt::room!(Self);
            Self::ctor___wrap_iter_i8_ptr_0(&raw mut temp, __first, __last, *(this as *mut allocator_i8));
            let ___temp = rt::guard(&raw mut temp);
            Self::append_i8_ptr_usize(this, Self::data_const(&raw const temp), Self::size(&raw const temp))
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn find_wstring_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::find_i32_ptr(this, Self::data_const(__str), __pos, Self::size(__str))
    }
}

impl string {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __pos: __wrap_iter_const_i8_ptr) -> __wrap_iter_i8_ptr {
        let a_2 = Self::end(this);
        rt::check!(!op_eq_i8_ptr(__pos, a_2), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3302: libc++ Hardening assertion __pos != end() failed: string::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let b = Self::begin(this);
        let r = op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(__pos, b) as usize;
        Self::erase_usize(this, r, 1);
        b.__Cr_op_add_isize_const_25494(r as isize)
    }
}

impl __string_hash_i8_allocator_i8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl hash_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        __string_hash_i8_allocator_i8::op_assign(
            this as *mut __string_hash_i8_allocator_i8,
            *(&raw mut p1 as *mut __string_hash_i8_allocator_i8),
        );
        this
    }
}
