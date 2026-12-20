//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h, third_party/libc++/src/include/__string/constexpr_c_functions.h, third_party/libc++/src/include/string

use crate::imports::__libcpp_verbose_abort;
use crate::lib::iterator::{__wrap_iter, distance_4, eq_wrap_iter_ptr, reverse_iterator, sub_wrap_iter_ptr_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{
    BasicStringI32, CharTraitsI32, CharTraitsI8, HashString, __char_traits_base, __string_hash, basic_string,
};

impl __char_traits_base<u32, u32> {
    #[inline]
    pub unsafe fn eq(__lhs: u32, __rhs: u32) -> bool { __lhs == __rhs }
}

#[inline]
pub unsafe fn __constexpr_strlen(__str: *const u8) -> usize {
    // GCC currently doesn't support __builtin_strlen for heap-allocated memory during constant evaluation.
    // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=70816
    rt::strlen(__str as *const i8)
}

impl BasicStringI32 {
    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, __s: *const i32, __a: allocator<i32>) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init(this, __s, CharTraitsI32::length_2(__s));
    }
}

impl basic_string<i8> {
    #[inline]
    pub unsafe fn rbegin_const(this: *const Self) -> reverse_iterator<__wrap_iter<*const i8>> {
        reverse_iterator::<__wrap_iter<*const i8>>::new(Self::end_const(this))
    }

    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter<*const i8> { Self::begin_const(this) }

    #[inline]
    pub unsafe fn append_with_last_i8(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) -> *mut Self {
        let sz = Self::size(this);
        let cap = Self::capacity::<{ Self::MIN_CAP }>(this);
        let n = distance_4::<__wrap_iter<*mut i8>, *mut i8>(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first.deref()) {
            if cap.wrapping_sub(sz) < n {
                Self::__grow_by_without_replace_i8(this, cap, sz.wrapping_add(n).wrapping_sub(cap), sz, sz, 0, 0);
            }
            let end =
                Self::__copy_non_overlapping_range_i8_ptr___wrap_iter(__first, __last, Self::__data(this).add(sz));
            CharTraitsI8::assign_2(end, 0);
            Self::__set_size(this, sz.wrapping_add(n));
            this
        } else {
            rt::object!(
                Self,
                temp = Self::construct_with_first_i8::<__wrap_iter<*mut i8>, ()>(
                    __first,
                    __last,
                    allocator::<i8> { _empty: 0, _of: std::marker::PhantomData }
                )
            );
            Self::append_with_n(this, Self::data(temp), Self::size(temp))
        }
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __pos: __wrap_iter<*const i8>) -> __wrap_iter<*mut i8> {
        rt::check!(!eq_wrap_iter_ptr::<i8>(__pos, Self::end(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3302: libc++ Hardening assertion __pos != end() failed: string::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let b = Self::begin(this);
        let r = sub_wrap_iter_ptr_wrap_iter::<i8>(__pos, b) as usize;
        Self::erase_usize(this, r, 1);
        b.add(r as isize)
    }
}

impl __string_hash {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: Self) -> *mut Self { this }
}

impl HashString {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: Self) -> *mut Self {
        __string_hash::assign_move(this as *mut __string_hash, __string_hash { _empty: 0 });
        this
    }
}
