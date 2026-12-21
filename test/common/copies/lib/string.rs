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

use std::marker::PhantomData;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::iterator::{__wrap_iter, distance, eq_wrap_iter_ptr, reverse_iterator, sub_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{
    BasicStringRepI32, CharTraitsI32, CharTraitsI8, HashBasicString, __char_traits_base, __string_hash, string, wstring,
};
use rt::{Place as _, Ptr, Text as _};

impl __char_traits_base<u32, u32> {
    #[inline]
    pub unsafe fn eq(__lhs: u32, __rhs: u32) -> bool { __lhs == __rhs }
}

#[inline]
pub unsafe fn __constexpr_strlen(__str: Ptr<u8>) -> usize {
    // GCC currently doesn't support __builtin_strlen for heap-allocated memory during constant evaluation.
    // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=70816
    rt::strlen(__str.cast::<i8>())
}

impl wstring {
    #[inline]
    pub unsafe fn with_value(__s: Ptr<i32>, __a: allocator<i32>) -> Self {
        let this = Self { __rep: rt::room!(BasicStringRepI32), _of: PhantomData };
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr() as *mut i8));
        this.__init(__s, CharTraitsI32::length_2(__s));
        this
    }
}

impl string {
    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<__wrap_iter<Ptr<i8>>> { reverse_iterator::new(self.end()) }

    #[inline]
    pub unsafe fn cbegin(&self) -> __wrap_iter<Ptr<i8>> { self.begin() }

    #[inline]
    pub unsafe fn append_with_last_i8(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) -> Ptr<Self> {
        let sz = self.size();
        let cap = self.capacity::<{ Self::MIN_CAP }>();
        let n = distance(__first, __last) as usize;
        if n == 0 {
            return self.p();
        }
        if !self.__addr_in_range(__first.deref()) {
            if cap.wrapping_sub(sz) < n {
                self.__grow_by_without_replace(cap, sz.wrapping_add(n).wrapping_sub(cap), sz, sz, 0, 0);
            }
            let end = Self::__copy_non_overlapping_range_i8(__first, __last, self.__data().add(sz));
            CharTraitsI8::assign_2(end, 0);
            self.__set_size(sz.wrapping_add(n));
            self.p()
        } else {
            rt::scoped!(
                Self,
                temp = Self::with_first_i8(__first, __last, allocator::<i8> { _empty: 0, _of: PhantomData })
            );
            self.append_with_n(temp.data(), temp.size())
        }
    }

    #[inline]
    pub unsafe fn erase(&self, __pos: __wrap_iter<Ptr<i8>>) -> __wrap_iter<Ptr<i8>> {
        rt::check!(!eq_wrap_iter_ptr(__pos, self.end_mut()), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3302: libc++ Hardening assertion __pos != end() failed: string::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let b = self.begin_mut();
        let r = sub_wrap_iter(__pos, b) as usize;
        self.erase_usize(r, 1);
        b.add(r as isize)
    }
}

impl __string_hash {
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> { self.p() }
}

impl HashBasicString {
    #[inline]
    pub unsafe fn assign_move(&self, other: Self) -> Ptr<Self> {
        __string_hash::assign_move(self, __string_hash { _empty: 0 });
        self.p()
    }
}
