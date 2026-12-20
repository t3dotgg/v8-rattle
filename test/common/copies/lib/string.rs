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
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_d2a2d;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_e6543, __wrap_iter, op_eq_194};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::{char_traits_i32, char_traits_i8};
use crate::lib::string::{__string_hash_i8_allocator_i8, basic_string, hash_string, wstring};

impl wstring {
    #[inline]
    pub unsafe fn ctor_0_i32_ptr(this: *mut Self, __s: *const i32, __a: allocator<i32>) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init_i32_ptr(this, __s, char_traits_i32::__Cr_length_i32_ptr_47f49(__s));
    }

    // find

    #[inline]
    pub unsafe fn find_wstring_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::find_i32_ptr(this, Self::__Cr_data_const_6b763(__str), __pos, Self::__Cr_size_const_46945(__str))
    }
}

impl basic_string<i8> {
    #[inline]
    pub unsafe fn rbegin_const(this: *const Self) -> reverse_iterator<__wrap_iter<*const i8>> {
        reverse_iterator::<__wrap_iter<*const i8>>::new(Self::__Cr_end_const_83253(this))
    }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter<*const i8> { Self::__Cr_begin_const_a7072(this) }

    #[inline]
    pub unsafe fn append___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) -> *mut Self {
        let sz = Self::__Cr_size_const_a6eef(this);
        let cap = Self::__Cr_capacity_const_ace72(this);
        let n = __Cr_distance_T_T_73_d2a2d::<i8>(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first.op_deref()) {
            if cap.wrapping_sub(sz) < n {
                Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                    this,
                    cap,
                    sz.wrapping_add(n).wrapping_sub(cap),
                    sz,
                    sz,
                    0,
                    0,
                );
            }
            let end = Self::__copy_non_overlapping_range_ba2e(__first, __last, Self::__Cr___data_f7e7a(this).add(sz));
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
            Self::__Cr___set_size_usize_3258d(this, sz.wrapping_add(n));
            this
        } else {
            rt::local!(temp, Self);
            Self::ctor___wrap_iter_i8_ptr_0(
                temp,
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData },
            );
            let _temp = rt::guard(temp);
            Self::append_i8_ptr_usize(this, Self::__Cr_data_const_40dc9(temp), Self::__Cr_size_const_a6eef(temp))
        }
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __pos: __wrap_iter<*const i8>) -> __wrap_iter<*mut i8> {
        rt::check!(!op_eq_194::<i8>(__pos, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3302: libc++ Hardening assertion __pos != end() failed: string::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let b = Self::__Cr_begin_97e26(this);
        let r = __Cr_op_sub_T_T_218_e6543::<i8>(__pos, b) as usize;
        Self::erase_usize(this, r, 1);
        b.__Cr_op_add_isize_const_972f5(r as isize)
    }
}

impl __string_hash_i8_allocator_i8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl hash_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self {
        __string_hash_i8_allocator_i8::op_assign(
            this as *mut __string_hash_i8_allocator_i8,
            __string_hash_i8_allocator_i8 { _empty: 0 },
        );
        this
    }
}
